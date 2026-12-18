//! Undo/redo built on invertible `Edit`s, not whole-document snapshots — the
//! specific mistake `lux-edit` v0 made cloning the whole rope per undo step
//! (ADR 0001). A `Transaction` is one undo step: the edits it applied, plus
//! the cursor selections immediately before and after, so undo restores
//! cursor positions, not just text.
//!
//! Consecutive transactions are coalesced when they're structurally a
//! continuation of each other (typing right after the last insert,
//! backspacing/deleting right where the last delete left off) — see
//! `should_coalesce`. A pause is the gap since the previous chained edit,
//! measured when the next edit arrives. Nothing wakes up to watch the clock.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::buffer::Buffer;
use crate::edit::Edit;
use crate::selection::Selection;

pub mod codec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub edits: Vec<Edit>,
    pub selections_before: Vec<Selection>,
    pub selections_after: Vec<Selection>,
    /// Whether this transaction is eligible to coalesce with an adjacent one
    /// (see `should_coalesce`). Only single-cursor, single-edit transactions
    /// built via `Transaction::single` are chainable — a deliberate N-cursor
    /// edit built via `Transaction::new` always gets its own undo step,
    /// regardless of whether its edits happen to sit next to a later one.
    chainable: bool,
    /// Operation provenance for the current editing session. Like coalescing
    /// eligibility it is transient, independent of persisted undo contents.
    formatting: bool,
}

impl Transaction {
    /// A general transaction: one or more edits applied atomically (e.g. the
    /// same edit applied to N cursors in one go). Never coalesces.
    pub fn new(
        edits: Vec<Edit>,
        selections_before: Vec<Selection>,
        selections_after: Vec<Selection>,
    ) -> Transaction {
        Transaction {
            edits,
            selections_before,
            selections_after,
            chainable: false,
            formatting: false,
        }
    }

    /// A formatter applied these edits to the document as a single step.
    pub fn formatting(edits: Vec<Edit>, before: Vec<Selection>, after: Vec<Selection>) -> Self {
        Self {
            formatting: true,
            ..Self::new(edits, before, after)
        }
    }

    /// A single-cursor, single-edit transaction — the common case of typing
    /// or backspacing one character (or pasting one run of text at one
    /// cursor). Eligible to coalesce with an adjacent transaction of the
    /// same kind.
    pub fn single(
        edit: Edit,
        selection_before: Selection,
        selection_after: Selection,
    ) -> Transaction {
        Transaction {
            edits: vec![edit],
            selections_before: vec![selection_before],
            selections_after: vec![selection_after],
            chainable: true,
            formatting: false,
        }
    }

    pub fn apply(&self, buffer: &mut Buffer) {
        for edit in &self.edits {
            edit.apply(buffer);
        }
    }

    /// Reverts every edit in this transaction, in reverse order — undoing a
    /// sequence of edits one at a time, latest first, is what makes each
    /// edit's recorded char offsets valid again.
    pub fn undo(&self, buffer: &mut Buffer) {
        for edit in self.edits.iter().rev() {
            edit.invert().apply(buffer);
        }
    }
}

