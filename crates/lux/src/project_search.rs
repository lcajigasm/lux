//! Project-wide search and replace in files (embedded ripgrep engine & diff preview).

use lux_platform::event::KeyEvent;
use lux_platform::{Key, NamedKey, PlatformContext};
use lux_search::find_in_files::{
    Notify, SearchMatch, SearchOptions, SearchStream, UnsavedBuffer, find_in_files_notify,
};

/// Default upper bound on results for project-wide searches so runaway
/// queries (e.g. matching a single letter across 50k files) stay responsive.
pub(crate) const DEFAULT_MAX_RESULTS: usize = 10_000;
use lux_search::replace_preview::{FileApplyResult, ReplacementPreview, build_preview};
use std::path::{Path, PathBuf};

#[allow(unused_imports)]
pub(crate) use crate::find_results::{
    FindResultsNav, next_result, open_find_result_at_line, open_find_results_tab,
    open_match_in_editor, parse_matches_from_buffer, prev_result,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SearchField {
    #[default]
    Find,
    Where,
    Replace,
}

pub(crate) struct ProjectSearchState {
    pub(crate) find_query: crate::field::QueryField,
    pub(crate) where_query: crate::field::QueryField,
    pub(crate) replace_query: crate::field::QueryField,
    pub(crate) files_to_include: String,
    pub(crate) files_to_exclude: String,
    pub(crate) is_replace: bool,
    pub(crate) stream: Option<SearchStream>,
    pub(crate) matches: Vec<SearchMatch>,
    pub(crate) selected_index: usize,
    pub(crate) preview: Option<ReplacementPreview>,
    pub(crate) focused_field: SearchField,
    pub(crate) case_insensitive: bool,
    pub(crate) whole_word: bool,
    pub(crate) context_lines: usize,
    pub(crate) max_results: Option<usize>,
    pub(crate) status_message: Option<String>,
    /// Platform loop waker: the live result list drains on a wake, not a key.
    pub(crate) waker: Option<Notify>,
}

pub(crate) fn parse_where_query(where_str: &str) -> (Vec<String>, Vec<String>) {
    let mut includes = Vec::new();
    let mut excludes = Vec::new();
    for part in where_str.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(stripped) = trimmed
            .strip_prefix('-')
            .or_else(|| trimmed.strip_prefix('!'))
        {
            let s = stripped.trim();
            if !s.is_empty() {
                excludes.push(s.to_string());
            }
        } else {
            includes.push(trimmed.to_string());
        }
    }
    (includes, excludes)
}

impl ProjectSearchState {
    pub(crate) fn new(is_replace: bool) -> Self {
        Self {
            find_query: crate::field::QueryField::new(),
            where_query: crate::field::QueryField::new(),
            replace_query: crate::field::QueryField::new(),
            files_to_include: String::new(),
            files_to_exclude: String::new(),
            is_replace,
            stream: None,
            matches: Vec::new(),
            selected_index: 0,
            preview: None,
            focused_field: SearchField::Find,
            case_insensitive: true,
            whole_word: false,
            context_lines: 0,
            max_results: Some(DEFAULT_MAX_RESULTS),
            status_message: None,
            waker: None,
        }
    }

    /// The trimmed query and options the `Find:`/`Where:` fields describe,
    /// or `None` when there is nothing to search for.
    pub(crate) fn search_request(&self) -> Option<(String, SearchOptions)> {
        let trimmed = self.find_query.trim();
        if trimmed.is_empty() {
            return None;
        }
        let (mut includes, mut excludes) = parse_where_query(&self.where_query);
        let split = |list: &str| -> Vec<String> {
            list.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        };
        includes.extend(split(&self.files_to_include));
        excludes.extend(split(&self.files_to_exclude));
        let options = SearchOptions {
            case_insensitive: self.case_insensitive,
            whole_word: self.whole_word,
            context_lines: self.context_lines,
            max_results: self.max_results,
            includes,
            excludes,
            unsaved_buffers: Vec::new(),
        };
        Some((trimmed.to_string(), options))
    }

    pub(crate) fn start_search(&mut self, root: &Path) {
        self.start_search_with_buffers(root, Vec::new());
    }

