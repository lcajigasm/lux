//! In-process Git integration (Goal G15).
//! Powered by `lux-git` (`gix`-backed, zero shell-outs).
//! Provides gutter change indicators against HEAD, hunk staging/reverting popup,
//! Source Control sidebar panel, diff views, and inline merge conflict resolution.

use std::path::{Path, PathBuf};

use lux_core::buffer::Buffer;
use lux_git::diff_panel::ChangedFile;
use lux_git::gutter::{GutterMarker, Hunk};
use lux_git::merge_conflicts::Resolution;
use lux_platform::PlatformContext;

use crate::app::App;
use crate::document::DocumentEntry;

pub(crate) mod branch_picker;
pub(crate) mod colors;
mod job;
pub(crate) mod live;
pub(crate) mod marks;
pub(crate) mod snapshot;

pub(crate) use branch_picker::handle_branch_picker_key;
pub(crate) use job::new_gutter_context;
pub(crate) use job::{
    poll, register_waker, request_blame, request_branch_list, request_diff, request_history,
    request_stage_cursor_hunk, request_stage_file, request_status, request_unstage_cursor_hunk,
};
pub(crate) use live::{note_disk_changes, note_edit, note_folder};
pub(crate) use marks::{git_marks_label, publish_git_marks};

#[derive(Debug, Clone)]
pub(crate) struct GutterHunkPopup {
    pub(crate) hunk: Hunk,
    pub(crate) line_index: u32,
    pub(crate) rect: [f32; 4],
    pub(crate) stage_btn: [f32; 4],
    pub(crate) revert_btn: [f32; 4],
    pub(crate) close_btn: [f32; 4],
}

