//! Git reads and writes run on `lux-git`, then the UI thread applies them.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

use lux_git::gutter::Hunk;

use super::snapshot::{self, FileShot};
use crate::app::App;

pub(super) enum Event {
    File {
        generation: u64,
        /// The document the diff was for.
        path: Option<PathBuf>,
        shot: FileShot,
    },
    Status {
        epoch: u64,
        shot: snapshot::StatusShot,
    },
    Text {
        title: String,
        body: String,
    },
    Branches {
        names: Vec<String>,
        creating: bool,
    },
    OnBranch {
        name: String,
        bytes: Option<(PathBuf, u64, Vec<u8>)>,
    },
    RevertHunk(snapshot::RevertedHunk),
    SplitDiff {
        revision: u64,
        before: String,
        after: String,
    },
    BlameLine {
        revision: u64,
        line: usize,
        text: String,
    },
    Again,
    Failed(String),
}

fn mail() -> &'static (mpsc::Sender<Event>, Mutex<mpsc::Receiver<Event>>) {
    static MAIL: OnceLock<(mpsc::Sender<Event>, Mutex<mpsc::Receiver<Event>>)> = OnceLock::new();
    MAIL.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        (tx, Mutex::new(rx))
    })
}

type Wake = Arc<dyn Fn() + Send + Sync>;

fn waker_slot() -> &'static Mutex<Option<Wake>> {
    static WAKER: OnceLock<Mutex<Option<Wake>>> = OnceLock::new();
    WAKER.get_or_init(|| Mutex::new(None))
}

pub(crate) fn register_waker(waker: Wake) {
    if let Ok(mut slot) = waker_slot().lock() {
        *slot = Some(waker);
    }
}

/// Hands a finished result to the UI thread and wakes its event loop.
pub(super) fn deliver(event: Event) {
    let wake = waker_slot().lock().ok().and_then(|slot| slot.clone());
    if mail().0.send(event).is_ok()
        && let Some(wake) = wake
    {
        wake();
    }
}

fn spawn(work: impl FnOnce() -> Event + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name("lux-git".into())
        .spawn(move || {
            let event = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
                .unwrap_or_else(|_| Event::Failed("git task failed".into()));
            deliver(event);
        });
}

/// A gutter generation for one more request about the current document.
/// Generations only grow, across every document.
pub(super) fn next_generation() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// First gutter generation of the current document. A fresh state starts
/// after every request issued so far, so it never takes an older result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GutterFloor(u64);

impl Default for GutterFloor {
    fn default() -> Self {
        Self(next_generation())
    }
}

/// Starts a new gutter context (another tab, a refresh, a closed folder):
/// results for any request issued before it are dropped.
pub(crate) fn new_gutter_context(app: &mut App) -> u64 {
    let generation = next_generation();
    app.ui.git.generation = GutterFloor(generation);
    generation
}

pub(crate) fn request_refresh(app: &mut App) {
    let generation = new_gutter_context(app);
    app.ui.git.edit_key = Some((app.documents.active_tab, app.history.state_id()));
    app.ui.git.hunks.clear();
    app.ui.git.markers.clear();
    let path = gutter_path(app);
    let text = app.buffer.text();
    spawn(move || Event::File {
        generation,
        shot: snapshot::file_shot(path.as_deref(), &text),
        path,
    });
}

/// What the gutter describes: the active document, or the open folder.
fn gutter_path(app: &App) -> Option<PathBuf> {
    app.documents.path.clone().or_else(|| {
        app.ui
            .sidebar
            .as_ref()
            .and_then(|sidebar| sidebar.workspace_root.clone())
    })
}

