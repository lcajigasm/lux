//! V-06 end-to-end integration tests: match columns, whole word, context lines,
//! result cap, unsaved buffers, non-UTF-8 reporting, and 5k-file streaming budget.

use std::time::Instant;

use super::*;

fn search_with(
    app: &mut App,
    ctx: &DummyContext,
    query: &str,
    configure: impl FnOnce(&mut crate::project_search::ProjectSearchState),
) {
    crate::project_search::open_project_find(app);
    if let Some(state) = app.ui.project_search.as_mut() {
        state.find_query = crate::field::QueryField::from_text(query);
        configure(state);
    }
    crate::project_search::execute_find_in_files(app, Some(ctx));
    drive(app, ctx, |app| !crate::find_stream::is_running(app));
}

#[test]
fn whole_word_and_match_column_jump_places_caret_at_exact_column() {
    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path().to_path_buf();
    std::fs::write(root.join("words.rs"), "caterpillar\n    let cat = 1;\n").unwrap();

    let ctx = DummyContext::new();
    let mut app = test_app_with_root(root, &ctx);
    search_with(&mut app, &ctx, "cat", |s| {
        s.whole_word = true;
    });

    let content = find_results_text(&app);
    assert!(
        content.starts_with("Searching files for \"cat\" (whole word)\n"),
        "{content}"
    );
    assert_eq!(app.ui.find_results_nav.matches.len(), 1);
    assert_eq!(app.ui.find_results_nav.matches[0].line_number, 2);
    assert_eq!(app.ui.find_results_nav.matches[0].column, 9);

    crate::find_results::next_result(&mut app, Some(&ctx));
    drive(&mut app, &ctx, |app| {
        !crate::goto::preview::is_pending(app) && !crate::document::open_queue::busy(app)
    });
    assert_eq!(app.cursors.primary().head.line, 1);
    assert_eq!(app.cursors.primary().head.column, 8);
}

#[test]
fn context_lines_render_around_matches_with_separator() {
    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path().to_path_buf();
    let body = (1..=10)
        .map(|i| {
            if i == 2 || i == 9 {
                format!("line {i} needle\n")
            } else {
                format!("line {i} plain\n")
            }
        })
        .collect::<String>();
    std::fs::write(root.join("ctx.txt"), body).unwrap();

    let ctx = DummyContext::new();
    let mut app = test_app_with_root(root, &ctx);
    search_with(&mut app, &ctx, "needle", |s| {
        s.context_lines = 1;
    });

    let content = find_results_text(&app);
    assert!(content.contains("     1  line 1 plain\n"), "{content}");
    assert!(content.contains("     2: line 2 needle\n"), "{content}");
    assert!(content.contains("     3  line 3 plain\n"), "{content}");
    assert!(content.contains("  ....\n"), "{content}");
    assert!(content.contains("     8  line 8 plain\n"), "{content}");
    assert!(content.contains("     9: line 9 needle\n"), "{content}");
    assert!(content.contains("    10  line 10 plain\n"), "{content}");

    let buffer = lux_core::buffer::Buffer::from_bytes(content.as_bytes()).unwrap();
    let results_root =
        crate::find_results::header::root(&buffer.line_content(1).unwrap()).expect("run root");
    let parsed = crate::find_results::parse_matches_from_buffer(&buffer, &results_root);
    assert_eq!(parsed.len(), 2, "context lines must not parse as matches");
}

#[test]
fn result_cap_stops_search_and_reports_cap_in_summary() {
    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path().to_path_buf();
    for i in 0..20 {
        std::fs::write(
            root.join(format!("f{i}.txt")),
            "cap_hit\ncap_hit\ncap_hit\ncap_hit\ncap_hit\n",
        )
        .unwrap();
    }

    let ctx = DummyContext::new();
    let mut app = test_app_with_root(root, &ctx);
    search_with(&mut app, &ctx, "cap_hit", |s| {
        s.max_results = Some(10);
    });

    assert_eq!(app.ui.find_results_nav.matches.len(), 10);
    let content = find_results_text(&app);
    assert!(content.contains("capped at 10)"), "{content}");
}

