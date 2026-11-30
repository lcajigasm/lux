//! A test-only global allocator that counts the bytes one thread allocates
//! while a measurement is open, for the TODO B-02 allocation tests.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct CountedAllocator;
thread_local! { static ALLOCATED: Cell<Option<usize>> = const { Cell::new(None) }; }

fn record(bytes: usize) {
    let _ = ALLOCATED.try_with(|total| {
        if let Some(previous) = total.get() {
            total.set(Some(previous.saturating_add(bytes)));
        }
    });
}

// Forwards every call unchanged; counts only a thread that is measuring.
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

/// Runs `work` and returns its result and the bytes this thread allocated
/// meanwhile.
pub(crate) fn allocated_by<T>(work: impl FnOnce() -> T) -> (T, usize) {
    ALLOCATED.with(|total| total.set(Some(0)));
    let result = work();
    let bytes = ALLOCATED.with(|total| total.replace(None).unwrap_or(0));
    (result, bytes)
}
