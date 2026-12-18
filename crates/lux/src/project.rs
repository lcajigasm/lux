//! Project management: `.sublime-project` and `.lux-project` integration,
//! recent project tracking, and Quick Switch Project modal (ST14).

use std::fs;
use std::path::{Path, PathBuf};

use lux_platform::event::KeyEvent;
use lux_platform::{FileDialogOptions, Key, NamedKey, PlatformContext};
use lux_workspace::project::{ProjectBuildSystem, ProjectFile, Workspace, find_sublime_project};

use crate::ui_io::Done;

use crate::app::App;

const MAX_RECENT_PROJECTS: usize = 20;

/// Persisted list of recently opened project files.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct RecentProjects {
    pub(crate) paths: Vec<PathBuf>,
}

impl RecentProjects {
    pub(crate) fn file_path() -> PathBuf {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(std::env::temp_dir)
            .join("lux")
            .join("recent_projects.json")
    }

    /// Reads from the recent-projects file. All callers run on a worker.
    #[expect(
        clippy::disallowed_methods,
        reason = "all callers run on a ui_io worker (TODO.md Q-02)"
    )]
    pub(crate) fn load() -> Self {
        let path = Self::file_path();
        if path.exists()
            && let Ok(text) = fs::read_to_string(&path)
            && let Ok(recents) = serde_json::from_str::<Self>(&text)
        {
            return recents;
        }
        Self::default()
    }

    /// Writes the recent-projects file. All callers run on a worker.
    #[expect(
        clippy::disallowed_methods,
        reason = "all callers run on a ui_io worker (TODO.md Q-02)"
    )]
    pub(crate) fn save(&self) {
        let path = Self::file_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, text);
        }
    }

    pub(crate) fn record(&mut self, path: PathBuf) {
        self.paths.retain(|p| p != &path);
        self.paths.insert(0, path);
        if self.paths.len() > MAX_RECENT_PROJECTS {
            self.paths.truncate(MAX_RECENT_PROJECTS);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn remove(&mut self, path: &Path) {
        self.paths.retain(|p| p != path);
    }
}

/// Interactive state for the floating Quick Switch Project modal picker (`Cmd+Ctrl+P`).
#[derive(Debug, Clone)]
pub(crate) struct ProjectSwitchState {
    pub(crate) projects: Vec<PathBuf>,
    pub(crate) query: crate::field::QueryField,
    pub(crate) selected: usize,
}

impl ProjectSwitchState {
    pub(crate) fn filtered(&self) -> Vec<&PathBuf> {
        self.ranked().into_iter().map(|(path, _)| path).collect()
    }

    /// Matching projects, best first. The query ranks against the whole
    /// path; the hits are the part of that match inside the folder name,
    /// the title the list shows.
    pub(crate) fn ranked(&self) -> Vec<(&PathBuf, crate::overlay_list::Hits)> {
        let q = self.query.trim();
        if q.is_empty() {
            return self.projects.iter().map(|p| (p, Vec::new())).collect();
        }
        let labels: Vec<(usize, String)> = self
            .projects
            .iter()
            .enumerate()
            .map(|(index, path)| (index, path.display().to_string()))
            .collect();
        lux_search::fuzzy::rank_by(q, &labels, |(_, label)| label.as_str())
            .into_iter()
            .map(|ranked| {
                let (index, label) = ranked.item;
                let path = &self.projects[*index];
                let hits = folder_name_range(label, path)
                    .map(|name| lux_search::fuzzy::char_spans_in(label, &ranked.indices, name))
                    .unwrap_or_default();
                (path, hits)
            })
            .collect()
    }

    #[cfg(test)]
    pub(crate) fn select_next(&mut self, total: usize) {
        if total > 0 && self.selected + 1 < total {
            self.selected += 1;
        }
    }

    #[cfg(test)]
    pub(crate) fn select_prev(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }
}

/// The byte range of `path`'s last component inside `label`, its display
/// string. The list title is that folder name.
fn folder_name_range(label: &str, path: &std::path::Path) -> Option<std::ops::Range<usize>> {
    let name = path.file_name()?.to_str()?;
    label
        .ends_with(name)
        .then(|| label.len() - name.len()..label.len())
}

/// State of current project workspace and modal switch overlay.
#[derive(Debug, Default)]
pub(crate) struct ProjectState {
    pub(crate) workspace: Option<Workspace>,
    pub(crate) active_project_path: Option<PathBuf>,
    pub(crate) picker: Option<ProjectSwitchState>,
    /// Bumped whenever the user asks for another project or folder. A
    /// project job that finishes under an older value is dropped.
    pub(crate) generation: u64,
    /// A project file is being read for the current generation.
    pub(crate) opening: bool,
}

impl ProjectState {
    /// Makes every project job in flight stale and returns the new
    /// generation. Called when the user opens or closes a project or
    /// folder.
    pub(crate) fn supersede(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.opening = false;
        self.generation
    }

    pub(crate) fn custom_build_systems(&self) -> &[ProjectBuildSystem] {
        self.workspace
            .as_ref()
            .map(|ws| ws.build_systems())
            .unwrap_or(&[])
    }
}

pub(crate) fn handle_project_switch_key(
    app: &mut App,
    ctx: &dyn PlatformContext,
    event: &KeyEvent,
) -> bool {
    let total = {
        let Some(picker) = app.ui.project.picker.as_ref() else {
            return false;
        };
        picker.filtered().len()
    };
    let metrics = crate::modal::ModalMetrics::from_app(app);
    let visible = crate::overlay_list::visible_rows(
        metrics.vp_height,
        metrics.tab_bar_height,
        metrics.status_bar,
        metrics.scale,
        total,
    );

    match &event.key {
        key if {
            let Some(picker) = app.ui.project.picker.as_mut() else {
                return false;
            };
            crate::overlay_list::nudge(&mut picker.selected, total, visible, key)
        } =>
        {
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Escape) => {
            app.ui.project.picker = None;
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) => {
            let selected_path = {
                let Some(picker) = app.ui.project.picker.as_ref() else {
                    return false;
                };
                picker.filtered().get(picker.selected).copied().cloned()
            };
            app.ui.project.picker = None;
            if let Some(path) = selected_path {
                app.open_project_file(&path, Some(ctx));
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Backspace) => {
            if let Some(picker) = app.ui.project.picker.as_mut() {
                picker.query.pop();
                picker.selected = 0;
                app.scheduler.invalidate_all();
            }
            true
        }
        Key::Character(s) if !crate::field::is_shortcut_chord(app) => {
            let text = event.text.as_deref().unwrap_or(s.as_str());
            if !text.is_empty() && !text.chars().any(char::is_control) {
                if let Some(picker) = app.ui.project.picker.as_mut() {
                    picker.query.push_str(text);
                    picker.selected = 0;
                    app.scheduler.invalidate_all();
                }
                return true;
            }
            false
        }
        _ => false,
    }
}

impl App {
    /// Loads a `.sublime-project` or `.lux-project` file into the editor.
    /// The file is read, parsed and recorded as recent on a worker;
    /// `apply_project` shows it when the worker reports back.
    pub(crate) fn open_project_file(&mut self, path: &Path, ctx: Option<&dyn PlatformContext>) {
        let path = path.to_path_buf();
        let generation = self.ui.project.supersede();
        self.ui.project.opening = true;
        crate::ui_io::spawn(self, ctx, move || {
            Some(match load_project(&path) {
                Ok(workspace) => Done::ProjectOpened {
                    path,
                    workspace,
                    generation,
                },
                Err(_) => Done::ProjectFailed { path, generation },
            })
        });
    }

    /// Applies a finished project read unless the user has opened or
    /// closed another project or folder since it started.
    pub(crate) fn project_landed(
        &mut self,
        path: &Path,
        generation: u64,
        workspace: Option<Workspace>,
    ) {
        if generation != self.ui.project.generation {
            return;
        }
        self.ui.project.opening = false;
        match workspace {
            Some(workspace) => self.apply_project(path, workspace),
            None => {
                self.ui.announcement = Some(format!("Failed to open project: {}", path.display()));
            }
        }
    }

    /// Shows a project that `load_project` already read and parsed.
    pub(crate) fn apply_project(&mut self, path: &Path, workspace: Workspace) {
        crate::session::root_changing(self);
        let base_dir = path.parent().unwrap_or_else(|| Path::new("."));

        let root = workspace
            .roots()
            .first()
            .map_or_else(|| base_dir.to_path_buf(), |root| root.path.clone());
        crate::sidebar::reads::open_root(self, root.clone());
        self.ui.session.init_watcher(&root);

        // Apply settings overrides
        for (k, v) in workspace.settings() {
            if k == "tab_size"
                && let Some(n) = v.as_u64()
            {
                // `tab_size` is the space width. It does not convert a
                // tab-indented file into spaces.
                let width = n.clamp(1, 16) as u8;
                if self.buffer.indent_from_content() {
                    if self.buffer.indent().style == lux_core::buffer::IndentStyle::Spaces {
                        self.buffer.set_indent_width(width);
                    }
                } else if !self.buffer.indent_is_explicit() {
                    self.buffer.set_indent(lux_core::buffer::Indent {
                        style: lux_core::buffer::IndentStyle::Spaces,
                        width,
                    });
                }
            }
        }

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Project");
        self.ui.announcement = Some(format!("Opened project: {}", name));
        self.ui.project.active_project_path = Some(path.to_path_buf());
        self.ui.project.workspace = Some(workspace);
        crate::settings::scope::start(self);
        self.update_viewport_dimensions();
        self.scheduler.invalidate_all();
    }

    /// Invokes native file dialog to choose a project file to open.
    pub(crate) fn open_project_dialog(&mut self, ctx: &dyn PlatformContext) {
        let opts = FileDialogOptions {
            title: Some("Open Project".into()),
            starting_directory: self.workspace_root(),
            filters: vec![(
                "Project Files".to_string(),
                vec!["sublime-project".into(), "lux-project".into()],
            )],
        };
        let dialogs = ctx.background_dialogs();
        let generation = self.ui.project.supersede();
        crate::ui_io::spawn(self, Some(ctx), move || {
            let path = dialogs.pick_file(&opts)?;
            Some(match load_project(&path) {
                Ok(workspace) => Done::ProjectOpened {
                    path,
                    workspace,
                    generation,
                },
                Err(_) => Done::ProjectFailed { path, generation },
            })
        });
    }

    /// Invokes native file dialog to save current workspace as a `.sublime-project`.
    pub(crate) fn save_project_as_dialog(&mut self, ctx: &dyn PlatformContext) {
        let opts = FileDialogOptions {
            title: Some("Save Project As".into()),
            starting_directory: self.workspace_root(),
            filters: vec![(
                "Sublime Project".to_string(),
                vec!["sublime-project".into()],
            )],
        };
        let project_file = self.current_project_file();
        let dialogs = ctx.background_dialogs();
        crate::ui_io::spawn(self, Some(ctx), move || {
            let path = dialogs.save_file(&opts)?;
            Some(if write_project(&project_file, &path) {
                Done::ProjectSaved(path)
            } else {
                Done::ProjectSaveFailed(path)
            })
        });
    }

    fn current_project_file(&self) -> ProjectFile {
        if let Some(ws) = &self.ui.project.workspace {
            return ws.to_project_file();
        }
        let root = self.workspace_root().unwrap_or_else(|| PathBuf::from("."));
        let mut ws = Workspace::new();
        ws.add_root(root, None);
        ws.to_project_file()
    }

    /// Saves the current workspace configuration to the given path.
    #[cfg(test)]
    pub(crate) fn save_project_as(&mut self, path: &Path) -> bool {
        let saved = write_project(&self.current_project_file(), path);
        if saved {
            self.note_project_saved(path);
        } else {
            self.ui.announcement = Some(format!("Failed to save project to {}", path.display()));
            self.scheduler.invalidate_all();
        }
        saved
    }

    /// Records a project file that `write_project` wrote. No disk access.
    pub(crate) fn note_project_saved(&mut self, path: &Path) {
        self.ui.project.active_project_path = Some(path.to_path_buf());
        self.ui.announcement = Some(format!("Project saved to {}", path.display()));
        self.scheduler.invalidate_all();
    }

    /// Opens the Quick Switch Project modal picker (`Cmd+Ctrl+P`). The
    /// recent-projects file (and, with none, the open folder's
    /// `.sublime-project`) is read on a worker; the picker opens when the
    /// list lands.
    pub(crate) fn quick_switch_project(&mut self) {
        let active = self.ui.project.active_project_path.clone();
        let root = self.workspace_root();
        let generation = self.ui.project.generation;
        crate::ui_io::spawn(self, None, move || {
            let mut projects = RecentProjects::load().paths;
            if projects.is_empty() {
                if let Some(active) = active {
                    projects.push(active);
                } else if let Some(root) = root
                    && let Some(sub) = find_sublime_project(&root)
                {
                    projects.push(sub);
                }
            }
            Some(Done::ProjectList {
                projects,
                generation,
            })
        });
    }

    /// Shows the project list a worker read, unless the user opened or
    /// closed a project or folder since asking. No disk access.
    pub(crate) fn show_project_list(&mut self, projects: Vec<PathBuf>, generation: u64) {
        if generation != self.ui.project.generation {
            return;
        }
        if projects.is_empty() {
            self.ui.announcement = Some("No recent projects found".into());
            self.scheduler.invalidate_all();
            return;
        }
        crate::modal::dismiss_all_modals(self);
        self.ui.project.picker = Some(ProjectSwitchState {
            projects,
            query: crate::field::QueryField::new(),
            selected: 0,
        });
        self.scheduler.invalidate_all();
    }

    /// Closes the current project workspace.
    pub(crate) fn close_project(&mut self) {
        crate::session::root_changing(self);
        self.ui.project.supersede();
        self.ui.project.active_project_path = None;
        self.ui.project.workspace = None;
        self.ui.sidebar = None;
        crate::settings::scope::start(self);
        self.ui.announcement = Some("Project closed".into());
        self.update_viewport_dimensions();
        self.scheduler.invalidate_all();
    }
}

/// Reads and parses a project file and records it as recent. Disk I/O.
fn load_project(path: &Path) -> std::io::Result<Workspace> {
    let workspace = Workspace::open_project_file(path)?;
    let mut recents = RecentProjects::load();
    recents.record(path.to_path_buf());
    recents.save();
    Ok(workspace)
}

/// Writes a project file and records it as recent. Disk I/O.
fn write_project(project_file: &ProjectFile, path: &Path) -> bool {
    if project_file.save(path).is_err() {
        return false;
    }
    let mut recents = RecentProjects::load();
    recents.record(path.to_path_buf());
    recents.save();
    true
}
