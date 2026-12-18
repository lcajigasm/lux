//! Memory the editor keeps about its carets beyond their current positions.

use crate::input::clipboard::ClipboardMemory;
use lux_core::multicursor::MultiCursor;

pub(crate) mod soft_undo;

/// What the carets remember between commands: the column each caret aims
/// for on vertical motion, the per-caret pieces of the last copy, and
/// where they have been, for soft undo.
pub(crate) struct CaretMemory {
    pub(crate) scopes: Vec<(u64, MultiCursor, MultiCursor)>,
    pub(crate) goal_columns: Vec<usize>,
    pub(crate) clipboard: ClipboardMemory,
    pub(crate) soft_undo: soft_undo::SoftUndo,
}

impl Default for CaretMemory {
    fn default() -> Self {
        Self {
            scopes: Vec::new(),
            goal_columns: vec![0],
            clipboard: ClipboardMemory::default(),
            soft_undo: soft_undo::SoftUndo::default(),
        }
    }
}
