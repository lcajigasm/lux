//! Goto Anything (G09 / ST07): unified fuzzy file jumping, :line, @symbol, #term, and transient live preview.

use std::path::PathBuf;

use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_platform::event::KeyEvent;
use lux_platform::{Key, NamedKey, PlatformContext};
use lux_ui::goto_anything::RecentFiles;
use lux_ui::tabs::TabId;

pub(crate) mod display;
pub(crate) mod history;
pub(crate) mod preview;
mod search;
pub(crate) mod symbols;
pub(crate) mod worker;

/// Classification of a Goto Anything result item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GotoItemKind {
    File {
        line: Option<u32>,
        col: Option<u32>,
    },
    Symbol {
        kind_badge: &'static str,
        line: u32,
        col: u32,
    },
    Term {
        line: u32,
        col: u32,
        preview: String,
    },
}

/// A unified result entry rendered in the Goto Anything floating modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GotoItem {
    pub(crate) label: String,
    /// Byte ranges of `label` the query matched, as the matcher aligned it.
    pub(crate) hits: Vec<std::ops::Range<usize>>,
    pub(crate) detail: String,
    /// Second line of a file row: where the file lives, relative to the
    /// folder or `~`-abbreviated. Empty for symbol and term rows.
    pub(crate) subtitle: String,
    /// Byte ranges of `subtitle` the query matched.
    pub(crate) subtitle_hits: Vec<std::ops::Range<usize>>,
    pub(crate) path: String,
    pub(crate) line: Option<u32>,
    pub(crate) col: Option<u32>,
    pub(crate) kind: GotoItemKind,
}

/// Snapshot of document state before Goto Anything was opened, used for transient preview rollback on Escape.
#[derive(Debug, Clone)]
pub(crate) struct GotoSnapshot {
    pub(crate) revision: u64,
    pub(crate) active_tab: Option<TabId>,
    /// The focused split group, which dismissing focuses again.
    pub(crate) group: usize,
    pub(crate) cursors: lux_core::multicursor::MultiCursor,
    pub(crate) scroll_x: f32,
    pub(crate) scroll_y: f32,
    /// Other open tabs whose caret a preview moved.
    pub(crate) touched: Vec<preview::TouchedTab>,
}

impl GotoSnapshot {
    pub(crate) fn take(app: &crate::app::App) -> Self {
        Self {
            revision: app.buffer.revision(),
            active_tab: app.documents.active_tab,
            group: app.ui.split.active_pane,
            cursors: app.cursors.clone(),
            scroll_x: app.viewport.scroll_x,
            scroll_y: app.viewport.scroll_y,
            touched: Vec::new(),
        }
    }
}

/// Mode of operation for Goto Anything / Goto Symbol in Project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum GotoMode {
    #[default]
    Anything,
    ProjectSymbols,
    Locations(crate::lsp::navigation::Kind),
}

pub(crate) struct GotoState {
    pub(crate) mode: GotoMode,
    pub(crate) locations: Vec<GotoItem>,
    pub(crate) accept_on_load: bool,
    pub(crate) query: crate::field::QueryField,
    pub(crate) selected_index: usize,
    pub(crate) recent_files: RecentFiles,
    pub(crate) history: Vec<String>,
    pub(crate) snapshot: Option<GotoSnapshot>,
    pub(crate) cached_candidates: Vec<String>,
    pub(crate) items: Vec<GotoItem>,
    /// Index state shown in the input, e.g. while the first scan runs.
    pub(crate) notice: Option<&'static str>,
    pub(crate) motion: crate::overlay_motion::OverlayMotion,
    /// The preview read the panel waits for; any other result is stale.
    pub(crate) preview: Option<preview::Ticket>,
    pub(crate) candidates_ticket: Option<u64>,
    pub(crate) search_ticket: Option<u64>,
}

