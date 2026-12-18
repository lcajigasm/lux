//! The transient preview tab of Goto Anything (ST-NAV-01).
//!
//! Arrowing onto a file that is not open reads it on a `ui_io` worker and
//! shows it in the window's single transient tab when the text arrives.
//! The next preview replaces that tab's document. Every way of closing the
//! panel other than Enter discards it (`dismiss`), so it lives only while
//! the panel is open. It becomes an ordinary tab on Enter, on an edit, or
//! on a save; a reload from disk is not an edit and keeps it transient.
//! Reads go to one latest-wins worker: a request the selection has left
//! before the worker took it is never read, and a read the panel stopped
//! waiting for (the selection moved on, or the panel closed) is dropped
//! when it lands.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use lux_core::buffer::Buffer;
use lux_core::huge_file::{HugeFilePolicy, classify_path};
use lux_core::multicursor::MultiCursor;
use lux_ui::tabs::TabId;

use crate::app::App;
use crate::document::{DocumentEntry, Documents};

/// Shown in the panel input when the selected file is at or above the
/// huge-file threshold: previews never load a huge file. Enter opens it.
pub(crate) const TOO_LARGE_NOTICE: &str = "Too large to preview: Enter opens it";
/// Shown when the selected file could not be read (binary, missing, …).
pub(crate) const UNREADABLE_NOTICE: &str = "Cannot preview this file";

/// The window's one transient tab, and the history state it was loaded
/// at: any other state means it was edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Transient {
    pub(crate) id: TabId,
    baseline: u64,
}

/// State before a non-Goto transient preview started (sidebar single-click,
/// or Find Results), restored on Escape.
#[derive(Debug, Clone)]
pub(crate) struct PreviewOrigin {
    pub(crate) active_tab: Option<TabId>,
    pub(crate) group: usize,
    pub(crate) cursors: MultiCursor,
    pub(crate) scroll_x: f32,
    pub(crate) scroll_y: f32,
    pub(crate) touched: Vec<TouchedTab>,
}

/// Transient-tab state kept beside the tab strip.
#[derive(Debug, Default)]
pub(crate) struct PreviewTab {
    transient: Option<Transient>,
    /// Pending standalone (non-Goto) preview read, if any.
    pending: Option<Ticket>,
    /// Origin state before a standalone preview began, restored on Escape.
    origin: Option<PreviewOrigin>,
}

/// A caret a preview moved in an already-open tab, restored on Escape.
#[derive(Debug, Clone)]
pub(crate) struct TouchedTab {
    pub(crate) id: TabId,
    pub(crate) cursors: MultiCursor,
    pub(crate) scroll_x: f32,
    pub(crate) scroll_y: f32,
}

/// Identifies one preview read; process-wide so a result from a closed
/// panel can never match the ticket of a panel opened later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ticket(u64);

static NEXT_TICKET: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
enum Refusal {
    TooLarge,
    Unreadable,
}

/// A finished preview read, applied on the UI thread by `ui_io::poll`.
pub(crate) struct Loaded {
    ticket: Ticket,
    path: PathBuf,
    line: Option<u32>,
    col: Option<u32>,
    result: Result<Buffer, Refusal>,
}

/// The transient tab, if it is still open.
pub(crate) fn transient(documents: &Documents) -> Option<TabId> {
    let id = documents.strip.preview.transient?.id;
    documents
        .entries
        .iter()
        .any(|e| e.tab_id == id)
        .then_some(id)
}

pub(crate) fn is_transient(documents: &Documents, id: TabId) -> bool {
    transient(documents) == Some(id)
}

/// Whether a standalone (non-Goto) preview read is still in flight.
#[cfg(test)]
pub(crate) fn is_pending(app: &App) -> bool {
    app.documents.strip.preview.pending.is_some()
}

/// Whether a standalone preview rollback snapshot is active.
pub(crate) fn has_standalone_origin(app: &App) -> bool {
    app.documents.strip.preview.origin.is_some()
}

/// Clears any standalone preview rollback state (e.g. when the user
/// manually switches to another tab or opens a file permanently).
pub(crate) fn clear_origin(app: &mut App) {
    if app.documents.strip.preview.pending.take().is_some() {
        crate::ui_io::cancel_latest(app);
    }
    app.documents.strip.preview.origin = None;
}

/// Promotes the transient tab if it is showing `path`, returning `true`.
pub(crate) fn promote_if_path(app: &mut App, path: &Path) -> bool {
    let Some(id) = transient(&app.documents) else {
        return false;
    };
    let matches_path = app
        .documents
        .entries
        .iter()
        .find(|e| e.tab_id == id)
        .is_some_and(|e| e.path.as_deref() == Some(path));
    if !matches_path {
        return false;
    }
    if app.documents.active_tab != Some(id) {
        app.switch_to_tab(id);
    }
    promote(app);
    true
}

