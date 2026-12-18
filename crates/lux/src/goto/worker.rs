//! Background workers for Goto Anything candidate indexing and off-tab file search.
//!
//! Walking a workspace folder (`WorkspaceIndex::build`) and reading unopened files
//! for `file@symbol` or `file#term` queries run on `ui_io` workers so the UI thread
//! never performs blocking filesystem I/O (CLAUDE.md rule 6).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use lux_search::fuzzy::substring_span;

use super::search::{PendingSearch, merge_workspace_files};
use super::{GotoItem, GotoItemKind, GotoMode};
use crate::app::App;

/// Shown in the panel input while an off-tab `file@symbol` or `file#term` read runs.
pub(crate) const SEARCHING_NOTICE: &str = "Searching…";

static NEXT_TICKET: AtomicU64 = AtomicU64::new(1);

fn next_ticket() -> u64 {
    NEXT_TICKET.fetch_add(1, Ordering::Relaxed)
}

/// Finished workspace candidate walk for Goto Anything.
pub(crate) struct CandidatesLoaded {
    pub(crate) ticket: u64,
    pub(crate) root: PathBuf,
    pub(crate) files: Vec<PathBuf>,
}

/// Finished off-tab `file@symbol` or `file#term` search for Goto Anything.
pub(crate) struct SearchLoaded {
    pub(crate) ticket: u64,
    pub(crate) items: Vec<GotoItem>,
}

/// Starts a background walk of the open workspace folder so Goto Anything
/// can list all project files without blocking the UI thread.
pub(crate) fn request_candidates(app: &mut App) {
    let Some(root) = app
        .ui
        .sidebar
        .as_ref()
        .and_then(|sidebar| sidebar.workspace_root.clone())
    else {
        return;
    };
    let ticket = next_ticket();
    let Some(goto) = app.ui.goto_anything.as_mut() else {
        return;
    };
    if goto.mode != GotoMode::Anything {
        return;
    }
    goto.candidates_ticket = Some(ticket);
    crate::ui_io::spawn(app, None, move || {
        crate::ui_io::assert_off_ui_thread("goto::workspace_index");
        let files = lux_workspace::WorkspaceIndex::build(&root)
            .map(|index| index.files().map(Path::to_path_buf).collect())
            .unwrap_or_default();
        Some(crate::ui_io::Done::GotoCandidates(Box::new(
            CandidatesLoaded {
                ticket,
                root,
                files,
            },
        )))
    });
}

/// Merges finished workspace candidates into the open Goto Anything panel.
pub(crate) fn apply_candidates(app: &mut App, loaded: CandidatesLoaded) {
    let Some(goto) = app.ui.goto_anything.as_mut() else {
        return;
    };
    if goto.candidates_ticket != Some(loaded.ticket) {
        return;
    }
    goto.candidates_ticket = None;
    merge_workspace_files(&mut goto.cached_candidates, &loaded.root, &loaded.files);
    super::refresh_and_preview(app);
    app.scheduler.invalidate_all();
}

/// Spawns a worker to read an unopened file for `file@symbol` or `file#term`.
pub(super) fn request_search(app: &mut App, pending: PendingSearch) {
    let ticket = next_ticket();
    let Some(goto) = app.ui.goto_anything.as_mut() else {
        return;
    };
    goto.search_ticket = Some(ticket);
    goto.items.clear();
    goto.notice = Some(SEARCHING_NOTICE);
    crate::ui_io::spawn(app, None, move || {
        let items = run_pending_search(pending);
        Some(crate::ui_io::Done::GotoSearch(Box::new(SearchLoaded {
            ticket,
            items,
        })))
    });
}

/// Cancels any pending off-tab search so a stale result cannot overwrite newer items.
pub(crate) fn cancel_search(app: &mut App) {
    if let Some(goto) = app.ui.goto_anything.as_mut() {
        goto.search_ticket = None;
        if goto.notice == Some(SEARCHING_NOTICE) {
            goto.notice = None;
        }
    }
}

/// Applies finished off-tab search items if the panel is still waiting for this ticket.
pub(crate) fn apply_search(app: &mut App, loaded: SearchLoaded) {
    let Some(goto) = app.ui.goto_anything.as_mut() else {
        return;
    };
    if goto.search_ticket != Some(loaded.ticket) {
        return;
    }
    goto.search_ticket = None;
    if goto.notice == Some(SEARCHING_NOTICE) {
        goto.notice = None;
    }
    goto.items = loaded.items;
    goto.selected_index = goto.selected_index.min(goto.items.len().saturating_sub(1));
    super::update_live_preview(app);
    app.scheduler.invalidate_all();
}

#[expect(clippy::disallowed_methods, reason = "runs on a worker thread")]
fn read_text(path: &Path) -> Option<String> {
    crate::ui_io::assert_off_ui_thread("goto::read_text");
    lux_core::buffer::Buffer::read_small_text(path).ok()
}

fn run_pending_search(pending: PendingSearch) -> Vec<GotoItem> {
    match pending {
        PendingSearch::Symbol {
            display_path,
            full_path,
            sym_query,
        } => {
            let Some(content) = read_text(&full_path) else {
                return Vec::new();
            };
            let symbols =
                lux_syntax::symbols::extract_symbols_from_source(&content, Some(&display_path));
            filter_symbol_items(symbols, &display_path, &sym_query)
        }
        PendingSearch::Term {
            display_path,
            full_path,
            term_query,
        } => {
            let content = read_text(&full_path).unwrap_or_default();
            filter_term_items(&content, &display_path, &term_query)
        }
    }
}

