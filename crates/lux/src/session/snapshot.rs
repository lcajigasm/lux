//! Writing the session (ADR 0019). The UI thread takes a cheap snapshot —
//! rope clones, cursor positions, and each tab's undo history shared
//! through an `Arc` that is rebuilt only when that history changed, by a
//! clone that copies pointers to shared undo steps, never their text — and
//! hands it to the shared latest-only worker. The worker turns drafts into
//! text, encodes the histories, and writes everything transactionally:
//! history files first, then the session JSON atomically, then it prunes
//! history files the new JSON no longer names.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use lux_core::buffer::Buffer;
use lux_core::history::{History, codec};
use lux_core::multicursor::MultiCursor;
use lux_workspace::WindowFrame;
use lux_workspace::session::{CursorState, Session, TabState};
use lux_workspace::session_store::{self, LayoutState, PaneState};

use crate::app::App;
use crate::latest_worker::LatestWorker;
use crate::split::LayoutPreset;

/// What one tab contributes beyond its JSON: the text to store as a draft
/// and the history to encode against that text.
pub(crate) struct TabPayload {
    buffer: Buffer,
    draft: bool,
    history: Option<Arc<History>>,
}

/// Everything the worker needs to write one session.
pub(crate) struct Snapshot {
    file: PathBuf,
    /// The folderless window's session in the same data directory, which
    /// also keeps the window frame (see `place::mirror_global`).
    global: PathBuf,
    session: Session,
    payloads: Vec<TabPayload>,
    frame: Option<WindowFrame>,
    clean: bool,
    /// Where the history files of a restore's unlanded tabs live, when
    /// that is not this session's own history directory.
    pending_history: Option<PathBuf>,
}

/// Keyed by session file: a write still waiting for the project the user
/// just left is never replaced by a write for the project now open.
static SESSION_WRITER: LatestWorker<Snapshot> = LatestWorker::keyed(
    "lux-session",
    |snapshot| {
        let _ = write(snapshot);
    },
    |a, b| a.file == b.file,
);

/// Queues a session write on the worker. Returns at once.
pub(crate) fn submit(app: &mut App) {
    let snapshot = take(app, false);
    SESSION_WRITER.submit(snapshot);
}

/// Writes the session on the calling thread and marks it a clean exit.
/// Only the quit path calls this: the process must not exit before the
/// newest state is on disk.
pub(crate) fn write_now(app: &mut App, clean: bool) -> std::io::Result<()> {
    let snapshot = take(app, clean);
    SESSION_WRITER.run_now(snapshot, write)
}