#[derive(Debug, Clone)]
pub(crate) struct ConflictMarkerBlock {
    pub(crate) start_line: usize,
    pub(crate) sep_line: usize,
    pub(crate) end_line: usize,
    pub(crate) ours: String,
    pub(crate) theirs: String,
    pub(crate) accept_ours_rect: [f32; 4],
    pub(crate) accept_theirs_rect: [f32; 4],
    pub(crate) accept_both_rect: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GitSettings {
    pub(crate) gutter_indicators: bool,
    pub(crate) file_tree_badges: bool,
    pub(crate) status_bar_branch: bool,
}

impl Default for GitSettings {
    fn default() -> Self {
        Self {
            gutter_indicators: true,
            file_tree_badges: true,
            status_bar_branch: true,
        }
    }
}

#[derive(Default)]
#[allow(dead_code)]
pub(crate) struct GitState {
    pub(crate) settings: GitSettings,
    pub(crate) repo_root: Option<PathBuf>,
    pub(crate) branch_name: Option<String>,
    pub(crate) hunks: Vec<Hunk>,
    pub(crate) markers: Vec<GutterMarker>,
    pub(crate) changed_files: Vec<ChangedFile>,
    /// Untracked directories reported whole, relative to `repo_root`.
    pub(crate) untracked_dirs: Vec<PathBuf>,
    /// Ignored paths relative to `repo_root`, outermost first.
    pub(crate) ignored: Vec<PathBuf>,
    /// Active tab and history state the gutter was last requested for.
    pub(crate) edit_key: Option<(Option<lux_ui::tabs::TabId>, u64)>,
    /// Folder and folder epoch the tree's status was last requested for.
    pub(crate) status_for: Option<(PathBuf, u64)>,
    pub(crate) selected_file_index: usize,
    pub(crate) active_popup: Option<GutterHunkPopup>,
    pub(crate) conflict_blocks: Vec<ConflictMarkerBlock>,
    pub(crate) branch_picker: Option<branch_picker::BranchPicker>,
    /// First gutter generation of the current document. Results from an
    /// older one belong to another tab or a discarded refresh.
    pub(crate) generation: job::GutterFloor,
    /// Newest gutter generation applied. A result older than it is stale;
    /// a newer one is applied even while newer edits are still queued.
    pub(crate) gutter_applied: u64,
    /// Ignores a status shot that started before the folder was closed.
    pub(crate) folder_epoch: u64,
}

#[allow(dead_code)]
impl GitState {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}

#[expect(clippy::disallowed_methods, reason = "runs on a worker thread")]
pub(crate) fn discover_repo(start: &Path) -> Option<lux_git::gix::Repository> {
    crate::ui_io::assert_off_ui_thread("git::discover_repo");
    let start = if start.is_file() {
        start.parent().unwrap_or(start)
    } else {
        start
    };
    lux_git::gix::discover(start).ok()
}

pub(crate) fn head_label(repo: &lux_git::gix::Repository) -> Option<String> {
    if let Some(name) = repo.head_name().ok().flatten() {
        let short = name.shorten().to_string();
        if !short.is_empty() {
            return Some(short);
        }
    }
    let hex = repo.head_id().ok()?.to_string();
    Some(hex.chars().take(7).collect())
}

pub(crate) fn open_branch_picker(app: &mut App, names: Vec<String>, creating: bool) {
    crate::modal::dismiss_all_modals(app);
    app.ui.git.branch_picker = Some(branch_picker::BranchPicker::new(names, creating));
    app.scheduler.invalidate_all();
}

/// Opens the commit-message prompt over the editor.
pub(crate) fn open_commit_prompt(app: &mut App) {
    crate::modal::dismiss_all_modals(app);
    app.ui.git.branch_picker = Some(branch_picker::BranchPicker::commit_prompt());
    app.scheduler.invalidate_all();
}

pub(crate) fn apply_switched_file(app: &mut App, bytes: &[u8]) {
    if app.document_dirty() {
        return;
    }
    let Ok(buffer) = Buffer::from_bytes(bytes) else {
        return;
    };
    app.buffer = buffer;
    app.history = lux_core::history::History::new();
    app.documents.saved_version = app.history.state_id();
    app.cursors = lux_core::multicursor::MultiCursor::new(lux_core::selection::Selection::cursor(
        lux_core::position::Position::document_start(),
    ));
    app.sync_active_document_to_entry();
    app.update_syntax_on_open();
}

pub(crate) fn refresh_git_state(app: &mut App) {
    app.ui.git.conflict_blocks = find_conflict_blocks(&app.buffer);
    job::request_refresh(app);
}

/// A save rewrote a file: the gutter and the tree's state both change.
pub(crate) fn after_save(app: &mut App) {
    refresh_git_state(app);
    live::refresh_status(app);
}

pub(crate) fn find_conflict_blocks(buffer: &Buffer) -> Vec<ConflictMarkerBlock> {
    // A 100 MB file of short lines is tens of millions of lines. Walking
    // each one allocates a string and holds the first frame. Conflict
    // markers always contain `<`, so a chunk scan is enough to skip that
    // walk. A file that does contain `<` still uses the line walk below.
    if !buffer.rope().chunks().any(|chunk| chunk.contains('<')) {
        return Vec::new();
    }
    let mut blocks = Vec::new();
    let total_lines = buffer.len_lines();

    let mut current_start = None;
    let mut current_sep = None;

    for line_idx in 0..total_lines {
        let line = buffer.line_content(line_idx).unwrap_or_default();
        let trimmed = line.trim_start();
        if trimmed.starts_with("<<<<<<<") {
            current_start = Some(line_idx);
            current_sep = None;
        } else if trimmed.starts_with("=======") && current_start.is_some() {
            current_sep = Some(line_idx);
        } else if trimmed.starts_with(">>>>>>>") && current_start.is_some() && current_sep.is_some()
        {
            let start = current_start.unwrap();
            let sep = current_sep.unwrap();
            let end = line_idx;

            let mut ours = String::new();
            for i in (start + 1)..sep {
                ours.push_str(&buffer.line_content(i).unwrap_or_default());
                ours.push('\n');
            }

            let mut theirs = String::new();
            for i in (sep + 1)..end {
                theirs.push_str(&buffer.line_content(i).unwrap_or_default());
                theirs.push('\n');
            }

            blocks.push(ConflictMarkerBlock {
                start_line: start,
                sep_line: sep,
                end_line: end,
                ours,
                theirs,
                accept_ours_rect: [0.0; 4],
                accept_theirs_rect: [0.0; 4],
                accept_both_rect: [0.0; 4],
            });

            current_start = None;
            current_sep = None;
        }
    }

    blocks
}

/// Resolves the conflict block that contains 0-based `line`.
/// Returns false when the caret is not inside a marker block.
pub(crate) fn resolve_conflict_at_line(app: &mut App, line: usize, resolution: Resolution) -> bool {
    app.ui.git.conflict_blocks = find_conflict_blocks(&app.buffer);
    let Some(index) = app
        .ui
        .git
        .conflict_blocks
        .iter()
        .position(|block| line >= block.start_line && line <= block.end_line)
    else {
        app.ui.announcement = Some("No conflict on this line".into());
        return false;
    };
    resolve_conflict(app, index, resolution);
    true
}

pub(crate) fn resolve_conflict(app: &mut App, block_index: usize, resolution: Resolution) {
    let Some(block) = app.ui.git.conflict_blocks.get(block_index).cloned() else {
        return;
    };

    let replacement = match resolution {
        Resolution::Ours => block.ours,
        Resolution::Theirs => block.theirs,
        Resolution::Both => format!("{}{}", block.ours, block.theirs),
    };

    let full_text = app.buffer.text();
    let lines: Vec<&str> = full_text.split('\n').collect();
    let mut result_lines = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i == block.start_line {
            let rep_trimmed = replacement.trim_end_matches('\n');
            if !rep_trimmed.is_empty() {
                result_lines.push(rep_trimmed);
            }
        } else if i > block.start_line && i <= block.end_line {
            continue;
        } else {
            result_lines.push(line);
        }
    }