impl Default for GotoState {
    fn default() -> Self {
        Self {
            mode: GotoMode::default(),
            locations: Vec::new(),
            accept_on_load: false,
            query: crate::field::QueryField::new(),
            selected_index: 0,
            recent_files: RecentFiles::new(),
            history: Vec::new(),
            snapshot: None,
            cached_candidates: Vec::new(),
            items: Vec::new(),
            notice: None,
            motion: crate::overlay_motion::OverlayMotion::open(),
            preview: None,
            candidates_ticket: None,
            search_ticket: None,
        }
    }
}

impl GotoState {
    pub(crate) fn new(app: &crate::app::App) -> Self {
        let mut state = Self {
            mode: GotoMode::Anything,
            snapshot: Some(GotoSnapshot::take(app)),
            cached_candidates: search::collect_candidates(app),
            ..Self::default()
        };
        state.refresh_results(app);
        state
    }

    pub(crate) fn new_project_symbols(app: &crate::app::App) -> Self {
        let mut state = Self {
            mode: GotoMode::ProjectSymbols,
            snapshot: Some(GotoSnapshot::take(app)),
            ..Self::default()
        };
        state.refresh_results(app);
        state
    }

    /// File results carry a path line, so the card uses two-line rows.
    pub(crate) fn two_line(&self) -> bool {
        self.items.iter().any(|item| !item.subtitle.is_empty())
    }

    pub(crate) fn record_open(&mut self, path: &str) {
        self.recent_files.record_open(path);
        if !self.history.contains(&path.to_string()) {
            self.history.push(path.to_string());
        }
    }

