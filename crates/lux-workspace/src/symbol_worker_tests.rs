use super::*;
use std::path::Path;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

fn wait_for(
    indexer: &mut SymbolIndexer,
    woke: &Receiver<()>,
    done: impl Fn(&SymbolSnapshot) -> bool,
) {
    loop {
        match woke.recv_timeout(Duration::from_secs(15)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("the indexer never woke the UI"),
            Err(RecvTimeoutError::Disconnected) => panic!("waker dropped"),
        }
        indexer.refresh();
        if done(indexer.snapshot()) {
            return;
        }
    }
}

#[test]
fn the_thread_scans_then_follows_watcher_changes() {
    let dir = std::env::temp_dir().join(format!("lux-symbol-worker-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/a.rs"), "fn alpha_one() {}\n").unwrap();
    std::fs::write(dir.join("b.py"), "def beta_two():\n    pass\n").unwrap();

    let (tx, woke) = mpsc::channel();
    let mut indexer = SymbolIndexer::start(
        Some(dir.clone()),
        Some(Arc::new(move || {
            let _ = tx.send(());
        })),
    );
    assert!(
        indexer.snapshot().is_indexing(),
        "nothing is claimed before the scan"
    );
    wait_for(&mut indexer, &woke, |s| !s.is_indexing());
    let snap = Arc::clone(indexer.snapshot());
    assert_eq!(snap.len(), 2);
    let hit = snap.search("alpha", 10);
    assert_eq!(hit[0].path, Path::new("src/a.rs"));

    let root = std::fs::canonicalize(&dir).unwrap();
    std::fs::write(root.join("c.rs"), "struct GammaThree;\n").unwrap();
    std::fs::remove_file(root.join("b.py")).unwrap();
    indexer.apply_changes(&[
        FileChange {
            path: root.join("c.rs"),
            kind: ChangeKind::Created,
            is_dir: false,
        },
        FileChange {
            path: root.join("b.py"),
            kind: ChangeKind::Removed,
            is_dir: false,
        },
    ]);
    wait_for(&mut indexer, &woke, |s| s.search("gamma", 10).len() == 1);
    assert!(indexer.snapshot().search("beta", 10).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dropping_mid_scan_stops_the_thread_and_its_wakes() {
    let dir = std::env::temp_dir().join(format!("lux-symbol-cancel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in 0..10 {
        let sub = dir.join(format!("d{d}"));
        std::fs::create_dir_all(&sub).unwrap();
        for f in 0..500 {
            std::fs::write(
                sub.join(format!("f{f}.txt")),
                format!("fn s{d}_{f}() {{}}\n"),
            )
            .unwrap();
        }
    }
    // A full scan of 5,000 files publishes at 400, 1,200 and 2,800
    // files and once at the end: four wakes.
    let wakes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (tx, woke) = mpsc::channel();
    let counter = Arc::clone(&wakes);
    let mut indexer = SymbolIndexer::start(
        Some(dir.clone()),
        Some(Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            let _ = tx.send(());
        })),
    );
    woke.recv_timeout(Duration::from_secs(10))
        .expect("the first progress snapshot");
    indexer.refresh();
    assert!(indexer.snapshot().is_indexing(), "still mid-scan");

    let thread = indexer.thread.take().unwrap();
    drop(indexer);
    let at_drop = wakes.load(Ordering::SeqCst);
    thread.join().unwrap();
    assert_eq!(
        wakes.load(Ordering::SeqCst),
        at_drop,
        "no wake after the indexer is dropped"
    );
    assert!(at_drop < 4, "the scan stopped before finishing");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_a_root_only_the_requested_files_are_indexed() {
    let dir = std::env::temp_dir().join(format!("lux-symbol-loose-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("open.rs"), "fn open_tab_fn() {}\n").unwrap();
    std::fs::write(dir.join("closed.rs"), "fn closed_fn() {}\n").unwrap();

    let (tx, woke) = mpsc::channel();
    let mut indexer = SymbolIndexer::start(
        None,
        Some(Arc::new(move || {
            let _ = tx.send(());
        })),
    );
    indexer.index_files([dir.join("open.rs")]);
    wait_for(&mut indexer, &woke, |s| !s.is_indexing());
    assert_eq!(indexer.snapshot().search("open_tab", 10).len(), 1);
    assert!(indexer.snapshot().search("closed", 10).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unsaved_buffers_override_disk_and_restore_when_cleared() {
    let dir = std::env::temp_dir().join(format!("lux-symbol-unsaved-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let saved = dir.join("saved.rs");
    std::fs::write(&saved, "pub fn on_disk_fn() {}\n").unwrap();

    let (tx, woke) = mpsc::channel();
    let mut indexer = SymbolIndexer::start(
        Some(dir.clone()),
        Some(Arc::new(move || {
            let _ = tx.send(());
        })),
    );
    wait_for(&mut indexer, &woke, |s| !s.is_indexing());
    assert_eq!(indexer.snapshot().search("on_disk_fn", 10).len(), 1);

    // Send a dirty saved buffer + an untitled buffer.
    indexer.index_unsaved(vec![
        UnsavedBuffer {
            path: saved.clone(),
            content: "pub fn unsaved_edit_fn() {}\n".into(),
        },
        UnsavedBuffer {
            path: PathBuf::from("Untitled"),
            content: "fn scratch_helper() {}\n".into(),
        },
    ]);
    wait_for(&mut indexer, &woke, |s| {
        s.search("unsaved_edit_fn", 10).len() == 1 && s.search("scratch_helper", 10).len() == 1
    });
    assert!(indexer.snapshot().search("on_disk_fn", 10).is_empty());

    // Clearing unsaved buffers restores the disk symbols and removes the untitled entry.
    indexer.index_unsaved(Vec::new());
    wait_for(&mut indexer, &woke, |s| {
        s.search("on_disk_fn", 10).len() == 1 && s.search("scratch_helper", 10).is_empty()
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fifty_thousand_line_project_indexes_and_searches_within_budget() {
    let dir = std::env::temp_dir().join(format!("lux-symbol-50k-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();

    // 100 Rust files x 500 lines = 50,000 lines (~5,000 symbols).
    let files = 100usize;
    let funcs_per_file = 50usize; // 10 lines per function = 500 lines/file
    let mut total_lines = 0usize;
    for f in 0..files {
        let mut src = String::with_capacity(16 * 1024);
        for k in 0..funcs_per_file {
            src.push_str(&format!(
                "pub fn mod_{f}_handler_{k}(x: usize) -> usize {{\n\
                 \tlet a = x + {k};\n\
                 \tlet b = a.wrapping_mul({f} + 1);\n\
                 \tlet c = b ^ 0x55;\n\
                 \tlet d = c.wrapping_add(a);\n\
                 \tlet e = d ^ b;\n\
                 \tlet g = e.wrapping_add(1);\n\
                 \tlet h = g ^ c;\n\
                 \th + d\n\
                 }}\n"
            ));
            total_lines += 10;
        }
        std::fs::write(dir.join(format!("src/mod_{f}.rs")), src).unwrap();
    }
    assert_eq!(total_lines, 50_000);

    let (tx, woke) = mpsc::channel();
    let index_start = Instant::now();
    let mut indexer = SymbolIndexer::start(
        Some(dir.clone()),
        Some(Arc::new(move || {
            let _ = tx.send(());
        })),
    );
    wait_for(&mut indexer, &woke, |s| !s.is_indexing());
    let index_elapsed = index_start.elapsed();

    let snap = Arc::clone(indexer.snapshot());
    assert_eq!(snap.len(), files * funcs_per_file);

    // Measure interactive query latency across all 5,000 symbols from the 50k-line project.
    let query_start = Instant::now();
    let hits = snap.search("mod_73_handler_42", 200);
    let query_elapsed = query_start.elapsed();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "mod_73_handler_42");
    assert_eq!(hits[0].path, Path::new("src/mod_73.rs"));

    // Broad substring query (worst-case scoring across 5,000 symbols).
    let broad_start = Instant::now();
    let broad = snap.search("handler_4", 200);
    let broad_elapsed = broad_start.elapsed();
    assert_eq!(broad.len(), 200);

    // Even in debug builds, snapshot search must comfortably stay under 50 ms
    // (release builds are sub-millisecond).
    assert!(
        query_elapsed < Duration::from_millis(50),
        "exact query on 50k-line project took {query_elapsed:?} (index took {index_elapsed:?})"
    );
    assert!(
        broad_elapsed < Duration::from_millis(50),
        "broad query on 50k-line project took {broad_elapsed:?} (index took {index_elapsed:?})"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn search_ranks_exact_then_prefix_then_substring_and_limits() {
    let mut index = SymbolIndex::new();
    index.index_file_content(
        Path::new("src/lib.rs"),
        "fn parse() {}\nfn parse_args() {}\nfn reparse() {}\nfn other() {}\n",
        None,
    );
    let snap = SymbolSnapshot::from_index(&index, false);
    let names: Vec<&str> = snap
        .search("parse", 10)
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(names, ["parse", "parse_args", "reparse"]);
    assert_eq!(snap.search("parse", 2).len(), 2);
    assert_eq!(snap.search("lib@other", 10)[0].name, "other");
    assert!(snap.search("main@other", 10).is_empty());
    assert_eq!(snap.search("", 3).len(), 3);
}