    let new_text = result_lines.join("\n");
    if let Ok(new_buf) = Buffer::from_bytes(new_text.as_bytes()) {
        app.buffer = new_buf;
    }
    app.sync_active_document_to_entry();
    app.update_syntax_on_open();
    refresh_git_state(app);
    app.scheduler.invalidate_all();
    if let Some(gpu) = &app.gpu_window {
        gpu.window.request_redraw();
    }
}

/// Schedules a gutter hunk revert on the git worker. When the worker finishes,
/// [`apply_reverted_hunk`] applies it as a single undoable transaction.
pub(crate) fn revert_gutter_hunk(app: &mut App, hunk: &Hunk) -> bool {
    job::request_revert_hunk(app, *hunk)
}

/// Applies a worker-computed hunk revert as one undoable transaction,
/// dropping it if the user switched tabs or edited the buffer meanwhile.
pub(super) fn apply_reverted_hunk(app: &mut App, reverted: snapshot::RevertedHunk) {
    if app.documents.path.as_deref() != Some(reverted.path.as_path())
        || app.buffer.revision() != reverted.base_revision
        || app.buffer.is_huge_file_mode()
    {
        return;
    }
    if reverted.edits.is_empty() {
        return;
    }
    let before = app.cursors.cursors().to_vec();
    let end = reverted.buffer.len_chars();
    let clamp = |c: usize| lux_core::position::Position::from_char(&reverted.buffer, c.min(end));
    let after: Vec<lux_core::selection::Selection> = before
        .iter()
        .map(|s| lux_core::selection::Selection::new(clamp(s.anchor.char), clamp(s.head.char)))
        .collect();
    app.history.checkpoint();
    app.history.record(lux_core::history::Transaction::new(
        reverted.edits,
        before,
        after.clone(),
    ));
    app.buffer = reverted.buffer;
    app.cursors = lux_core::multicursor::MultiCursor::from_cursors(after);
    app.reset_goal_columns();
    app.sync_active_document_to_entry();
    app.update_syntax_on_open();
    refresh_git_state(app);
    app.scheduler.invalidate_all();
}

pub(crate) fn open_text_tab(app: &mut App, title: &str, body: &str) {
    let Ok(buffer) = Buffer::from_bytes(body.as_bytes()) else {
        return;
    };
    let tab_id = app.documents.tabs.open(title);
    app.documents
        .entries
        .push(DocumentEntry::new(tab_id, None, buffer));
    app.switch_to_tab(tab_id);
}