    pub(crate) fn start_search_with_buffers(
        &mut self,
        root: &Path,
        unsaved_buffers: Vec<UnsavedBuffer>,
    ) {
        let Some((query, mut options)) = self.search_request() else {
            self.stream = None;
            self.matches.clear();
            self.preview = None;
            self.status_message = None;
            return;
        };
        options.unsaved_buffers = unsaved_buffers;
        match find_in_files_notify(root, &query, &options, self.waker.clone()) {
            Ok(stream) => {
                self.stream = Some(stream);
                self.matches.clear();
                self.selected_index = 0;
                self.preview = None;
                self.status_message = None;
                self.poll_stream();
            }
            Err(e) => {
                self.stream = None;
                self.status_message = Some(e.to_string());
            }
        }
    }

    pub(crate) fn poll_stream(&mut self) {
        if let Some(stream) = &mut self.stream {
            let new_matches = stream.poll().to_vec();
            self.matches.extend(new_matches);
            if stream.is_finished() {
                self.stream = None;
            }
        }
    }

    pub(crate) fn build_replace_preview(&mut self) {
        if !self.is_replace || self.find_query.is_empty() {
            return;
        }
        match build_preview(
            &self.matches,
            &self.find_query,
            &self.replace_query,
            self.case_insensitive,
        ) {
            Ok(mut p) => {
                let ids: Vec<_> = p.hunks().iter().map(|h| h.id).collect();
                for id in ids {
                    p.accept(id);
                }
                self.preview = Some(p);
            }
            Err(e) => {
                self.status_message = Some(e.to_string());
            }
        }
    }

    pub(crate) fn apply_replace(&mut self) -> Option<Vec<FileApplyResult>> {
        let preview = self.preview.take()?;
        let results = preview.apply();
        self.status_message = Some(format!("Applied changes to {} files", results.len()));
        Some(results)
    }

    pub(crate) fn select_next(&mut self) {
        if !self.matches.is_empty() && self.selected_index + 1 < self.matches.len() {
            self.selected_index += 1;
        }
    }

    pub(crate) fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }
}

pub(crate) fn workspace_root(app: &crate::app::App) -> PathBuf {
    app.ui
        .sidebar
        .as_ref()
        .and_then(|s| s.workspace_root.clone())
        // With no folder open, search the process's working directory,
        // made absolute so the Find Results tab records a root that still
        // means the same folder after a project opens or a restart.
        .unwrap_or_else(|| std::path::absolute(".").unwrap_or_else(|_| PathBuf::from(".")))
}

/// Snapshots open dirty or untitled buffers so Find in Files searches live
/// unsaved edits on the worker thread instead of stale disk contents.
pub(crate) fn collect_unsaved_buffers(app: &crate::app::App) -> Vec<UnsavedBuffer> {
    let mut out = Vec::new();
    for entry in &app.documents.entries {
        let title = app
            .documents
            .tabs
            .tabs()
            .iter()
            .find(|t| t.id == entry.tab_id)
            .map(|t| t.title.as_str())
            .unwrap_or("Untitled");
        if title == crate::find_results::TAB_TITLE {
            continue;
        }
        let is_active = app.documents.active_tab == Some(entry.tab_id);
        let (path, is_dirty) = if is_active {
            (
                app.documents.path.as_ref(),
                app.history.state_id() != app.documents.saved_version,
            )
        } else {
            (
                entry.path.as_ref(),
                entry.history.state_id() != entry.saved_version,
            )
        };
        if is_dirty || path.is_none() {
            let text = if is_active {
                app.buffer.text()
            } else {
                entry.buffer.text()
            };
            if text.is_empty() && path.is_none() {
                continue;
            }
            out.push(UnsavedBuffer {
                path: path.cloned().unwrap_or_else(|| PathBuf::from(title)),
                text,
            });
        }
    }
    out
}

/// Closes the panel and streams a fresh search into the `Find Results` tab.
/// The panel's own preview stream is dropped (and so cancelled); a run
/// already filling the tab is replaced.
pub(crate) fn execute_find_in_files(app: &mut crate::app::App, _ctx: Option<&dyn PlatformContext>) {
    let Some(state) = app.ui.project_search.take() else {
        return;
    };
    let Some((query, mut options)) = state.search_request() else {
        app.ui.project_search = Some(state);
        return;
    };
    drop(state);
    options.unsaved_buffers = collect_unsaved_buffers(app);
    let root = workspace_root(app);
    crate::find_stream::start(app, &root, &query, &options);
    crate::focus::focus_editor(app);
    app.scheduler.invalidate_all();
}

