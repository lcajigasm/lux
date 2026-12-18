//! Raw observations for the release harness. No sampling outside --probe.
use super::{App, Slot};
use std::fmt::Write;

pub(super) fn append(out: &mut String, app: &App, slot: &Slot) {
    let indexing = app
        .ui
        .session
        .symbols
        .as_ref()
        .is_some_and(|index| index.snapshot().is_indexing());
    let history = app
        .ui
        .term
        .active_pty()
        .map_or(0, |pty| pty.scrollback_position().history_lines);
    let _ = writeln!(out, "indexing={}\npty_lines={history}", u8::from(indexing));
    let _ = writeln!(
        out,
        "key_us={:?}\nframe_us={:?}",
        slot.key_us, slot.frame_us
    );
}
