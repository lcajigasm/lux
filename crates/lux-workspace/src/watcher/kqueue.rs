//! A directory write may stand for several new siblings. notify 8's
//! kqueue backend registers only the first unseen child per write.
//! Reconcile the affected directory on the debouncer thread.
use super::*;
use notify::{Event, EventKind, event::CreateKind};
use std::sync::{OnceLock, Weak};

pub(super) type Handle = OnceLock<Weak<Mutex<Debouncer<RecommendedWatcher, RecommendedCache>>>>;

pub(super) fn reconcile(
    batch: DebounceEventResult,
    known: &Mutex<HashSet<PathBuf>>,
    handle: &Handle,
    sender: &Sender<Probed>,
) -> DebounceEventResult {
    let mut events = batch?;
    let Some(watcher) = handle.get().and_then(Weak::upgrade) else {
        return Ok(events);
    };
    let reported: HashSet<_> = events
        .iter()
        .flat_map(|e| e.paths.iter().cloned())
        .collect();
    let parents: HashSet<_> = events
        .iter()
        .filter(|e| e.kind.is_create())
        .flat_map(|e| {
            e.paths
                .iter()
                .filter_map(|p| p.parent().map(Path::to_owned))
        })
        .collect();
    for parent in parents {
        let entries = match std::fs::read_dir(&parent) {
            Ok(entries) => entries,
            Err(error) => {
                let _ = sender.send(Err(vec![format!("{}: {error}", parent.display())]));
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if reported.contains(&path)
                || known
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .contains(&path)
            {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_file() && !kind.is_dir() {
                continue;
            }
            let mut watcher = watcher.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(error) = watcher.watch(&path, RecursiveMode::Recursive) {
                let _ = sender.send(Err(vec![error.to_string()]));
                continue;
            }
            let event = Event::new(EventKind::Create(CreateKind::Any)).add_path(path);
            events.push(DebouncedEvent::new(event, std::time::Instant::now()));
        }
    }
    Ok(events)
}

#[test]
fn burst_children_remain_watched_after_discovery() {
    let dir = super::tests::temp_dir();
    let mut watcher = FileWatcher::new(Duration::from_millis(50)).unwrap();
    watcher.watch(&dir).unwrap();
    let files: HashSet<_> = (0..8).map(|i| dir.join(format!("file-{i}"))).collect();
    for (text, kind) in [
        ("fresh", ChangeKind::Created),
        ("modified again", ChangeKind::Reload),
    ] {
        for path in &files {
            std::fs::write(path, text).unwrap();
        }
        let mut pending = files.clone();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !pending.is_empty() {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            assert!(!remaining.is_zero(), "missing {kind:?}: {pending:?}");
            let batch = watcher.recv(remaining);
            assert!(batch.errors.is_empty(), "{:?}", batch.errors);
            for change in batch.changes {
                if change.kind == kind {
                    pending.remove(&change.path);
                }
            }
        }
    }
    drop(watcher);
    std::fs::remove_dir_all(dir).unwrap();
}
