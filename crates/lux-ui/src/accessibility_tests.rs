use super::*;
use lux_core::position::Position;
use lux_core::selection::Selection;

const AHEM_TTF: &[u8] = include_bytes!("../tests/fixtures/ahem.ttf");
const FONT_SIZE: f32 = 16.0;

fn context_with_ahem() -> (TextLayoutContext, String) {
    let mut cx = TextLayoutContext::new();
    let family = cx.register_font(AHEM_TTF).expect("ahem.ttf must register");
    (cx, family)
}

fn node(update: &TreeUpdate, id: NodeId) -> &Node {
    &update
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id)
        .unwrap()
        .1
}

#[test]
fn builds_one_text_run_per_line_matching_the_roots_children_in_order() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"one\ntwo\nthree").unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::document_start()));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    assert_eq!(buffer.len_lines(), 3);
    assert_eq!(update.nodes.len(), 4, "3 lines + 1 root");
    let root = node(&update, ROOT_ID);
    assert_eq!(root.role(), Role::MultilineTextInput);
    assert_eq!(root.value(), Some("one\ntwo\nthree"));
    assert_eq!(
        root.children(),
        &[line_node_id(0), line_node_id(1), line_node_id(2)]
    );
    for id in [line_node_id(0), line_node_id(1), line_node_id(2)] {
        assert_eq!(node(&update, id).role(), Role::TextRun);
    }
}

#[test]
fn text_run_value_and_character_arrays_describe_the_lines_real_content() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"hello\nworld").unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::document_start()));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let line0 = node(&update, line_node_id(0));
    assert_eq!(line0.value(), Some("hello"));
    let lengths = line0.character_lengths(); // `&[u8]`, not optional
    assert_eq!(lengths.len(), 5, "one entry per character in \"hello\"");
    assert_eq!(
        lengths.iter().map(|&l| l as usize).sum::<usize>(),
        "hello".len(),
        "character_lengths must sum to the value's byte length"
    );
    assert_eq!(line0.character_positions().unwrap().len(), 5);
    assert_eq!(line0.character_widths().unwrap().len(), 5);
}

#[test]
fn empty_line_produces_an_empty_but_valid_text_run() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"a\n\nb").unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::document_start()));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let blank = node(&update, line_node_id(1));
    assert_eq!(blank.value(), Some(""));
    assert_eq!(blank.character_lengths().len(), 0);
}

#[test]
fn a_long_line_keeps_a_scalar_caret_index_and_skips_cluster_arrays() {
    let (mut cx, family) = context_with_ahem();
    let mut text = "M".repeat(420);
    text.push('\n');
    let buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
    let pos = Position::from_char(&buffer, 400);
    let cursors = MultiCursor::new(Selection::cursor(pos));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let line = node(&update, line_node_id(0));
    assert_eq!(line.value().unwrap().chars().count(), 420);
    assert!(line.character_lengths().is_empty());
    let selection = node(&update, ROOT_ID).text_selection().unwrap();
    assert_eq!(selection.focus.character_index, 400);
}

#[test]
fn a_wide_buffer_publishes_one_short_value() {
    let (mut cx, family) = context_with_ahem();
    let text = format!("{}\n", "M".repeat(420)).repeat(40);
    let buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::document_start()));
    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);
    let root = node(&update, ROOT_ID);
    assert!(root.children().is_empty() && root.character_lengths().is_empty());
    assert!(root.value().unwrap().len() <= LONG_LINE);
}

#[test]
fn a_collapsed_cursor_maps_to_the_right_line_and_character_index() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"abcde\nfg").unwrap();
    // Position the caret right before 'c' (char index 2) on line 0.
    let pos = Position::from_char(&buffer, 2);
    let cursors = MultiCursor::new(Selection::cursor(pos));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let root = node(&update, ROOT_ID);
    let selection = root.text_selection().unwrap();
    assert_eq!(
        selection.anchor, selection.focus,
        "a collapsed selection is just a caret"
    );
    assert_eq!(selection.focus.node, line_node_id(0));
    assert_eq!(selection.focus.character_index, 2);
}

#[test]
fn caret_at_end_of_line_uses_the_character_count_as_its_index() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"abc\ndef").unwrap();
    let pos = Position::from_char(&buffer, 3); // right after 'c', end of line 0
    let cursors = MultiCursor::new(Selection::cursor(pos));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let selection = node(&update, ROOT_ID).text_selection().unwrap();
    assert_eq!(selection.focus.node, line_node_id(0));
    assert_eq!(
        selection.focus.character_index, 3,
        "3 characters on line 0 (\"abc\")"
    );
}

#[test]
fn a_multi_line_selection_has_anchor_and_focus_on_different_lines() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"abc\ndef\nghi").unwrap();
    let anchor = Position::from_char(&buffer, 1); // line 0, char 1
    let head = Position::from_char(&buffer, 9); // line 2, char 1 ("ghi" starts at char 8)
    let cursors = MultiCursor::new(Selection::new(anchor, head));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let selection = node(&update, ROOT_ID).text_selection().unwrap();
    assert_eq!(selection.anchor.node, line_node_id(0));
    assert_eq!(selection.anchor.character_index, 1);
    assert_eq!(selection.focus.node, line_node_id(2));
    assert_eq!(selection.focus.character_index, 1);
}