pub(crate) fn request_status(app: &mut App) {
    let Some(start) = start_path(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    let epoch = app.ui.git.folder_epoch;
    spawn(move || match snapshot::status_of(&start) {
        Ok(shot) => Event::Status { epoch, shot },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_diff(app: &mut App) {
    let Some((root, rel)) = root_and_rel(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    let title = format!(
        "Diff: {}",
        rel.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("diff")
    );
    spawn(move || match snapshot::diff_text(&root, &rel) {
        Ok(body) => Event::Text { title, body },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_review(app: &mut App, blame: bool) {
    let Some((root, rel)) = root_and_rel(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    let buffer = app.buffer.clone();
    let revision = buffer.revision();
    let line = app.cursors.primary().head.line;
    spawn(move || {
        if blame {
            match super::review::blame_line(&root, &rel, &buffer.text(), line as u32 + 1) {
                Ok(text) => Event::BlameLine {
                    revision,
                    line,
                    text,
                },
                Err(error) => Event::Failed(error),
            }
        } else {
            match super::review::split_diff(&root, &rel, &buffer.text()) {
                Ok((before, after)) => Event::SplitDiff {
                    revision,
                    before,
                    after,
                },
                Err(error) => Event::Failed(error),
            }
        }
    });
}

pub(crate) fn request_blame(app: &mut App) {
    let Some((root, rel)) = root_and_rel(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(move || match snapshot::blame_text(&root, &rel) {
        Ok(body) => Event::Text {
            title: "Blame".into(),
            body,
        },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_history(app: &mut App) {
    let Some((root, rel)) = root_and_rel(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(move || match snapshot::history_text(&root, &rel) {
        Ok(body) => Event::Text {
            title: "History".into(),
            body,
        },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_stage_file(app: &mut App, stage: bool) {
    let Some((root, rel)) = root_and_rel(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(move || {
        let repo = match super::discover_repo(&root) {
            Some(repo) => repo,
            None => return Event::Failed("not a git repository".into()),
        };
        let result = if stage {
            lux_git::staging::stage(&repo, &rel)
        } else {
            lux_git::staging::unstage(&repo, &rel)
        };
        match result {
            Ok(()) => Event::Again,
            Err(error) => Event::Failed(error.to_string()),
        }
    });
}

pub(crate) fn request_branch_list(app: &mut App, creating: bool) {
    let Some(start) = start_path(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(move || match snapshot::branch_names(&start) {
        Ok(names) => Event::Branches { names, creating },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_switch_branch(app: &mut App, name: String) {
    let Some(root) = app.ui.git.repo_root.clone().or_else(|| start_path(app)) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    if app.document_dirty()
        || app
            .documents
            .entries
            .iter()
            .any(|e| Some(e.tab_id) != app.documents.active_tab && e.is_dirty())
    {
        app.ui.announcement = Some("Save all changes before switching branches".into());
        app.scheduler.invalidate_all();
        return;
    }
    let open = app.documents.path.clone();
    let revision = app.buffer.revision();
    spawn(move || match snapshot::switch_branch(&root, &name) {
        Ok(name) => Event::OnBranch {
            name,
            bytes: open.and_then(|path| {
                read_open(Some(path.clone())).map(|bytes| (path, revision, bytes))
            }),
        },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_create_branch(app: &mut App, name: String) {
    let Some(root) = app.ui.git.repo_root.clone().or_else(|| start_path(app)) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(move || match snapshot::create_branch(&root, &name) {
        Ok(name) => Event::OnBranch { name, bytes: None },
        Err(error) => Event::Failed(error),
    });
}

pub(crate) fn request_commit(app: &mut App, message: String, amend: bool) {
    let Some(root) = app.ui.git.repo_root.clone().or_else(|| start_path(app)) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(move || {
        match if amend {
            snapshot::commit_or_amend(&root, &message, true)
        } else {
            snapshot::commit_index(&root, &message)
        } {
            Ok(()) => Event::Again,
            Err(error) => Event::Failed(error),
        }
    });
}

pub(crate) fn defer_stage_hunk(app: &mut App, hunk: Hunk) {
    if app.document_dirty() {
        app.ui.announcement = Some("Save changes before staging a hunk from disk".into());
        app.scheduler.invalidate_all();
        return;
    }
    let Some((root, file)) = root_and_file(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    spawn(
        move || match snapshot::stage_hunk_on_disk(&root, &file, &hunk) {
            Ok(()) => Event::Again,
            Err(error) => Event::Failed(error),
        },
    );
}

pub(crate) fn request_revert_hunk(app: &mut App, hunk: Hunk) -> bool {
    let Some((root, file)) = root_and_file(app) else {
        return false;
    };
    let old = app.buffer.clone();
    app.ui.git.active_popup = None;
    app.scheduler.invalidate_all();
    spawn(
        move || match snapshot::revert_hunk(&root, &file, &old, &hunk) {
            Ok(reverted) => Event::RevertHunk(reverted),
            Err(error) => Event::Failed(error),
        },
    );
    true
}

pub(crate) fn request_unstage_cursor_hunk(app: &mut App) {
    let Some((root, file)) = root_and_file(app) else {
        app.ui.announcement = Some("Open a repository file first".into());
        return;
    };
    let line = app.cursors.primary().head.line as u32 + 1;
    spawn(
        move || match snapshot::unstage_hunk_at_line(&root, &file, line) {
            Ok(()) => Event::Again,
            Err(error) => Event::Failed(error),
        },
    );
}

pub(crate) fn request_stage_cursor_hunk(app: &mut App) {
    let line = app.cursors.primary().head.line as u32 + 1;
    let Some(hunk) = app.ui.git.hunks.iter().copied().find(|hunk| {
        let start = hunk.after_start;
        let end = start + hunk.after_len.max(1);
        line >= start && line < end
    }) else {
        app.ui.announcement = Some("No hunk on this line".into());
        return;
    };
    defer_stage_hunk(app, hunk);
}

pub(crate) fn poll(app: &mut App) {
    let Ok(rx) = mail().1.lock() else {
        return;
    };
    while let Ok(event) = rx.try_recv() {
        match event {
            // While typing outpaces the diff, every result is older than the
            // newest request. It is still the newest finished one for this
            // document, so it is shown rather than dropped.
            Event::File {
                generation,
                path,
                shot,
            } if generation >= app.ui.git.generation.0
                && generation > app.ui.git.gutter_applied
                && path == gutter_path(app) =>
            {
                app.ui.git.gutter_applied = generation;
                app.ui.git.repo_root = shot.repo_root;
                app.ui.git.branch_name = shot.branch_name;
                app.ui.git.hunks = shot.hunks;
                app.ui.git.markers = shot.markers;
                app.scheduler.invalidate_all();
            }
            Event::Status { epoch, shot }
                if epoch == app.ui.git.folder_epoch && status_root_open(app, &shot.root) =>
            {
                let count = shot.files.len();
                let branch = shot.branch.clone();
                app.ui.git.repo_root = Some(shot.root);
                app.ui.git.branch_name = shot.branch;
                app.ui.git.changed_files = shot.files;
                app.ui.git.untracked_dirs = shot.untracked_dirs;
                app.ui.git.ignored = shot.ignored;
                super::publish_git_marks(app);
                if let Some(panel) = app.ui.settings.panel.as_mut() {
                    panel.status = Some(match branch {
                        Some(name) => format!("Git status refreshed ({name}, {count} changed)"),
                        None => format!("Git status refreshed ({count} changed)"),
                    });
                }
                app.scheduler.invalidate_all();
            }
            Event::Status { .. } => {}
            Event::SplitDiff {
                revision,
                before,
                after,
            } => {
                if app.buffer.revision() == revision {
                    if app.ui.split.panes.len() < 2 {
                        app.set_layout(crate::split::LayoutPreset::Columns2);
                    }
                    if app.ui.split.panes.len() < 2 {
                        app.documents.message =
                            Some("Cannot open a split diff without an active tab".into());
                        continue;
                    }
                    let right = (app.ui.split.active_pane + 1) % app.ui.split.panes.len();
                    super::open_text_tab(app, "Diff · HEAD", &before);
                    app.focus_group(right);
                    super::open_text_tab(app, "Diff · Working copy", &after);
                    app.scheduler.invalidate_all();
                }
            }
            Event::BlameLine {
                revision,
                line,
                text,
            } => {
                if app.buffer.revision() == revision && app.cursors.primary().head.line == line {
                    app.ui.lsp.hover_popup = Some(crate::lsp::HoverPopupState {
                        text,
                        rect: [0.0; 4],
                    });
                    app.scheduler.invalidate_all();
                }
            }
            Event::Text { title, body } => {
                super::open_text_tab(app, &title, &body);
                app.scheduler.invalidate_all();
            }
            Event::Branches { names, creating } => {
                super::open_branch_picker(app, names, creating);
            }
            Event::OnBranch { name, bytes } => {
                app.ui.git.branch_name = Some(name.clone());
                app.ui.announcement = Some(format!("On branch {name}"));
                if let Some((path, revision, bytes)) = bytes
                    && app.documents.path.as_ref() == Some(&path)
                    && app.buffer.revision() == revision
                {
                    super::apply_switched_file(app, &bytes);
                }
                super::refresh_git_state(app);
                super::live::refresh_status(app);
            }
            Event::RevertHunk(reverted) => {
                super::apply_reverted_hunk(app, reverted);
            }
            Event::Again => {
                super::refresh_git_state(app);
                super::live::refresh_status(app);
            }
            Event::Failed(message) => {
                let message = super::review::safe_error(message);
                if let Some(panel) = app.ui.settings.panel.as_mut() {
                    panel.status = Some(message.clone());
                }
                app.ui.announcement = Some(message);
                app.scheduler.invalidate_all();
            }
            Event::File { .. } => {}
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "runs on a worker thread")]
fn read_open(path: Option<PathBuf>) -> Option<Vec<u8>> {
    std::fs::read(path?).ok()
}

/// A status shot for a closed project must not put the branch back.
/// A file opened on its own, with no sidebar, still accepts its repo.
fn status_root_open(app: &App, root: &Path) -> bool {
    if let Some(sidebar) = &app.ui.sidebar {
        let inside = |path: &Path| path == root || path.starts_with(root);
        if sidebar.workspace_root.as_deref().is_some_and(inside) {
            return true;
        }
        if sidebar.extra.iter().any(|folder| inside(&folder.path)) {
            return true;
        }
    }
    app.ui.sidebar.is_none()
        && app
            .documents
            .path
            .as_deref()
            .is_some_and(|path| path.starts_with(root))
}

fn start_path(app: &App) -> Option<PathBuf> {
    app.documents.path.clone().or_else(|| {
        app.ui
            .sidebar
            .as_ref()
            .and_then(|sidebar| sidebar.workspace_root.clone())
    })
}

fn root_and_file(app: &App) -> Option<(PathBuf, PathBuf)> {
    let file = app.documents.path.clone()?;
    let root = app
        .ui
        .git
        .repo_root
        .clone()
        .or_else(|| file.parent().map(Path::to_path_buf))?;
    Some((root, file))
}

fn root_and_rel(app: &App) -> Option<(PathBuf, PathBuf)> {
    let (root, file) = root_and_file(app)?;
    let rel = file.strip_prefix(&root).ok()?.to_path_buf();
    Some((root, rel))
}