/// Opens `path` in the window's single transient preview tab (or switches to
/// it if already open), recording the previous tab, carets, and scroll so
/// Escape can restore them. Used by sidebar single-click, and Find Results.
pub(crate) fn preview_file(app: &mut App, path: PathBuf, line: Option<u32>, col: Option<u32>) {
    settle(app);
    if app.documents.strip.preview.origin.is_none() {
        app.documents.strip.preview.origin = Some(PreviewOrigin {
            active_tab: app.documents.active_tab,
            group: app.ui.split.active_pane,
            cursors: app.cursors.clone(),
            scroll_x: app.viewport.scroll_x,
            scroll_y: app.viewport.scroll_y,
            touched: Vec::new(),
        });
    }

    if let Some(tab_id) = app
        .documents
        .entries
        .iter()
        .find(|e| e.path.as_deref() == Some(path.as_path()))
        .map(|e| e.tab_id)
    {
        if app.documents.strip.preview.pending.take().is_some() {
            crate::ui_io::cancel_latest(app);
        }
        if !is_transient(&app.documents, tab_id) {
            note_touched_origin(app, tab_id);
            discard(app);
        }
        if app.documents.active_tab != Some(tab_id) {
            app.switch_to_tab(tab_id);
        }
        if let Some(line) = line {
            super::jump_to_line_and_col(app, line, col);
        }
        app.scheduler.invalidate_all();
        return;
    }

    if app.ui.dialogs.jobs.waker().is_none()
        && let Some(wake) = app.ui.session.waker()
    {
        app.ui.dialogs.jobs.set_wake(wake);
    }
    let ticket = Ticket(NEXT_TICKET.fetch_add(1, Ordering::Relaxed));
    app.documents.strip.preview.pending = Some(ticket);
    crate::ui_io::spawn_latest(app, None, move || {
        Some(crate::ui_io::Done::Preview(Box::new(read(
            ticket, path, line, col,
        ))))
    });
}

fn note_touched_origin(app: &mut App, id: TabId) {
    let Some(origin) = app.documents.strip.preview.origin.as_ref() else {
        return;
    };
    if origin.active_tab == Some(id) || origin.touched.iter().any(|t| t.id == id) {
        return;
    }
    let touched = if app.documents.active_tab == Some(id) {
        TouchedTab {
            id,
            cursors: app.cursors.clone(),
            scroll_x: app.viewport.scroll_x,
            scroll_y: app.viewport.scroll_y,
        }
    } else {
        let Some(entry) = app.documents.entries.iter().find(|e| e.tab_id == id) else {
            return;
        };
        TouchedTab {
            id,
            cursors: entry.cursors.clone(),
            scroll_x: entry.scroll_x,
            scroll_y: entry.scroll_y,
        }
    };
    if let Some(origin) = app.documents.strip.preview.origin.as_mut() {
        origin.touched.push(touched);
    }
}

/// Asks the preview worker for `path`, replacing any request it has not
/// started yet; the panel waits for this ticket only.
pub(crate) fn request(app: &mut App, path: PathBuf, line: Option<u32>, col: Option<u32>) {
    let ticket = Ticket(NEXT_TICKET.fetch_add(1, Ordering::Relaxed));
    let Some(goto) = app.ui.goto_anything.as_mut() else {
        return;
    };
    goto.preview = Some(ticket);
    crate::ui_io::spawn_latest(app, None, move || {
        Some(crate::ui_io::Done::Preview(Box::new(read(
            ticket, path, line, col,
        ))))
    });
}

/// The panel no longer waits for any preview read; one not started yet
/// is not read at all.
pub(crate) fn cancel(app: &mut App) {
    crate::ui_io::cancel_latest(app);
    if let Some(goto) = app.ui.goto_anything.as_mut() {
        goto.preview = None;
        goto.accept_on_load = false;
        if matches!(goto.notice, Some(TOO_LARGE_NOTICE | UNREADABLE_NOTICE)) {
            goto.notice = None;
        }
    }
}

/// Tests: every path the preview worker has read, in order.
#[cfg(test)]
pub(crate) static READS: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

fn read(ticket: Ticket, path: PathBuf, line: Option<u32>, col: Option<u32>) -> Loaded {
    #[cfg(test)]
    if let Ok(mut reads) = READS.lock() {
        reads.push(path.clone());
    }
    let policy = HugeFilePolicy::default();
    let result = match classify_path(&path, policy) {
        Ok(class) if class.is_huge() => Err(Refusal::TooLarge),
        Ok(_) => Buffer::open_with_policy(&path, policy).map_err(|_| Refusal::Unreadable),
        Err(_) => Err(Refusal::Unreadable),
    };
    Loaded {
        ticket,
        path,
        line,
        col,
        result,
    }
}

