//! Edits that land as several changes at once (multi-cursor typing, Replace
//! All, undo of either) must reach the syntax worker in the coordinates
//! each change was applied in, or the cached colors drift from the text.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use lux_core::buffer::Buffer;
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_syntax::{Document, LanguageId, Token};

use crate::app::App;

fn rust_app(text: &str) -> (App, Arc<AtomicUsize>) {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
    app.cursors = MultiCursor::new(Selection::cursor(Position::document_start()));
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    app.ui.session.register_waker(Arc::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    }));
    app.set_language_mode(Some(LanguageId::Rust));
    (app, hits)
}

fn fresh_tokens(app: &App) -> Vec<Token> {
    let mut doc = Document::new(LanguageId::Rust);
    doc.set_rope(app.buffer.rope());
    doc.highlight_rope(app.buffer.rope())
}

/// Waits for the worker to deliver the colors a full highlight of the
/// current text has, and reports whether it did.
fn settles_to_fresh_tokens(app: &mut App, _hits: &AtomicUsize) -> bool {
    let expected = fresh_tokens(app);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        app.poll_syntax_highlighter();
        if app
            .syntax
            .as_ref()
            .is_some_and(|syntax| syntax.tokens[..] == expected[..])
        {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    false
}

fn line_starts(app: &App, lines: &[usize]) -> MultiCursor {
    let rope = app.buffer.rope();
    MultiCursor::from_cursors(
        lines
            .iter()
            .map(|&line| {
                Selection::cursor(Position::from_char(&app.buffer, rope.line_to_char(line)))
            })
            .collect(),
    )
}

const SOURCE: &str = "fn a() { 1 }\nfn b() { 2 }\nfn c() { 3 }\nfn d() { 4 }\n";

#[test]
fn typing_at_several_cursors_keeps_the_colors_of_a_full_highlight() {
    let (mut app, hits) = rust_app(SOURCE);
    assert!(settles_to_fresh_tokens(&mut app, &hits));
    app.cursors = line_starts(&app, &[0, 1, 2, 3]);
    for text in ["pub ", "/* é */ ", "\"s\" "] {
        app.insert_at_cursor(text);
    }
    assert!(
        settles_to_fresh_tokens(&mut app, &hits),
        "tokens={:?}\nexpected={:?}",
        app.syntax.as_ref().map(|syntax| &syntax.tokens),
        fresh_tokens(&app)
    );
}

#[test]
fn undoing_a_multi_cursor_edit_keeps_the_colors_of_a_full_highlight() {
    let (mut app, hits) = rust_app(SOURCE);
    app.cursors = line_starts(&app, &[0, 2, 3]);
    app.insert_at_cursor("// ");
    assert!(settles_to_fresh_tokens(&mut app, &hits));
    super::dispatch::execute_keymap_command(&mut app, "undo", None, None);
    assert_eq!(app.buffer.text(), SOURCE);
    assert!(settles_to_fresh_tokens(&mut app, &hits));
    super::dispatch::execute_keymap_command(&mut app, "redo", None, None);
    assert!(settles_to_fresh_tokens(&mut app, &hits));
}

/// The `InputEdit`s of a multi-cursor insert, checked against replaying
/// the same edits one at a time on the original text.
#[test]
fn input_edits_are_in_the_coordinates_each_edit_applied_in() {
    use lux_core::edit::Edit;

    let original = "αβ fn a() {}\nfn b() {}\n// é\nfn c() {}\n";
    let mut buffer = Buffer::from_bytes(original.as_bytes()).unwrap();
    // Highest offset first, as multi-cursor edits apply; then a delete.
    let edits = vec![
        Edit::insert(30, "\"x\"\n"),
        Edit::insert(13, "pub "),
        Edit::insert(1, "é\n"),
    ];
    let mut replay = Buffer::from_bytes(original.as_bytes()).unwrap();
    let mut expected = Vec::new();
    for edit in &edits {
        edit.apply(&mut buffer);
        let Edit::Insert { char_idx, text } = edit else {
            unreachable!()
        };
        let start_byte = replay.char_to_byte(*char_idx);
        let start_row = replay.byte_to_line(start_byte);
        edit.apply(&mut replay);
        let new_end_byte = start_byte + text.len();
        let new_end_row = replay.byte_to_line(new_end_byte);
        expected.push((
            start_byte,
            new_end_byte,
            (start_row, start_byte - replay.line_to_byte(start_row)),
            (new_end_row, new_end_byte - replay.line_to_byte(new_end_row)),
        ));
    }
    let delete = Edit::delete(&buffer, 3, 5);
    let deleted = match &delete {
        Edit::Delete { text, .. } => text.clone(),
        Edit::Insert { .. } => unreachable!(),
    };
    let start_byte = buffer.char_to_byte(3);
    delete.apply(&mut buffer);
    let mut all = edits.clone();
    all.push(delete);

    let got = crate::app::syntax::input_edits(&buffer, &all);
    for (edit, (start, new_end, start_at, new_end_at)) in got.iter().zip(&expected) {
        assert_eq!(
            (edit.start_byte, edit.old_end_byte, edit.new_end_byte),
            (*start, *start, *new_end)
        );
        assert_eq!(
            (edit.start_position.row, edit.start_position.column),
            *start_at
        );
        assert_eq!(
            (edit.new_end_position.row, edit.new_end_position.column),
            *new_end_at
        );
    }
    let last = got.last().unwrap();
    assert_eq!(
        (last.start_byte, last.old_end_byte, last.new_end_byte),
        (start_byte, start_byte + deleted.len(), start_byte)
    );
}