#[test]
fn searches_unsaved_dirty_buffers_instead_of_stale_disk_contents() {
    let temp_dir = tempfile::tempdir().unwrap();
    let root = std::fs::canonicalize(temp_dir.path()).unwrap();
    let file = root.join("dirty.rs");
    std::fs::write(&file, "stale_disk_word\n").unwrap();

    let ctx = DummyContext::new();
    let mut app = test_app_with_root(root.clone(), &ctx);

    // Load dirty.rs into the active tab and edit it without saving.
    app.buffer = lux_core::buffer::Buffer::from_bytes(b"stale_disk_word\n").unwrap();
    app.documents.path = Some(file.clone());
    if let Some(active) = app.documents.active_tab
        && let Some(entry) = app
            .documents
            .entries
            .iter_mut()
            .find(|e| e.tab_id == active)
    {
        entry.path = Some(file.clone());
    }
    app.insert_at_cursor("    live_unsaved_word\n");

    search_with(&mut app, &ctx, "live_unsaved_word", |_| {});
    assert_eq!(app.ui.find_results_nav.matches.len(), 1);
    assert_eq!(app.ui.find_results_nav.matches[0].path, file);
    assert_eq!(app.ui.find_results_nav.matches[0].column, 5);
}

#[test]
fn reports_non_utf8_files_in_find_results_footer() {
    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path().to_path_buf();
    std::fs::write(root.join("good.rs"), "needle\n").unwrap();
    std::fs::write(root.join("latin1.txt"), b"caf\xe9 invalid utf8\n").unwrap();
    std::fs::write(root.join("binary.bin"), [0x00, 0xFF, 0x01]).unwrap();

    let ctx = DummyContext::new();
    let mut app = test_app_with_root(root, &ctx);
    search_with(&mut app, &ctx, "needle", |_| {});

    let content = find_results_text(&app);
    assert!(
        content.contains("Skipped 2 non-UTF-8 files:\n"),
        "{content}"
    );
    assert!(content.contains("latin1.txt"), "{content}");
    assert!(content.contains("binary.bin"), "{content}");
}

#[test]
fn five_thousand_files_stream_in_bounded_slices_within_frame_budget() {
    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path().to_path_buf();
    for i in 0..5000 {
        let dir = root.join(format!("s{}", i % 50));
        std::fs::create_dir_all(&dir).unwrap();
        let body = if i % 2 == 0 {
            "slice_needle\n"
        } else {
            "hay\n"
        };
        std::fs::write(dir.join(format!("f{i}.txt")), body).unwrap();
    }

    let ctx = DummyContext::new();
    let mut app = test_app_with_root(root, &ctx);
    crate::project_search::open_project_find(&mut app);
    if let Some(state) = app.ui.project_search.as_mut() {
        state.find_query = crate::field::QueryField::from_text("slice_needle");
    }
    crate::project_search::execute_find_in_files(&mut app, Some(&ctx));

    let mut pumps = 0usize;
    let mut max_pump_ms = 0.0f64;
    while crate::find_stream::is_running(&app) {
        ctx.wakes
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(30))
            .expect("worker or re-wake notifies loop");
        let _mailbox = crate::git::MAILBOX_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let t0 = Instant::now();
        app.background_event(&ctx);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > max_pump_ms {
            max_pump_ms = ms;
        }
        pumps += 1;
    }

    assert_eq!(app.ui.find_results_nav.matches.len(), 2500);
    // Bounded slicing guarantees multiple incremental wakes rather than one blocking dump.
    assert!(
        pumps >= 2,
        "expected bounded incremental pumps across 2500 matching files, got {pumps}"
    );
    // Generous ceiling for debug builds while proving no unbounded UI stall.
    assert!(
        max_pump_ms < 250.0,
        "single pump took {max_pump_ms:.2} ms (unbounded drain?)"
    );
}