/// Shows a finished read, unless the requester moved on or closed.
pub(crate) fn apply(app: &mut App, loaded: Loaded, ctx: &dyn lux_platform::PlatformContext) {
    if let Some(goto) = app.ui.goto_anything.as_mut()
        && goto.preview == Some(loaded.ticket)
    {
        goto.preview = None;
        match loaded.result {
            Ok(buffer) => {
                show(app, loaded.path, buffer);
                if let Some(line) = loaded.line {
                    super::jump_to_preview(app, line, loaded.col);
                }
                if app
                    .ui
                    .goto_anything
                    .as_ref()
                    .is_some_and(|g| g.accept_on_load)
                {
                    crate::lsp::navigation::accept(app, ctx);
                }
            }
            Err(Refusal::TooLarge) => {
                goto.notice = Some(if matches!(goto.mode, super::GotoMode::Locations(_)) {
                    UNREADABLE_NOTICE
                } else {
                    TOO_LARGE_NOTICE
                });
            }
            Err(Refusal::Unreadable) => goto.notice = Some(UNREADABLE_NOTICE),
        }
        app.scheduler.invalidate_all();
        return;
    }
    if app.documents.strip.preview.pending == Some(loaded.ticket) {
        app.documents.strip.preview.pending = None;
        match loaded.result {
            Ok(buffer) => {
                show(app, loaded.path, buffer);
                if let Some(line) = loaded.line {
                    super::jump_to_line_and_col(app, line, loaded.col);
                }
            }
            Err(Refusal::TooLarge) => {
                app.documents.message = Some(TOO_LARGE_NOTICE.into());
            }
            Err(Refusal::Unreadable) => {
                app.documents.message = Some(UNREADABLE_NOTICE.into());
            }
        }
        app.scheduler.invalidate_all();
    }
}

/// Puts `buffer` in the transient tab, creating the tab if there is none.
fn show(app: &mut App, path: PathBuf, buffer: Buffer) {
    let title = path
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("Untitled")
        .to_string();
    let id = match transient(&app.documents) {
        Some(id) => {
            if app.documents.active_tab == Some(id) {
                // The old preview is discarded, not synced back.
                app.documents.active_tab = None;
            }
            if let Some(entry) = app.documents.entries.iter_mut().find(|e| e.tab_id == id) {
                *entry = DocumentEntry::new(id, Some(path), buffer);
            }
            app.documents.tabs.set_title(id, title);
            id
        }
        None => {
            app.sync_active_document_to_entry();
            let id = app.documents.tabs.open(title);
            app.documents
                .entries
                .push(DocumentEntry::new(id, Some(path), buffer));
            id
        }
    };
    app.switch_to_tab(id);
    app.documents.strip.preview.transient = Some(Transient {
        id,
        baseline: app.history.state_id(),
    });
}

/// Tests: marks open tab `id` as the transient preview, as `show` does.
#[cfg(test)]
pub(crate) fn mark_transient(app: &mut App, id: TabId) {
    app.documents.strip.preview.transient = Some(Transient {
        id,
        baseline: app.history.state_id(),
    });
}

/// The transient tab becomes an ordinary tab.
pub(crate) fn promote(app: &mut App) {
    let had = app.documents.strip.preview.transient.take().is_some();
    app.documents.strip.preview.pending = None;
    app.documents.strip.preview.origin = None;
    if had {
        app.scheduler.invalidate_all();
    }
}

/// Promotes the transient tab if it is the active one.
pub(crate) fn promote_active(app: &mut App) {
    if let Some(id) = transient(&app.documents)
        && app.documents.active_tab == Some(id)
    {
        promote(app);
    }
}

/// A reload of `path` from disk changed the transient tab's history
/// without the user editing it: it stays transient at its new state.
pub(crate) fn note_reload(app: &mut App, path: &Path) {
    let Some(t) = app.documents.strip.preview.transient else {
        return;
    };
    let Some(entry) = app.documents.entries.iter().find(|e| e.tab_id == t.id) else {
        return;
    };
    if entry.path.as_deref() != Some(path) {
        return;
    }
    let baseline = if app.documents.active_tab == Some(t.id) {
        app.history.state_id()
    } else {
        entry.history.state_id()
    };
    app.documents.strip.preview.transient = Some(Transient { baseline, ..t });
}

/// An edit makes the transient tab permanent. Cheap: one comparison.
pub(crate) fn settle(app: &mut App) {
    let Some(t) = app.documents.strip.preview.transient else {
        return;
    };
    let state = if app.documents.active_tab == Some(t.id) {
        Some(app.history.state_id())
    } else {
        app.documents
            .entries
            .iter()
            .find(|e| e.tab_id == t.id)
            .map(|e| e.history.state_id())
    };
    if state.is_some_and(|s| s != t.baseline) {
        promote(app);
    }
}

