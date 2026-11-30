//! TODO B-02: the syntax worker must not copy the token list (or anything
//! else the size of the document) for each keystroke. Counts what one
//! incremental highlight and its update for the UI allocate on a 100k-line
//! Rust file. Only Rust allocations are counted: tree-sitter allocates its
//! trees with C `malloc`, which this allocator does not see.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use lux_syntax::{Document, Highlights, InputEdit, LanguageId, Point, TokenUpdate};

struct CountedAllocator;
thread_local! { static ALLOCATED: Cell<Option<usize>> = const { Cell::new(None) }; }

fn record(bytes: usize) {
    let _ = ALLOCATED.try_with(|total| {
        if let Some(previous) = total.get() {
            total.set(Some(previous.saturating_add(bytes)));
        }
    });
}

// Forwards every call unchanged; counts only the measuring thread.
unsafe impl GlobalAlloc for CountedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountedAllocator = CountedAllocator;

/// Inserts `text` at the start of `line` and returns the edit.
fn insert_at_line(rope: &mut ropey::Rope, line: usize, column: usize, text: &str) -> InputEdit {
    let start_byte = rope.line_to_byte(line) + column;
    rope.insert(rope.byte_to_char(start_byte), text);
    let start = Point { row: line, column };
    InputEdit {
        start_byte,
        old_end_byte: start_byte,
        new_end_byte: start_byte + text.len(),
        start_position: start,
        old_end_position: start,
        new_end_position: Point {
            row: line,
            column: column + text.len(),
        },
    }
}

#[test]
fn a_keystroke_highlight_allocates_far_less_than_the_document() {
    let mut source = String::new();
    for i in 0..25_000 {
        source.push_str(&format!(
            "fn item_{i}(value: usize) -> usize {{\n    let doubled = value * 2;\n    doubled + {i}\n}}\n"
        ));
    }
    let mut rope = ropey::Rope::from_str(&source);
    let mut doc = Document::new(LanguageId::Rust);
    let mut highlights = Highlights::full(&mut doc, &rope);
    let tokens_size = std::mem::size_of_val(highlights.tokens());
    // Inside `doubled` on a line in the middle: an identifier grows.
    let line = 50_001;
    let warm = insert_at_line(&mut rope, line, 9, "a");
    highlights.apply(&mut doc, &[warm], &rope);
    highlights.refresh_folds(&doc);

    let edit = insert_at_line(&mut rope, line, 10, "b");
    ALLOCATED.with(|total| total.set(Some(0)));
    highlights.apply(&mut doc, &[edit], &rope);
    let update = highlights.update();
    let bytes = ALLOCATED.with(|total| total.replace(None).unwrap());

    assert!(matches!(update, TokenUpdate::Splice { .. }));
    eprintln!(
        "one keystroke: {bytes} bytes allocated; the token list is {tokens_size} bytes, the text {}",
        rope.len_bytes()
    );
    assert!(
        bytes < 256 * 1024,
        "one keystroke allocated {bytes} bytes (token list {tokens_size} bytes)"
    );
}