#[test]
fn only_the_primary_selection_is_exposed_when_multiple_cursors_exist() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"abcdef\nghijkl").unwrap();
    let first = Selection::cursor(Position::from_char(&buffer, 1));
    let second = Selection::cursor(Position::from_char(&buffer, 9)); // last-added -> primary
    let cursors = MultiCursor::from_cursors(vec![first, second]);

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    let selection = node(&update, ROOT_ID).text_selection().unwrap();
    assert_eq!(
        cursors.count(),
        2,
        "both cursors still exist in the editor's own state"
    );
    assert_eq!(
        selection.focus,
        TextPosition {
            node: line_node_id(1),
            character_index: 2,
        },
        "only the primary cursor's position is exposed to accessibility"
    );
}

#[test]
fn the_root_is_always_the_focused_node_of_its_own_tree() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"x").unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::document_start()));

    let update = build_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors);

    assert_eq!(update.focus, ROOT_ID);
    assert_eq!(update.tree, Some(Tree::new(ROOT_ID)));
    assert_eq!(update.tree_id, TreeId::ROOT);
}

#[test]
fn full_window_tree_hierarchy_and_announcements() {
    let (mut cx, family) = context_with_ahem();
    let buffer = Buffer::from_bytes(b"fn main() {}\n").unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::document_start()));

    let ctx = AccessibilityContext {
        locale: crate::Locale::En,
        palette_query: None,
        problem: None,
        window_title: "main.rs — Lux",
        tabs: vec![("main.rs", true), ("lib.rs", false)],
        status_telemetry: Some("Ln 1, Col 1  Rust  UTF-8  LF  Spaces: 4".into()),
        sidebar_items: Some(vec![("src", true), ("main.rs", false)]),
        search_query: Some("main".into()),
        search_matches: Some("1 of 1 matches".into()),
        terminal_title: Some("Terminal 1".into()),
        announcement: Some("Ln 1, Col 1".into()),
        focused_target: crate::focus::FocusTarget::Editor,
    };

    let update = build_full_window_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors, &ctx);

    assert_eq!(update.tree, Some(Tree::new(WINDOW_ID)));
    assert_eq!(update.focus, ROOT_ID);

    let window = node(&update, WINDOW_ID);
    assert_eq!(window.role(), Role::Window);
    assert_eq!(window.label(), Some("main.rs — Lux"));

    // Tab list
    let tab_bar = node(&update, TAB_BAR_ID);
    assert_eq!(tab_bar.role(), Role::TabList);
    assert_eq!(tab_bar.children().len(), 2);

    // Sidebar Tree
    let tree = node(&update, FILE_TREE_ID);
    assert_eq!(tree.role(), Role::Tree);
    assert_eq!(tree.children().len(), 2);

    // Editor
    let editor = node(&update, ROOT_ID);
    assert_eq!(editor.role(), Role::MultilineTextInput);

    // Search
    let search = node(&update, SEARCH_BAR_ID);
    assert_eq!(search.role(), Role::Search);

    // Terminal
    let term = node(&update, TERMINAL_ID);
    assert_eq!(term.role(), Role::Terminal);

    // Status bar
    let status = node(&update, STATUS_BAR_ID);
    assert_eq!(status.role(), Role::Status);

    // Announcer
    let announcer = node(&update, ANNOUNCER_ID);
    assert_eq!(announcer.role(), Role::Status);
    assert_eq!(announcer.live(), Some(accesskit::Live::Polite));
    assert_eq!(announcer.label(), Some("Ln 1, Col 1"));
}

#[test]
fn localized_window_preserves_logical_text_and_overlay_focus_at_two_zoom_levels() {
    let (mut cx, family) = context_with_ahem();
    cx.set_bidirectional(true);
    let buffer = Buffer::from_bytes("שלום abc".as_bytes()).unwrap();
    let cursors = MultiCursor::new(Selection::cursor(Position::from_char(&buffer, 2)));
    let mut ctx = AccessibilityContext {
        locale: crate::Locale::Es,
        palette_query: Some("Guardar".into()),
        problem: Some("E001".into()),
        window_title: "Lux",
        tabs: vec![],
        status_telemetry: None,
        sidebar_items: None,
        search_query: None,
        search_matches: None,
        terminal_title: None,
        announcement: Some("Guardado".into()),
        focused_target: crate::focus::FocusTarget::CommandPalette,
    };
    for zoom in [1., 2.] {
        let update =
            build_full_window_tree(&mut cx, &family, FONT_SIZE * zoom, &buffer, &cursors, &ctx);
        assert_eq!(node(&update, WINDOW_ID).language(), Some("es"));
        assert_eq!(
            node(&update, line_node_id(0)).text_direction(),
            Some(TextDirection::RightToLeft)
        );
        assert_eq!(
            node(&update, ROOT_ID)
                .text_selection()
                .unwrap()
                .focus
                .character_index,
            2
        );
        assert_eq!(
            node(&update, update.focus).label(),
            Some("Paleta de comandos")
        );
        assert_eq!(node(&update, update.focus).value(), Some("Guardar"));
        assert_eq!(node(&update, ANNOUNCER_ID).label(), Some("Guardado"));
    }
    ctx.focused_target = crate::focus::FocusTarget::Problems;
    let update = build_full_window_tree(&mut cx, &family, FONT_SIZE, &buffer, &cursors, &ctx);
    assert!(
        node(&update, update.focus)
            .label()
            .unwrap()
            .ends_with("E001")
    );
}