/// Closes the transient tab without a trace: no reopen entry, no session
/// entry. If it was active, its neighbor becomes active.
pub(crate) fn discard(app: &mut App) {
    let Some(id) = transient(&app.documents) else {
        app.documents.strip.preview.transient = None;
        return;
    };
    app.documents.strip.preview.transient = None;
    let was_active = app.documents.active_tab == Some(id);
    // In a split, the preview's neighbor in its own group, so focus does
    // not jump to the group of its neighbor in the global order.
    let in_group = crate::split::tabs::focused_neighbor(app, id);
    app.documents.tabs.discard(id);
    app.documents.entries.retain(|e| e.tab_id != id);
    if was_active {
        app.documents.active_tab = None;
        if let Some(next) = in_group.or_else(|| app.documents.tabs.active().map(|t| t.id)) {
            app.switch_to_tab(next);
        }
    }
    app.scheduler.invalidate_all();
}

/// Remembers the caret of open tab `id` before a preview moves it.
pub(crate) fn note_touched(app: &mut App, id: TabId) {
    let Some(goto) = app.ui.goto_anything.as_mut() else {
        return;
    };
    let Some(snapshot) = goto.snapshot.as_mut() else {
        return;
    };
    if snapshot.active_tab == Some(id) || snapshot.touched.iter().any(|t| t.id == id) {
        return;
    }
    let touched = if app.documents.active_tab == Some(id) {
        TouchedTab {
            id,
            cursors: app.cursors.clone(),
            scroll_x: app.viewport.scroll_x,
            scroll_y: app.viewport.scroll_y,
        }
    } else {
        let Some(entry) = app.documents.entries.iter().find(|e| e.tab_id == id) else {
            return;
        };
        TouchedTab {
            id,
            cursors: entry.cursors.clone(),
            scroll_x: entry.scroll_x,
            scroll_y: entry.scroll_y,
        }
    };
    snapshot.touched.push(touched);
}

/// The panel closed without Enter: back to the tab, carets and scroll
/// from before the panel opened, with the transient tab gone. Callers go
/// through `goto::close`.
pub(crate) fn dismiss(app: &mut App, mut goto: super::GotoState) {
    crate::ui_io::cancel_latest(app);
    let Some(snapshot) = goto.snapshot.take() else {
        discard(app);
        return;
    };
    if app.ui.split.is_active()
        && snapshot.group != app.ui.split.active_pane
        && snapshot.group < app.ui.split.panes.len()
    {
        app.focus_group(snapshot.group);
    }
    if let Some(origin) = snapshot.active_tab
        && app.documents.active_tab != Some(origin)
    {
        app.switch_to_tab(origin);
    }
    discard(app);
    for touched in snapshot.touched {
        if let Some(entry) = app
            .documents
            .entries
            .iter_mut()
            .find(|e| e.tab_id == touched.id)
        {
            entry.cursors = touched.cursors;
            entry.scroll_x = touched.scroll_x;
            entry.scroll_y = touched.scroll_y;
        }
    }
    app.cursors = snapshot.cursors;
    app.viewport.scroll_x = snapshot.scroll_x;
    app.viewport.scroll_y = snapshot.scroll_y;
    app.reset_goal_columns();
}

/// Dismisses a standalone (non-Goto) preview on Escape: discards the
/// transient tab and restores the previous tab, carets, and scroll.
/// Returns `true` if a preview origin was restored.
pub(crate) fn dismiss_standalone(app: &mut App) -> bool {
    settle(app);
    let Some(origin) = app.documents.strip.preview.origin.take() else {
        return false;
    };
    if app.documents.strip.preview.pending.take().is_some() {
        crate::ui_io::cancel_latest(app);
    }
    if app.ui.split.is_active()
        && origin.group != app.ui.split.active_pane
        && origin.group < app.ui.split.panes.len()
    {
        app.focus_group(origin.group);
    }
    if let Some(origin_tab) = origin.active_tab
        && app.documents.active_tab != Some(origin_tab)
        && app.documents.entries.iter().any(|e| e.tab_id == origin_tab)
    {
        app.switch_to_tab(origin_tab);
    }
    discard(app);
    for touched in origin.touched {
        if let Some(entry) = app
            .documents
            .entries
            .iter_mut()
            .find(|e| e.tab_id == touched.id)
        {
            entry.cursors = touched.cursors;
            entry.scroll_x = touched.scroll_x;
            entry.scroll_y = touched.scroll_y;
        }
    }
    app.cursors = origin.cursors;
    app.viewport.scroll_x = origin.scroll_x;
    app.viewport.scroll_y = origin.scroll_y;
    app.reset_goal_columns();
    app.scheduler.invalidate_all();
    true
}