pub(super) fn filter_symbol_items(
    symbols: Vec<lux_syntax::symbols::DocumentSymbol>,
    target_path: &str,
    sym_query: &str,
) -> Vec<GotoItem> {
    let sym_query_lower = sym_query.to_lowercase();
    let mut parents: Vec<(usize, String)> = Vec::new();
    symbols
        .into_iter()
        .filter_map(|s| {
            while parents
                .last()
                .is_some_and(|(end, _)| *end <= s.start_byte || *end < s.end_byte)
            {
                parents.pop();
            }
            let subtitle = parents
                .iter()
                .map(|(_, name)| name.as_str())
                .collect::<Vec<_>>()
                .join(" › ");
            parents.push((s.end_byte, s.name.clone()));
            if !sym_query.is_empty() && !s.name.to_lowercase().contains(&sym_query_lower) {
                return None;
            }
            Some(GotoItem {
                subtitle,
                subtitle_hits: Vec::new(),
                hits: substring_span(&s.name, sym_query).into_iter().collect(),
                label: s.name,
                detail: format!("{} :{}", s.kind.badge(), s.line),
                path: target_path.to_string(),
                line: Some(s.line),
                col: Some(s.column),
                kind: GotoItemKind::Symbol {
                    kind_badge: s.kind.badge(),
                    line: s.line,
                    col: s.column,
                },
            })
        })
        .collect()
}

pub(super) fn filter_term_items(
    content: &str,
    target_path: &str,
    term_query: &str,
) -> Vec<GotoItem> {
    let term_lower = term_query.to_lowercase();
    let mut items = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let line_num = (idx + 1) as u32;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if term_query.is_empty() || trimmed.to_lowercase().contains(&term_lower) {
            items.push(GotoItem {
                subtitle: String::new(),
                subtitle_hits: Vec::new(),
                label: trimmed.to_string(),
                hits: substring_span(trimmed, term_query).into_iter().collect(),
                detail: format!(":{line_num}"),
                path: target_path.to_string(),
                line: Some(line_num),
                col: Some(1),
                kind: GotoItemKind::Term {
                    line: line_num,
                    col: 1,
                    preview: trimmed.to_string(),
                },
            });
            if items.len() >= 60 {
                break;
            }
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use lux_platform::{FileDialogs, PlatformContext};
    use std::sync::Arc;

    #[test]
    fn filtered_outline_keeps_parent_path_and_excludes_siblings() {
        let symbols = lux_syntax::extract_symbols_from_source(
            "mod a { fn first() {} mod b { fn second() {} } } fn second() {}",
            Some("lib.rs"),
        );
        let items = filter_symbol_items(symbols, "lib.rs", "second");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].subtitle, "a › b");
        assert!(items[1].subtitle.is_empty());
    }

    struct DummyContext;
    impl PlatformContext for DummyContext {
        fn background_waker(&self) -> Arc<dyn Fn() + Send + Sync> {
            Arc::new(|| {})
        }
        fn background_dialogs(&self) -> Arc<dyn FileDialogs> {
            unimplemented!()
        }
        fn create_window(
            &self,
            _: lux_platform::WindowAttributes,
        ) -> Result<Box<dyn lux_platform::PlatformWindow>, lux_platform::PlatformError> {
            unimplemented!()
        }
        fn clipboard(&self) -> &dyn lux_platform::Clipboard {
            unimplemented!()
        }
        fn file_dialogs(&self) -> &dyn FileDialogs {
            unimplemented!()
        }
        fn exit(&self) {}
        fn request_wakeup(&self, _: std::time::Instant) {}
    }

    fn test_app() -> App {
        App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec())
    }

    #[test]
    fn off_tab_file_symbol_and_term_search_run_on_worker() {
        let dir = tempfile::tempdir().unwrap();
        let helper = dir.path().join("helper.rs");
        std::fs::write(&helper, "pub fn compute_magic() -> i32 { 42 }\n").unwrap();
        let notes = dir.path().join("notes.rs");
        std::fs::write(&notes, "// needle here\n").unwrap();

        let mut app = test_app();
        app.ui.sidebar = crate::sidebar::SidebarState::open_folder(dir.path().to_path_buf());
        app.open_goto_anything("");
        crate::ui_io::finish_all(&mut app, &DummyContext);

        // Query symbols in unopened file: returns Searching... immediately, then lands from worker.
        app.ui.goto_anything.as_mut().unwrap().query =
            crate::field::QueryField::from_text("helper@magic");
        crate::goto::refresh_and_preview(&mut app);
        assert_eq!(
            app.ui.goto_anything.as_ref().unwrap().notice,
            Some(SEARCHING_NOTICE)
        );
        assert!(app.ui.goto_anything.as_ref().unwrap().items.is_empty());

        crate::ui_io::finish_all(&mut app, &DummyContext);
        let goto = app.ui.goto_anything.as_ref().unwrap();
        assert_eq!(goto.notice, None);
        assert_eq!(goto.items.len(), 1);
        assert_eq!(goto.items[0].label, "compute_magic");

        // Query terms in another unopened file.
        app.ui.goto_anything.as_mut().unwrap().query =
            crate::field::QueryField::from_text("notes#needle");
        crate::goto::refresh_and_preview(&mut app);
        assert_eq!(
            app.ui.goto_anything.as_ref().unwrap().notice,
            Some(SEARCHING_NOTICE)
        );
        crate::ui_io::finish_all(&mut app, &DummyContext);
        let goto = app.ui.goto_anything.as_ref().unwrap();
        assert_eq!(goto.notice, None);
        assert_eq!(goto.items.len(), 1);
        assert!(goto.items[0].label.contains("needle"));
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "blocking filesystem I/O")]
    fn ui_thread_guard_panics_on_worker_only_fs_call() {
        let _ui = crate::ui_io::enter_ui_thread();
        let _ = read_text(Path::new("/nonexistent"));
    }
}
