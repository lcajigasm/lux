//! TODO B-02: searching must not copy the document. Counts the bytes the
//! test thread allocates for one Cmd+D, one Find All and one expand-to-tag
//! on a 100k-line buffer, against the size of the buffer itself.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use lux_core::buffer::Buffer;
use lux_core::find_replace::{Query, find_all};
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_core::selection_ops::{expand_to_tag, select_all_occurrences, select_next_occurrence};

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

fn allocated_by<T>(work: impl FnOnce() -> T) -> (T, usize) {
    ALLOCATED.with(|total| total.set(Some(0)));
    let result = work();
    let bytes = ALLOCATED.with(|total| total.replace(None).unwrap());
    (result, bytes)
}

/// 100k lines of HTML-ish text, ~4.5 MB, with `needle` twice near the end
/// and an `<em>` element around it.
fn large_buffer() -> Buffer {
    let mut text = "<div class=\"row\"><span>cell número</span></div>\n".repeat(100_000);
    text.push_str("<em>needle and needle</em>\n");
    Buffer::from_bytes(text.as_bytes()).unwrap()
}

/// Far below one copy of the buffer; what is left is compiled regexes and
/// the results.
const CEILING: usize = 256 * 1024;

#[test]
fn searching_a_large_buffer_does_not_copy_it() {
    let buffer = large_buffer();
    let size = buffer.rope().len_bytes();
    assert!(size > 4_000_000);
    let at = buffer.len_chars() - "needle</em>\n".chars().count() + 2;
    let caret = MultiCursor::new(Selection::cursor(Position::from_char(&buffer, at)));

    let (next, cmd_d) = allocated_by(|| select_next_occurrence(&buffer, &caret));
    assert_eq!(next.count(), 2);
    let (all, cmd_shift_l) = allocated_by(|| select_all_occurrences(&buffer, &caret));
    assert_eq!(all.count(), 2);
    let (matches, find) = allocated_by(|| find_all(&buffer, &Query::new("needle")).unwrap());
    assert_eq!(matches.len(), 2);
    let (regex_matches, find_regex) =
        allocated_by(|| find_all(&buffer, &Query::new(r"ne+dle\b").regex(true)).unwrap());
    assert_eq!(regex_matches.len(), 2);
    let (tag, tag_bytes) = allocated_by(|| expand_to_tag(&buffer, caret.primary()));
    assert_eq!(buffer.text_range(tag.char_range()), "needle and needle");

    for (what, bytes) in [
        ("Cmd+D", cmd_d),
        ("select all occurrences", cmd_shift_l),
        ("Find All", find),
        ("regex Find All", find_regex),
        ("expand to tag", tag_bytes),
    ] {
        eprintln!("{what}: {bytes} bytes allocated, buffer is {size} bytes");
        assert!(
            bytes < CEILING,
            "{what} allocated {bytes} bytes on a {size}-byte buffer"
        );
    }
}
