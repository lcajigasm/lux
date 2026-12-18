use super::*;
use lux_core::position::Position;

#[test]
fn cancel_restores_reversed_selections_and_scroll_after_incremental_preview() {
    let mut app = crate::document::tests::app();
    app.buffer = Buffer::from_bytes(b"first target\nsecond target\nthird target").unwrap();
    let at = |i| Position::from_char(&app.buffer, i);
    let initial = vec![
        Selection::new(at(26), at(20)),
        Selection::new(at(39), at(33)),
    ];
    app.cursors = MultiCursor::from_cursors(initial);
    let before = app.cursors.cursors().to_vec();
    app.viewport.scroll_x = 3.0;
    app.viewport.scroll_y = 15.0;
    open_find(&mut app, false);
    find_next(&mut app);
    assert_ne!(app.cursors.cursors(), before.as_slice());
    cancel(&mut app);
    assert_eq!(app.cursors.cursors(), before.as_slice());
    assert_eq!((app.viewport.scroll_x, app.viewport.scroll_y), (3.0, 15.0));
}

#[test]
fn cancel_after_edit_cannot_replay_stale_offsets() {
    let mut app = crate::document::tests::app();
    app.buffer = Buffer::from_bytes(b"sample").unwrap();
    app.cursors = MultiCursor::new(Selection::cursor(Position::from_char(&app.buffer, 6)));
    open_find(&mut app, true);
    app.buffer.delete(0..6);
    app.cursors = MultiCursor::new(Selection::cursor(Position::document_start()));
    cancel(&mut app);
    assert_eq!(app.cursors.primary().head.char, 0);
}

#[test]
fn invalid_regex_clears_previous_results_and_blocks_replacement_until_fixed() {
    let mut buffer = Buffer::from_bytes(b"cat cat").unwrap();
    let mut bar = SearchBarState::new(true);
    bar.regex = true;
    bar.find_query.push_str("cat");
    bar.sync_query(&buffer);
    assert_eq!(bar.search_bar.matches().len(), 2);
    bar.find_query.push_str("[");
    bar.sync_query(&buffer);
    assert!(bar.query_error.as_deref().unwrap().contains("unclosed"));
    assert!(bar.search_bar.matches().is_empty());
    assert!(bar.next_match().is_none());
    assert!(bar.replace_current(&mut buffer).is_none());
    assert!(bar.replace_all(&mut buffer).is_none());
    assert_eq!(buffer.text(), "cat cat");
    bar.find_query.pop();
    bar.sync_query(&buffer);
    assert!(bar.query_error.is_none());
    assert_eq!(bar.search_bar.matches().len(), 2);
}

#[test]
fn wrapped_whitespace_and_rulers_preserve_search_selection_and_cancel_position() {
    use crate::settings::SettingsState;
    use std::time::Duration;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{"editor.showWhitespace":true,"editor.wordWrap":true,"editor.columnRulers":[8,16]}"#,
    )
    .unwrap();
    let mut app = crate::document::tests::app();
    app.buffer =
        Buffer::from_bytes(b"one two three four five six seven eight\n\ttarget text").unwrap();
    app.viewport.width = 175.0;
    app.viewport.height = 600.0;
    app.viewport.scroll_x = 20.0;
    SettingsState::new(path).apply_to_app(&mut app);
    assert_eq!(app.viewport.scroll_x, 0.0);
    assert!(app.editor_view.metrics().word_wrap);
    let at = |i| Position::from_char(&app.buffer, i);
    app.cursors = MultiCursor::new(Selection::new(at(3), at(0)));
    let before = app.cursors.primary();
    open_find(&mut app, false);
    let bar = app.ui.search_bar.as_mut().unwrap();
    bar.find_query = crate::field::QueryField::from_text("target");
    bar.sync_query(&app.buffer);
    find_next(&mut app);
    let frame = app.editor_view.build_frame(
        &app.buffer,
        &app.cursors,
        &app.viewport,
        Duration::ZERO,
        None,
    );
    assert_eq!(frame.column_ruler_x.len(), 2);
    assert!(frame.whitespace.iter().any(|m| m.is_tab));
    assert_eq!(
        app.buffer.text_range(app.cursors.primary().char_range()),
        "target"
    );
    cancel(&mut app);
    assert_eq!(app.cursors.primary(), before);
}