pub(crate) fn handle_git_click(
    app: &mut App,
    _ctx: &dyn PlatformContext,
    mouse_x: f32,
    mouse_y: f32,
) -> bool {
    // 1. Check Gutter Popup click
    if let Some(popup) = &app.ui.git.active_popup.clone() {
        let [x, y, w, h] = popup.rect;
        if mouse_x >= x && mouse_x <= x + w && mouse_y >= y && mouse_y <= y + h {
            let [sx, sy, sw, sh] = popup.stage_btn;
            if mouse_x >= sx && mouse_x <= sx + sw && mouse_y >= sy && mouse_y <= sy + sh {
                let hunk = popup.hunk;
                job::defer_stage_hunk(app, hunk);
                app.ui.git.active_popup = None;
                return true;
            }
            let [rx, ry, rw, rh] = popup.revert_btn;
            if mouse_x >= rx && mouse_x <= rx + rw && mouse_y >= ry && mouse_y <= ry + rh {
                let hunk = popup.hunk;
                revert_gutter_hunk(app, &hunk);
                return true;
            }
            let [cx, cy, cw, ch] = popup.close_btn;
            if mouse_x >= cx && mouse_x <= cx + cw && mouse_y >= cy && mouse_y <= cy + ch {
                app.ui.git.active_popup = None;
                app.scheduler.invalidate_all();
                return true;
            }
            return true;
        }
    }

    // 2. Check Merge Conflict action buttons click
    let blocks = app.ui.git.conflict_blocks.clone();
    for (idx, b) in blocks.iter().enumerate() {
        let [ax, ay, aw, ah] = b.accept_ours_rect;
        if mouse_x >= ax && mouse_x <= ax + aw && mouse_y >= ay && mouse_y <= ay + ah {
            resolve_conflict(app, idx, Resolution::Ours);
            return true;
        }
        let [tx, ty, tw, th] = b.accept_theirs_rect;
        if mouse_x >= tx && mouse_x <= tx + tw && mouse_y >= ty && mouse_y <= ty + th {
            resolve_conflict(app, idx, Resolution::Theirs);
            return true;
        }
        let [bx, by, bw, bh] = b.accept_both_rect;
        if mouse_x >= bx && mouse_x <= bx + bw && mouse_y >= by && mouse_y <= by + bh {
            resolve_conflict(app, idx, Resolution::Both);
            return true;
        }
    }

    false
}

#[cfg(test)]
mod feature_tests;
#[cfg(test)]
mod live_tests;

