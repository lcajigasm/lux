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

    let count = state.preview.take().unwrap().apply_checked(&[]).unwrap();
    assert_eq!(count, 1);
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

#[test]
fn edit_excerpts_by_keyboard_and_cancel_without_writing() {
    use crate::document::tests::{Context, app};
    use lux_platform::{ElementState, dialog::SaveDecision};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("hits.txt");
    std::fs::write(&path, "hit 1\nhit 2").unwrap();
    let mut state = ProjectSearchState::new(false);
    state.excerpts_enabled = true;
    state.find_query.push_str("hit");
    state.start_search(root.path());
    state.wait_until_done();
    let mut app = app();
    app.ui.project_search = Some(state);
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let press = |app: &mut crate::app::App, key: Key| {
        let text = if let Key::Character(s) = &key {
            Some(s.clone())
        } else {
            None
        };
        app.handle_keyboard_event(
            &ctx,
            &KeyEvent {
                key,
                text,
                state: ElementState::Pressed,
                repeat: false,
                physical: None,
            },
        );
    };
    press(&mut app, Key::Named(NamedKey::F(2)));
    press(&mut app, Key::Character("x".into()));
    press(&mut app, Key::Named(NamedKey::ArrowDown));
    press(&mut app, Key::Character("y".into()));
    press(&mut app, Key::Named(NamedKey::ArrowUp));
    let state = app.ui.project_search.as_ref().unwrap();
    assert_eq!(state.replace_query.as_str(), "x");
    assert_eq!(state.changes().len(), 2);
    press(&mut app, Key::Named(NamedKey::Escape));
    assert!(app.ui.project_search.is_none());
    assert_eq!(std::fs::read_to_string(path).unwrap(), "hit 1\nhit 2");
}