    pub(crate) fn refresh_results(&mut self, app: &crate::app::App) {
        if matches!(self.mode, GotoMode::Locations(_)) {
            crate::lsp::navigation::filter(self);
            return;
        }
        if self.mode == GotoMode::ProjectSymbols {
            (self.items, self.notice) = symbols::items(app, &self.query);
            return;
        }
        match search::compute_items(
            app,
            &self.query,
            &self.cached_candidates,
            &self.recent_files,
        ) {
            search::SearchResult::Ready(items) => {
                self.items = items;
                self.notice = None;
            }
            search::SearchResult::Pending(_) => {
                self.items.clear();
                self.notice = Some(worker::SEARCHING_NOTICE);
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn select_next(&mut self, total: usize) {
        if total > 0 && self.selected_index + 1 < total {
            self.selected_index += 1;
        }
    }

    #[cfg(test)]
    pub(crate) fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }
}

/// Closes the panel the way Escape does: the transient tab is discarded
/// and the editor goes back to where the panel was opened. Every path that
/// closes the panel without Enter comes here. `true` if it was open.
pub(crate) fn close(app: &mut crate::app::App) -> bool {
    let Some(goto) = app.ui.goto_anything.take() else {
        return false;
    };
    preview::dismiss(app, goto);
    true
}

pub(crate) fn handle_goto_key(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    event: &KeyEvent,
) -> bool {
    let (total, two_line) = if let Some(goto) = app.ui.goto_anything.as_ref() {
        (goto.items.len(), goto.two_line())
    } else {
        return false;
    };
    let metrics = crate::modal::ModalMetrics::from_app(app);
    let visible = crate::overlay_list::visible_rows_for(
        metrics.vp_height,
        metrics.tab_bar_height,
        metrics.status_bar,
        metrics.scale,
        total,
        two_line,
    );

    match &event.key {
        Key::Named(NamedKey::Escape) => {
            close(app);
            crate::focus::focus_editor(app);
            app.scheduler.invalidate_all();
            true
        }
        key if {
            let Some(goto) = app.ui.goto_anything.as_mut() else {
                return false;
            };
            crate::overlay_list::nudge(&mut goto.selected_index, total, visible, key)
        } =>
        {
            update_live_preview(app);
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Backspace) => {
            if let Some(goto) = app.ui.goto_anything.as_mut() {
                goto.query.pop();
                goto.selected_index = 0;
            }
            refresh_and_preview(app);
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) => {
            if crate::lsp::navigation::accept(app, ctx) {
                return true;
            }
            let (target_path, line, col) = {
                let Some(goto) = &app.ui.goto_anything else {
                    return false;
                };
                if let Some(item) = goto.items.get(goto.selected_index) {
                    (item.path.clone(), item.line, item.col)
                } else {
                    (String::new(), None, None)
                }
            };

            if target_path.is_empty() {
                // Nothing to open: leave as Escape does.
                close(app);
            } else if let Some(mut goto) = app.ui.goto_anything.take() {
                if let Some(origin) = goto.snapshot.take() {
                    history::record(app, origin);
                }
                goto.record_open(&target_path);
                crate::ui_io::cancel_latest(app);
                execute_goto(app, ctx, &target_path, line, col);
            }
            crate::focus::focus_editor(app);
            app.scheduler.invalidate_all();
            true
        }
        Key::Character(s) => {
            if !app.modifiers.meta && !app.modifiers.control {
                if let Some(goto) = app.ui.goto_anything.as_mut() {
                    goto.query.push_str(s);
                    goto.selected_index = 0;
                }
                refresh_and_preview(app);
                app.scheduler.invalidate_all();
                return true;
            }
            false
        }
        _ => false,
    }
}

pub(crate) fn refresh_and_preview(app: &mut crate::app::App) {
    let (mode, query, candidates, recent_files) = if let Some(goto) = &app.ui.goto_anything {
        (
            goto.mode,
            goto.query.clone(),
            goto.cached_candidates.clone(),
            goto.recent_files.clone(),
        )
    } else {
        return;
    };

    worker::cancel_search(app);
    if matches!(mode, GotoMode::Locations(_)) {
        preview::cancel(app);
        if let Some(goto) = app.ui.goto_anything.as_mut() {
            crate::lsp::navigation::filter(goto);
        }
        update_live_preview(app);
        return;
    }
    if mode == GotoMode::ProjectSymbols {
        let (items, notice) = symbols::items(app, &query);
        if let Some(goto) = app.ui.goto_anything.as_mut() {
            goto.items = items;
            goto.notice = notice;
        }
        update_live_preview(app);
        return;
    }

    match search::compute_items(app, &query, &candidates, &recent_files) {
        search::SearchResult::Ready(items) => {
            if let Some(goto) = app.ui.goto_anything.as_mut() {
                goto.items = items;
                if goto.notice == Some(worker::SEARCHING_NOTICE) {
                    goto.notice = None;
                }
            }
            update_live_preview(app);
        }
        search::SearchResult::Pending(pending) => {
            preview::cancel(app);
            worker::request_search(app, pending);
        }
    }
}

pub(crate) fn update_live_preview(app: &mut crate::app::App) {
    let (target_path, line, col) = {
        let Some(goto) = &app.ui.goto_anything else {
            return;
        };
        if let Some(item) = goto.items.get(goto.selected_index) {
            (item.path.clone(), item.line, item.col)
        } else {
            return;
        }
    };
    // Whatever is selected now, an earlier read is no longer wanted.
    preview::cancel(app);

    if !target_path.is_empty() {
        let path = PathBuf::from(&target_path);
        let matches = |p: &PathBuf| p == &path || p.ends_with(&path);
        // An unsaved tab is listed by its title.
        let titled = |id: TabId| {
            let tabs = app.documents.tabs.tabs();
            tabs.iter().any(|t| t.id == id && t.title == target_path)
        };
        let is_current = match &app.documents.path {
            Some(p) => matches(p),
            None => {
                search::names_unsaved_current(&target_path)
                    || app.documents.active_tab.is_some_and(titled)
            }
        };
        if !is_current {
            let open = app
                .documents
                .entries
                .iter()
                .find(|e| match &e.path {
                    Some(p) => matches(p),
                    None => titled(e.tab_id),
                })
                .map(|e| e.tab_id);
            match open {
                Some(tab_id) => {
                    preview::note_touched(app, tab_id);
                    app.switch_to_tab(tab_id);
                    if !preview::is_transient(&app.documents, tab_id) {
                        preview::discard(app);
                    }
                }
                None => {
                    // Read off the UI thread; the line is applied on arrival.
                    preview::request(app, resolve(app, &path), line, col);
                    return;
                }
            }
        } else if let Some(tab_id) = app.documents.active_tab {
            preview::note_touched(app, tab_id);
        }
    }

    if let Some(line_num) = line {
        jump_to_preview(app, line_num, col);
    }
}

/// `path` as given, or under the workspace root when it is relative.
fn resolve(app: &crate::app::App, path: &std::path::Path) -> PathBuf {
    if path.is_relative()
        && let Some(sidebar) = &app.ui.sidebar
        && let Some(root) = &sidebar.workspace_root
    {
        root.join(path)
    } else {
        path.to_path_buf()
    }
}

pub(crate) fn execute_goto(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    target_path: &str,
    line: Option<u32>,
    col: Option<u32>,
) {
    let path = PathBuf::from(target_path);
    let full_path = resolve(app, &path);

    let root = app
        .ui
        .sidebar
        .as_ref()
        .and_then(|sidebar| sidebar.workspace_root.as_deref());
    let existing_tab = app.documents.entries.iter().find(|e| {
        e.path.as_ref().is_some_and(|p| {
            p == &path
                || p == &full_path
                || (path.is_relative()
                    && root
                        .and_then(|root| display::folder_relative(p, root))
                        .as_ref()
                        == Some(&path))
        }) || app
            .documents
            .tabs
            .tabs()
            .iter()
            .find(|t| t.id == e.tab_id)
            .is_some_and(|t| t.title == target_path)
    });

    if let Some(entry) = existing_tab {
        let tab_id = entry.tab_id;
        app.switch_to_tab(tab_id);
        if preview::is_transient(&app.documents, tab_id) {
            // Enter on the previewed file keeps it, as an ordinary tab.
            preview::promote(app);
            crate::lsp::sync_opened_document(app, ctx);
        } else {
            preview::discard(app);
        }
        if let Some(line_num) = line {
            jump_to_line_and_col(app, line_num, col);
        }
    } else {
        preview::discard(app);
        // The document worker reads the file; the cursor moves when it lands.
        crate::document::open_queue::open_at(app, Some(ctx), full_path, line, col);
    }
}

pub(crate) fn jump_to_preview(app: &mut crate::app::App, line: u32, col: Option<u32>) {
    if matches!(
        app.ui.goto_anything.as_ref().map(|g| g.mode),
        Some(GotoMode::Locations(_))
    ) {
        let pos = crate::lsp::navigation::position(app, line, col);
        place_caret(app, pos);
    } else {
        jump_to_line_and_col(app, line, col);
    }
}

pub(crate) fn jump_to_line(app: &mut crate::app::App, line_one_based: u32) {
    jump_to_line_and_col(app, line_one_based, None);
}

pub(crate) fn jump_to_line_and_col(
    app: &mut crate::app::App,
    line_one_based: u32,
    col_one_based: Option<u32>,
) {
    let total_lines = app.buffer.len_lines();
    if total_lines == 0 {
        return;
    }
    let target_line = (line_one_based.saturating_sub(1) as usize).min(total_lines - 1);
    let target_col = col_one_based
        .map(|c| c.saturating_sub(1) as usize)
        .unwrap_or(0);
    let line_start = app.buffer.line_start_byte(target_line).unwrap_or(0);
    let next_line_start = app
        .buffer
        .line_start_byte(target_line + 1)
        .unwrap_or(line_start + app.buffer.len_chars());
    let byte_offset = (line_start + target_col).min(next_line_start);
    let pos = Position::from_byte(&app.buffer, byte_offset);
    place_caret(app, pos);
}

fn place_caret(app: &mut crate::app::App, pos: Position) {
    let target_line = pos.line;
    app.cursors = lux_core::multicursor::MultiCursor::new(Selection::cursor(pos));
    app.reset_goal_columns();

    let line_height = app.editor_view.metrics().line_height.max(1.0);
    let target_y = target_line as f32 * line_height;
    let half_h = app.viewport.height * 0.4;
    app.viewport.scroll_y = (target_y - half_h).max(0.0);
    app.scheduler.invalidate_all();
}

#[cfg(test)]
mod tests;