pub(crate) fn handle_project_search_key(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    event: &KeyEvent,
) -> bool {
    if let Some(state) = app.ui.project_search.as_mut() {
        state.poll_stream();
    }

    if app.ui.project_search.is_none() {
        return false;
    }

    let root = workspace_root(app);

    let state = app.ui.project_search.as_mut().unwrap();

    match &event.key {
        Key::Named(NamedKey::Escape) => {
            app.ui.project_search = None;
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Tab) => {
            state.focused_field = match state.focused_field {
                SearchField::Find => SearchField::Where,
                SearchField::Where => {
                    if state.is_replace {
                        SearchField::Replace
                    } else {
                        SearchField::Find
                    }
                }
                SearchField::Replace => SearchField::Find,
            };
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::ArrowDown) => {
            state.select_next();
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::ArrowUp) => {
            state.select_prev();
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Backspace) => {
            match state.focused_field {
                SearchField::Find => {
                    state.find_query.pop();
                    state.start_search(&root);
                }
                SearchField::Where => {
                    state.where_query.pop();
                    state.start_search(&root);
                }
                SearchField::Replace => {
                    state.replace_query.pop();
                    state.build_replace_preview();
                }
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) => {
            if state.is_replace && state.focused_field == SearchField::Replace {
                state.build_replace_preview();
                let _ = state.apply_replace();
                app.ui.project_search = None;
                app.scheduler.invalidate_all();
                true
            } else {
                execute_find_in_files(app, Some(ctx));
                true
            }
        }
        Key::Character(s) if app.modifiers.alt && !app.modifiers.control && !app.modifiers.meta => {
            match s.to_ascii_lowercase().as_str() {
                "c" => {
                    state.case_insensitive = !state.case_insensitive;
                    state.start_search(&root);
                    app.scheduler.invalidate_all();
                    true
                }
                "w" => {
                    state.whole_word = !state.whole_word;
                    state.start_search(&root);
                    app.scheduler.invalidate_all();
                    true
                }
                "k" => {
                    state.context_lines = if state.context_lines == 0 { 2 } else { 0 };
                    state.start_search(&root);
                    app.scheduler.invalidate_all();
                    true
                }
                _ => false,
            }
        }
        Key::Character(s) => {
            if !app.modifiers.meta && !app.modifiers.control {
                match state.focused_field {
                    SearchField::Find => {
                        state.find_query.push_str(s.as_str());
                        state.start_search(&root);
                    }
                    SearchField::Where => {
                        state.where_query.push_str(s.as_str());
                        state.start_search(&root);
                    }
                    SearchField::Replace => {
                        state.replace_query.push_str(s.as_str());
                        state.build_replace_preview();
                    }
                }
                app.scheduler.invalidate_all();
                return true;
            }
            false
        }
        _ => false,
    }
}

pub(crate) fn sync_after_field_edit(app: &mut crate::app::App) {
    let root = workspace_root(app);
    let unsaved = collect_unsaved_buffers(app);
    if let Some(state) = app.ui.project_search.as_mut() {
        match state.focused_field {
            SearchField::Find | SearchField::Where => {
                state.start_search_with_buffers(&root, unsaved)
            }
            SearchField::Replace => state.build_replace_preview(),
        }
    }
}

pub(crate) fn open_project_find(app: &mut crate::app::App) {
    crate::modal::dismiss_all_modals(app);
    let initial_query = if !app.cursors.primary().is_empty() {
        app.buffer.text_range(app.cursors.primary().char_range())
    } else {
        String::new()
    };
    let mut state = ProjectSearchState::new(false);
    state.find_query = crate::field::QueryField::from_text(initial_query);
    state.waker = app.ui.session.waker();
    let root = workspace_root(app);
    state.start_search_with_buffers(&root, collect_unsaved_buffers(app));
    app.ui.project_search = Some(state);
    app.scheduler.invalidate_all();
}

pub(crate) fn open_project_replace(app: &mut crate::app::App) {
    crate::modal::dismiss_all_modals(app);
    let initial_query = if !app.cursors.primary().is_empty() {
        app.buffer.text_range(app.cursors.primary().char_range())
    } else {
        String::new()
    };
    let mut state = ProjectSearchState::new(true);
    state.find_query = crate::field::QueryField::from_text(initial_query);
    state.waker = app.ui.session.waker();
    let root = workspace_root(app);
    state.start_search_with_buffers(&root, collect_unsaved_buffers(app));
    app.ui.project_search = Some(state);
    app.scheduler.invalidate_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find_results::format_find_results;

    impl ProjectSearchState {
        /// Blocks on the panel stream; domain tests only. The app-level
        /// tests drive the real wake path instead.
        fn wait_until_done(&mut self) {
            if let Some(stream) = &mut self.stream {
                stream.wait_until_done();
                self.matches = stream.matches().to_vec();
                self.stream = None;
            }
        }
    }

    #[test]
    fn project_search_state_lifecycle() {
        let mut state = ProjectSearchState::new(false);
        assert_eq!(state.focused_field, SearchField::Find);
        assert!(state.matches.is_empty());

        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        std::fs::write(&file_path, "apple\nbanana\napricot\n").unwrap();

        state.find_query = crate::field::QueryField::from_text("ap");
        state.start_search(temp_dir.path());
        state.wait_until_done();
        assert!(!state.matches.is_empty());

        state.select_next();
        assert_eq!(state.selected_index, 1);
        state.select_prev();
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn project_replace_preview_and_apply() {
        let mut state = ProjectSearchState::new(true);
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("replace_me.txt");
        std::fs::write(&file_path, "hello world\n").unwrap();

        state.find_query = crate::field::QueryField::from_text("hello");
        state.replace_query = crate::field::QueryField::from_text("hi");
        state.start_search(temp_dir.path());
        state.wait_until_done();
        assert_eq!(state.matches.len(), 1);

        state.build_replace_preview();
        assert!(state.preview.is_some());

        let results = state.apply_replace().unwrap();
        assert_eq!(results.len(), 1);
        let content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "hi world\n");
    }

    #[test]
    fn project_search_with_file_filters() {
        let temp_dir = tempfile::tempdir().unwrap();
        let rs_file = temp_dir.path().join("main.rs");
        let toml_file = temp_dir.path().join("Cargo.toml");
        std::fs::write(&rs_file, "find_target in rust").unwrap();
        std::fs::write(&toml_file, "find_target in toml").unwrap();

        let mut state = ProjectSearchState::new(false);
        state.find_query = crate::field::QueryField::from_text("find_target");
        state.where_query = crate::field::QueryField::from_text("*.toml, -*.rs");
        state.start_search(temp_dir.path());
        state.wait_until_done();

        assert_eq!(state.matches.len(), 1);
        assert!(state.matches[0].path.ends_with("Cargo.toml"));
    }

    #[test]
    fn format_and_parse_find_results() {
        let matches = vec![
            SearchMatch {
                path: PathBuf::from("/path/to/file1.rs"),
                line_number: 10,
                column: 8,
                line: "pub fn test1() {}".to_string(),
                before_context: Vec::new(),
                after_context: Vec::new(),
            },
            SearchMatch {
                path: PathBuf::from("/path/to/file1.rs"),
                line_number: 25,
                column: 1,
                line: "test1();".to_string(),
                before_context: Vec::new(),
                after_context: Vec::new(),
            },
            SearchMatch {
                path: PathBuf::from("/path/to/file2.rs"),
                line_number: 5,
                column: 5,
                line: "use test1;".to_string(),
                before_context: Vec::new(),
                after_context: Vec::new(),
            },
        ];

        let formatted = format_find_results("test1", None, &matches, 7);
        assert!(formatted.starts_with("Searching files for \"test1\"\n\n"));
        assert!(formatted.contains("/path/to/file1.rs:"));
        assert!(formatted.contains("    10: pub fn test1() {}"));
        assert!(formatted.contains("\n3 matches across 2 files (7 files searched)\n"));

        let buffer = lux_core::buffer::Buffer::from_bytes(formatted.as_bytes()).unwrap();
        let parsed = parse_matches_from_buffer(&buffer, std::path::Path::new("/"));
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].line_number, 10);
        assert_eq!(parsed[1].line_number, 25);
        assert_eq!(parsed[2].line_number, 5);
    }
}