/// True when `next` should collapse into `prev` as one undo step, rather
/// than becoming its own. Both must be `chainable`, and `next`'s single edit
/// must sit exactly where `prev`'s most recent edit left off: consecutive
/// inserts in the same word, or consecutive deletes at the same position
/// (holding Delete) or immediately before it (holding Backspace).
fn should_coalesce(prev: &Transaction, next: &Transaction) -> bool {
    if !prev.chainable || !next.chainable {
        return false;
    }
    let (Some(prev_edit), Some(next_edit)) = (prev.edits.last(), next.edits.first()) else {
        return false;
    };
    match (prev_edit, next_edit) {
        (
            Edit::Insert {
                char_idx: p_idx,
                text: p_text,
            },
            Edit::Insert {
                char_idx: n_idx,
                text: n_text,
            },
        ) => *n_idx == p_idx + p_text.chars().count() && continues_typing_group(p_text, n_text),
        (
            Edit::Delete {
                char_idx: p_idx,
                text: _,
            },
            Edit::Delete {
                char_idx: n_idx,
                text: n_text,
            },
        ) => {
            // Forward-delete chain (cursor fixed, e.g. holding Delete) or
            // backspace chain (cursor moves left, e.g. holding Backspace).
            (*n_idx == *p_idx || n_idx + n_text.chars().count() == *p_idx) && !n_text.is_empty()
        }
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TypingClass {
    Word,
    Space,
    Mark,
}

fn typing_class(ch: char) -> TypingClass {
    if ch.is_alphanumeric() || ch == '_' {
        TypingClass::Word
    } else if ch.is_whitespace() {
        TypingClass::Space
    } else {
        TypingClass::Mark
    }
}

/// Inserts coalesce inside a word, inside a run of punctuation, or when a
/// word continues a whitespace character that opened the group (`" world"`).
/// A newline always starts a new step. This is structural, not a timer.
fn continues_typing_group(prev: &str, next: &str) -> bool {
    if prev.chars().any(|ch| ch == '\n' || ch == '\r')
        || next.chars().any(|ch| ch == '\n' || ch == '\r')
    {
        return false;
    }
    let (Some(left), Some(right)) = (prev.chars().last(), next.chars().next()) else {
        return false;
    };
    match (typing_class(left), typing_class(right)) {
        (TypingClass::Word, TypingClass::Word) | (TypingClass::Mark, TypingClass::Mark) => true,
        (TypingClass::Space, TypingClass::Word | TypingClass::Space) => {
            prev.chars().all(char::is_whitespace)
        }
        _ => false,
    }
}

impl Transaction {
    /// Marks a one-edit transaction as eligible to coalesce. Multi-edit
    /// transactions stay their own undo step.
    pub fn chained(mut self) -> Self {
        if self.edits.len() == 1 {
            self.chainable = true;
        }
        self
    }
}

/// Gap after which the next chained edit starts its own undo step.
pub const TYPING_PAUSE: Duration = Duration::from_secs(1);

#[derive(Debug, Default, Clone)]
pub struct History {
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    state: u64,
    next_state: u64,
    last_chained_at: Option<Instant>,
    revision: Revision,
}

/// Process-unique identifier of a history's exact contents. Every mutation
/// takes a fresh value from one global counter, so two histories share a
/// revision only when one is an unmodified clone of the other. Session
/// persistence uses it to skip re-encoding a history that has not changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Revision(u64);

static NEXT_REVISION: AtomicU64 = AtomicU64::new(1);

impl Revision {
    fn fresh() -> Revision {
        Revision(NEXT_REVISION.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for Revision {
    fn default() -> Self {
        Revision::fresh()
    }
}

/// One undo step. The transaction sits behind an `Arc`, so cloning a
/// `History` (as session persistence does on every debounced write) copies
/// pointers, never edit text: a large paste is shared, not duplicated.
/// Only coalescing into the newest step copies it, and only while a clone
/// still holds it.
#[derive(Debug, Clone)]
struct HistoryEntry {
    transaction: Arc<Transaction>,
    before: u64,
    after: u64,
    /// Set by [`History::checkpoint`]: nothing coalesces into this step
    /// any more. Kept outside the shared transaction so sealing a step
    /// never copies it.
    sealed: bool,
}

impl History {
    pub fn new() -> History {
        History::default()
    }

    /// Records `transaction`, which the caller has already applied to the
    /// buffer. Coalesces into the previous undo step when it's a structural
    /// continuation (see `should_coalesce`); otherwise pushes a new step.
    /// Recording anything clears the redo stack, since redoing past it would
    /// no longer replay onto the buffer state it was computed against.
    /// Places the last chained edit at `at`. The next chained edit at least
    /// [`TYPING_PAUSE`] later starts a new undo step.
    pub fn note_typing_instant(&mut self, at: Instant) {
        self.last_chained_at = Some(at);
    }

    pub fn record(&mut self, transaction: Transaction) {
        if transaction.edits.is_empty() {
            return;
        }
        self.revision = Revision::fresh();
        if transaction.chainable {
            let now = Instant::now();
            if self
                .last_chained_at
                .is_some_and(|prev| now.saturating_duration_since(prev) >= TYPING_PAUSE)
            {
                self.checkpoint();
            }
            self.last_chained_at = Some(now);
        }
        self.next_state = self
            .next_state
            .checked_add(1)
            .expect("history state exhausted");
        let before = self.state;
        self.state = self.next_state;
        self.redo_stack.clear();
        if let Some(last) = self.undo_stack.last_mut()
            && !last.sealed
            && should_coalesce(&last.transaction, &transaction)
        {
            let merged = Arc::make_mut(&mut last.transaction);
            merged.edits.extend(transaction.edits);
            merged.selections_after = transaction.selections_after;
            last.after = self.state;
            return;
        }
        self.undo_stack.push(HistoryEntry {
            transaction: Arc::new(transaction),
            before,
            after: self.state,
            sealed: false,
        });
    }

    /// Undoes the last recorded step, mutating `buffer` in place. Returns
    /// the cursor selections to restore, or `None` if there's nothing to
    /// undo.
    pub fn undo(&mut self, buffer: &mut Buffer) -> Option<Vec<Selection>> {
        let entry = self.undo_stack.pop()?;
        self.revision = Revision::fresh();
        entry.transaction.undo(buffer);
        let selections = entry.transaction.selections_before.clone();
        self.state = entry.before;
        self.redo_stack.push(entry);
        Some(selections)
    }

    /// Re-applies the last undone step. Returns the cursor selections to
    /// restore, or `None` if there's nothing to redo.
    pub fn redo(&mut self, buffer: &mut Buffer) -> Option<Vec<Selection>> {
        let entry = self.redo_stack.pop()?;
        self.revision = Revision::fresh();
        entry.transaction.apply(buffer);
        let selections = entry.transaction.selections_after.clone();
        self.state = entry.after;
        self.undo_stack.push(entry);
        Some(selections)
    }

    /// The edits the last [`Self::undo`] applied to the buffer, in the
    /// order it applied them. Empty if nothing has been undone.
    pub fn undone_edits(&self) -> Vec<Edit> {
        self.redo_stack
            .last()
            .map(|entry| {
                entry
                    .transaction
                    .edits
                    .iter()
                    .rev()
                    .map(Edit::invert)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The edits the last [`Self::redo`] (or recorded step) applied, in
    /// order. Empty if there is none.
    pub fn redone_edits(&self) -> Vec<Edit> {
        self.undo_stack
            .last()
            .map(|entry| entry.transaction.edits.clone())
            .unwrap_or_default()
    }

    pub fn next_undo_is_formatting(&self) -> bool {
        self.undo_stack
            .last()
            .is_some_and(|entry| entry.transaction.formatting)
    }

    pub fn next_redo_is_formatting(&self) -> bool {
        self.redo_stack
            .last()
            .is_some_and(|entry| entry.transaction.formatting)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Identifies the exact branch that would be restored by redo.
    pub fn redo_state_id(&self) -> Option<u64> {
        self.redo_stack.last().map(|entry| entry.after)
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Identifies the current content state within this History's lifetime.
    /// Undo/redo restores IDs; a new branch never reuses a discarded ID.
    pub fn state_id(&self) -> u64 {
        self.state
    }

    /// Makes the current state reachable by undo even if later typing would
    /// otherwise coalesce across a saved snapshot or explicit command boundary.
    pub fn checkpoint(&mut self) -> u64 {
        if let Some(last) = self.undo_stack.last_mut()
            && last.transaction.chainable
            && !last.sealed
        {
            last.sealed = true;
            self.revision = Revision::fresh();
        }
        self.state
    }

    /// Changes whenever undo, redo, recording or a checkpoint changes this
    /// history. Equal values mean equal contents (see [`Revision`]).
    pub fn revision(&self) -> u64 {
        self.revision.0
    }
}

#[cfg(test)]
mod tests;