/// The worker mailbox is process-wide, so two tests draining it at once
/// would steal each other's results. Tests that call [`poll`] hold this.
#[cfg(test)]
pub(crate) static MAILBOX_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discover_repo_walks_up_from_a_file() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/git/mod.rs");
        let repo = discover_repo(&file).expect("repository");
        let label = head_label(&repo).expect("head");
        assert!(!label.is_empty());
    }

    #[test]
    fn parse_conflict_blocks_detects_standard_markers() {
        let content = "fn main() {\n<<<<<<<\n    ours();\n=======\n    theirs();\n>>>>>>>\n}\n";
        let buf = Buffer::from_bytes(content.as_bytes()).unwrap();
        let blocks = find_conflict_blocks(&buf);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].start_line, 1);
        assert_eq!(blocks[0].sep_line, 3);
        assert_eq!(blocks[0].end_line, 5);
        assert!(blocks[0].ours.contains("ours()"));
        assert!(blocks[0].theirs.contains("theirs()"));
    }

    #[test]
    fn a_buffer_without_a_less_than_has_no_conflict_blocks() {
        let buf = Buffer::from_bytes(b"line\nline\nline\n").unwrap();
        assert!(find_conflict_blocks(&buf).is_empty());
    }

    #[test]
    fn resolve_conflict_replaces_text() {
        let content = "fn main() {\n<<<<<<<\n    ours();\n=======\n    theirs();\n>>>>>>>\n}\n";
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.buffer = Buffer::from_bytes(content.as_bytes()).unwrap();
        app.ui.git.conflict_blocks = find_conflict_blocks(&app.buffer);

        resolve_conflict(&mut app, 0, Resolution::Ours);
        assert!(app.buffer.text().contains("ours()"));
        assert!(!app.buffer.text().contains("theirs()"));
        assert!(!app.buffer.text().contains("<<<<<<<"));
    }

    #[test]
    fn accept_incoming_uses_the_caret_line() {
        let content = "fn main() {\n<<<<<<<\n    ours();\n=======\n    theirs();\n>>>>>>>\n}\n";
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.buffer = Buffer::from_bytes(content.as_bytes()).unwrap();
        assert!(resolve_conflict_at_line(&mut app, 4, Resolution::Theirs));
        assert!(app.buffer.text().contains("theirs()"));
        assert!(!app.buffer.text().contains("ours()"));
        assert!(!app.buffer.text().contains("<<<<<<<"));
        assert!(!resolve_conflict_at_line(&mut app, 0, Resolution::Ours));
    }

    struct DummyContext;
    impl PlatformContext for DummyContext {
        fn background_waker(&self) -> std::sync::Arc<dyn Fn() + Send + Sync> {
            std::sync::Arc::new(|| {})
        }
        fn background_dialogs(&self) -> std::sync::Arc<dyn lux_platform::FileDialogs> {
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
        fn file_dialogs(&self) -> &dyn lux_platform::FileDialogs {
            unimplemented!()
        }
        fn exit(&self) {}
        fn request_wakeup(&self, _: std::time::Instant) {}
    }

    #[test]
    fn gutter_hunk_popup_hit_testing() {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        let hunk = Hunk {
            before_start: 1,
            before_len: 2,
            after_start: 1,
            after_len: 3,
        };
        app.ui.git.active_popup = Some(GutterHunkPopup {
            hunk,
            line_index: 1,
            rect: [100.0, 100.0, 200.0, 80.0],
            stage_btn: [110.0, 140.0, 60.0, 25.0],
            revert_btn: [180.0, 140.0, 60.0, 25.0],
            close_btn: [250.0, 140.0, 40.0, 25.0],
        });

        let dummy_ctx = DummyContext;
        // Click on close button
        let handled = handle_git_click(&mut app, &dummy_ctx, 260.0, 150.0);
        assert!(handled);
        assert!(app.ui.git.active_popup.is_none());
    }

    #[test]
    fn revert_gutter_hunk_runs_off_ui_thread_and_is_undoable() {
        let _mailbox = MAILBOX_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let repo = lux_git::gix::init(&root).unwrap();
        let file = root.join("sample.txt");
        std::fs::write(&file, "line1\nline2\nline3\n").unwrap();
        lux_git::staging::stage(&repo, Path::new("sample.txt")).unwrap();
        lux_git::commit::commit(&repo, "init", "Lux Test", "lux@example.com").unwrap();

        let modified = "line1\nCHANGED\nline3\n";
        let hunks =
            lux_git::gutter::hunks_against_head(&repo, Path::new("sample.txt"), modified).unwrap();
        assert_eq!(hunks.len(), 1);

        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.documents.path = Some(file);
        app.ui.git.repo_root = Some(root);
        app.buffer = Buffer::from_bytes(modified.as_bytes()).unwrap();

        // Must schedule off the UI thread without panicking under the UI-thread guard.
        {
            let _ui = crate::ui_io::enter_ui_thread();
            assert!(revert_gutter_hunk(&mut app, &hunks[0]));
        }
        assert_eq!(app.buffer.text(), modified, "revert does not block UI");

        // Wait for the worker result to land.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while app.buffer.text() == modified && std::time::Instant::now() < deadline {
            poll(&mut app);
            std::thread::yield_now();
        }
        assert_eq!(app.buffer.text(), "line1\nline2\nline3\n");

        // Undo restores the pre-revert text cleanly.
        assert!(app.history.can_undo());
        assert!(app.undo_step());
        assert_eq!(app.buffer.text(), modified);
    }
}
