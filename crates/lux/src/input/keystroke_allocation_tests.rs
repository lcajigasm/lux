//! TODO B-02: a keystroke must not copy the document. Counts what the UI
//! thread allocates for one typed character in a 100k-line Rust file with
//! the syntax worker running.

use lux_core::buffer::Buffer;
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_syntax::LanguageId;

use crate::app::App;
use crate::counting_alloc::allocated_by;

#[test]
fn a_keystroke_in_a_large_file_allocates_far_less_than_the_file() {
    let text = "fn value() -> usize { compute(42) }\n".repeat(100_000);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
    app.set_language_mode(Some(LanguageId::Rust));
    assert!(app.syntax.is_some());
    let middle = app.buffer.len_chars() / 2;
    app.cursors = MultiCursor::new(Selection::cursor(Position::from_char(&app.buffer, middle)));
    // The first keystroke after opening may grow buffers that later ones reuse.
    app.insert_at_cursor("y");

    let ((), bytes) = allocated_by(|| app.insert_at_cursor("x"));
    let size = app.buffer.rope().len_bytes();
    eprintln!("one keystroke: {bytes} bytes allocated on the UI thread, file is {size} bytes");
    assert!(
        bytes < 64 * 1024,
        "one keystroke allocated {bytes} bytes on a {size}-byte file"
    );
}