/// Waits until every queued session write is on disk. Tests only.
#[cfg(test)]
pub(crate) fn wait_written() {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while SESSION_WRITER.busy() {
        assert!(std::time::Instant::now() < deadline, "session writer stuck");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// The session file for the project open right now. Recomputed on every
/// call, so opening, adding or closing folders moves later writes to the
/// new project's file instead of the one the window was restored from.
pub(crate) fn current_file(app: &App) -> PathBuf {
    file_for(app, workspace_root(app))
}

fn file_for(app: &App, root: Option<&Path>) -> PathBuf {
    match &app.ui.session.data_dir {
        Some(dir) => session_store::session_file(dir, root),
        None => super::location::session_file(root),
    }
}

fn workspace_root(app: &App) -> Option<&Path> {
    app.ui
        .sidebar
        .as_ref()
        .and_then(|s| s.workspace_root.as_deref())
}

/// Builds the snapshot. Cost is a rope clone per tab plus, for each tab
/// whose history changed since the last snapshot, a history clone that is
/// linear in its number of undo steps and independent of their text.
fn take(app: &mut App, clean: bool) -> Snapshot {
    let file = current_file(app);
    let mut session = Session::new();
    if let Some(root) = workspace_root(app) {
        session.folders.push(root.to_path_buf());
    }
    let line_height = app.editor_view.metrics().line_height.max(1.0);
    let order: Vec<_> = app
        .documents
        .tabs
        .tabs()
        .iter()
        .map(|t| (t.id, t.title.clone(), t.pinned))
        .collect();
    let mut payloads = Vec::new();
    let mut index_of_tab = HashMap::new();
    let mut seen_histories = HashMap::new();
    let only_one = app.documents.entries.len() <= 1;
    // A Goto Anything preview is not part of the session (ST-NAV-01); an
    // edited one was already promoted by `settle`.
    crate::goto::preview::settle(app);
    let transient = crate::goto::preview::transient(&app.documents);

    for (tab_id, title, pinned) in order {
        if Some(tab_id) == transient {
            continue;
        }
        let active = app.documents.active_tab == Some(tab_id);
        let Some(entry) = app.documents.entries.iter().find(|e| e.tab_id == tab_id) else {
            continue;
        };
        let (path, buffer, cursors, history, scroll_y, dirty) = if active {
            (
                app.documents.path.clone().or_else(|| entry.path.clone()),
                &app.buffer,
                &app.cursors,
                &app.history,
                app.viewport.scroll_y,
                app.history.state_id() != app.documents.saved_version,
            )
        } else {
            (
                entry.path.clone(),
                &entry.buffer,
                &entry.cursors,
                &entry.history,
                entry.scroll_y,
                entry.is_dirty(),
            )
        };
        let empty_untitled = path.is_none() && buffer.len_chars() == 0 && !dirty;
        if empty_untitled && !only_one {
            continue;
        }
        let is_dirty = dirty || (path.is_none() && buffer.len_chars() > 0);
        let keep_history =
            (history.can_undo() || history.can_redo()) && !buffer.is_huge_file_mode();
        let shared = keep_history.then(|| {
            let shared = shared_history(&app.ui.session.histories, entry.buffer_id, history);
            seen_histories.insert(entry.buffer_id, Arc::clone(&shared));
            shared
        });
        index_of_tab.insert(tab_id, session.tabs.len());
        if active {
            session.active_tab = Some(session.tabs.len());
        }
        session.tabs.push(TabState {
            path: path.clone(),
            title,
            pinned,
            cursors: cursor_states(cursors),
            scroll_line: (scroll_y / line_height).floor() as usize,
            language: entry
                .language
                .map(|l| crate::status_bar::language_name(Some(l)).to_string()),
            draft_text: None,
            is_dirty,
            history: None,
        });
        payloads.push(TabPayload {
            buffer: buffer.clone(),
            draft: is_dirty || path.is_none(),
            history: shared,
        });
    }
    // Tabs of a restore still in flight keep their saved state, so a write
    // (or a quit) before they land does not drop them. They have no
    // payload: their draft and history name are already in the state.
    let landed = session.tabs.len();
    session
        .tabs
        .extend(super::restore_apply::pending_tabs(app).cloned());
    // Histories of closed tabs are no longer worth keeping in memory.
    app.ui.session.histories = seen_histories;
    if let Some(id) = transient {
        // Restore what the preview was opened from, or the first tab; a
        // split pane showing the preview shows that tab too.
        let origin = app
            .ui
            .goto_anything
            .as_ref()
            .and_then(|g| g.snapshot.as_ref())
            .and_then(|s| s.active_tab)
            .and_then(|t| index_of_tab.get(&t).copied());
        let fallback = origin.or((!session.tabs.is_empty()).then_some(0));
        if session.active_tab.is_none() {
            session.active_tab = fallback;
        }
        if let Some(index) = fallback {
            index_of_tab.insert(id, index);
        }
    }
    session.layout = layout_state(app, &index_of_tab, line_height);
    // Mid-restore the window shows one pane and whatever tab the restore
    // has reached; the session's own split and active tab still stand.
    if let Some((layout, active)) = super::restore_apply::saved_view(app, &index_of_tab, landed) {
        if layout.is_some() {
            session.layout = layout;
        }
        if active.is_some() {
            session.active_tab = active;
        }
    }

    Snapshot {
        file,
        global: file_for(app, None),
        session,
        payloads,
        frame: app.ui.session.frame.clone(),
        clean,
        pending_history: super::restore_apply::pending_history_dir(app).map(Path::to_path_buf),
    }
}

/// The history behind an `Arc`, cloned only when it changed since the
/// last snapshot of the same buffer. The clone shares every undo step's
/// transaction with the live history, so a large paste is not copied.
fn shared_history(
    cache: &HashMap<u64, Arc<History>>,
    buffer_id: u64,
    history: &History,
) -> Arc<History> {
    match cache.get(&buffer_id) {
        Some(cached) if cached.revision() == history.revision() => Arc::clone(cached),
        _ => Arc::new(history.clone()),
    }
}

fn cursor_states(cursors: &MultiCursor) -> Vec<CursorState> {
    cursors
        .cursors()
        .iter()
        .map(|s| CursorState {
            char_offset: s.head.char,
            anchor: (s.anchor.char != s.head.char).then_some(s.anchor.char),
        })
        .collect()
}

fn layout_state(
    app: &App,
    index_of_tab: &HashMap<lux_ui::tabs::TabId, usize>,
    line_height: f32,
) -> Option<LayoutState> {
    let split = &app.ui.split;
    if !split.is_active() || split.panes.is_empty() {
        return None;
    }
    let preset = if split.preset == LayoutPreset::Single {
        match split.direction {
            crate::split::SplitDirection::Horizontal => LayoutPreset::Columns2,
            crate::split::SplitDirection::Vertical => LayoutPreset::Rows2,
        }
    } else {
        split.preset
    };
    let mut panes = Vec::with_capacity(split.panes.len());
    for (idx, pane) in split.panes.iter().enumerate() {
        let tab = *index_of_tab.get(&pane.tab_id)?;
        let (cursors, scroll_y) = if idx == split.active_pane {
            (&app.cursors, app.viewport.scroll_y)
        } else {
            (&pane.cursors, pane.viewport.scroll_y)
        };
        panes.push(PaneState {
            tab,
            cursors: cursor_states(cursors),
            scroll_line: (scroll_y / line_height).floor() as usize,
            tabs: pane
                .tabs
                .iter()
                .filter_map(|id| index_of_tab.get(id).copied())
                .collect(),
        });
    }
    Some(LayoutState {
        preset: format!("{preset:?}"),
        ratio_millis: (split.ratio.clamp(0.0, 1.0) * 1000.0).round() as u32,
        ratio_y_millis: (split.ratio_y.clamp(0.0, 1.0) * 1000.0).round() as u32,
        active_pane: split.active_pane,
        panes,
    })
}

/// Encoded history file names by history revision and buffer hash, so an
/// unchanged history is not encoded again on every write.
static ENCODED: Mutex<Option<HashMap<(u64, u64), String>>> = Mutex::new(None);

/// Runs on the worker, or on the UI thread at quit. The result is the
/// session JSON's write; history files are best effort, since a missing
/// one only costs that tab its undo.
#[expect(
    clippy::disallowed_methods,
    reason = "runs on the session writer thread, or once on the quit path"
)]
fn write(snapshot: Snapshot) -> std::io::Result<()> {
    let Snapshot {
        file,
        global,
        mut session,
        payloads,
        frame,
        clean,
        pending_history,
    } = snapshot;
    let dir = session_store::history_dir(&file);
    let mut keep = HashSet::new();
    let mut encoded = ENCODED.lock().unwrap_or_else(|e| e.into_inner());
    let previous = encoded.take().unwrap_or_default();
    let mut current = HashMap::new();
    // Tabs past the payloads are a restore's unlanded tabs; keep the
    // history files they name, copied over when the restore read them
    // from another session's directory.
    for tab in session.tabs.iter().skip(payloads.len()) {
        let Some(name) = &tab.history else {
            continue;
        };
        if let Some(from) = pending_history.as_deref().filter(|from| *from != dir)
            && !session_store::history_exists(&dir, name)
            && let Some(bytes) = session_store::read_history(from, name)
        {
            let _ = session_store::write_history(&dir, name, &bytes);
        }
        keep.insert(name.clone());
    }
    for (tab, payload) in session.tabs.iter_mut().zip(payloads) {
        if payload.draft {
            tab.draft_text = Some(payload.buffer.text());
        }
        let Some(history) = payload.history else {
            continue;
        };
        let key = (history.revision(), codec::content_hash(&payload.buffer));
        let name = match previous.get(&key).or_else(|| current.get(&key)) {
            Some(name) if session_store::history_exists(&dir, name) => Some(String::clone(name)),
            _ => encode_history(&dir, &history, &payload.buffer),
        };
        if let Some(name) = name {
            keep.insert(name.clone());
            current.insert(key, name.clone());
            tab.history = Some(name);
        }
    }
    *encoded = Some(current);
    drop(encoded);

    if let Some(frame) = frame {
        crate::place::mirror_global(&frame, &file, &global);
        session.windows.push(frame);
    } else if let Ok(previous) = Session::load(&file) {
        session.windows = previous.windows;
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if clean {
        session.end_cleanly(&file)?;
    } else {
        session.save(&file)?;
    }
    // Prune only once the JSON that stops naming them is in place.
    let _ = session_store::prune_histories(&dir, &keep);
    Ok(())
}

/// Encodes one history and writes it under a name derived from its bytes,
/// so a name always identifies exactly one content.
fn encode_history(dir: &Path, history: &History, buffer: &Buffer) -> Option<String> {
    let bytes = codec::encode(history, buffer, codec::DEFAULT_BUDGET)?;
    let tail: [u8; 8] = bytes.get(bytes.len().checked_sub(8)?..)?.try_into().ok()?;
    let name = format!("{:016x}.luxh", u64::from_le_bytes(tail));
    session_store::write_history(dir, &name, &bytes).ok()?;
    Some(name)
}
