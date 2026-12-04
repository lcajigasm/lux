use super::*;
use crate::position::Position;

#[test]
fn a_clone_shares_its_steps_and_stays_independent() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, &"pasted text ".repeat(1000));
    let end = buffer.len_chars();
    record_insert(&mut history, &mut buffer, end, "a");
    let snapshot = history.clone();
    assert!(Arc::ptr_eq(
        &history.undo_stack[0].transaction,
        &snapshot.undo_stack[0].transaction
    ));
    // Coalescing into the newest step and sealing it leave the clone
    // as it was.
    let end = buffer.len_chars();
    record_insert(&mut history, &mut buffer, end, "b");
    history.checkpoint();
    assert_eq!(
        snapshot.undo_stack.last().unwrap().transaction.edits.len(),
        1
    );
    assert!(!snapshot.undo_stack.last().unwrap().sealed);
    assert_eq!(
        history.undo_stack.last().unwrap().transaction.edits.len(),
        2
    );
    assert!(Arc::ptr_eq(
        &history.undo_stack[0].transaction,
        &snapshot.undo_stack[0].transaction
    ));
    let mut replay = buffer.clone();
    history.undo(&mut replay);
    history.undo(&mut replay);
    assert_eq!(replay.text(), "");
}

#[test]
fn saved_state_survives_undo_redo_coalescing_and_branching() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "a");
    record_insert(&mut history, &mut buffer, 1, "b");
    let saved = history.checkpoint();
    record_insert(&mut history, &mut buffer, 2, "c");
    let later = history.state_id();
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "ab");
    assert_eq!(history.state_id(), saved);
    history.redo(&mut buffer);
    assert_eq!(history.state_id(), later);
    history.undo(&mut buffer);
    record_insert(&mut history, &mut buffer, 2, "d");
    assert_ne!(history.state_id(), later);
    assert_ne!(history.state_id(), saved);
    assert!(!history.can_redo());
    history.undo(&mut buffer);
    assert_eq!(history.state_id(), saved);
    history.undo(&mut buffer);
    assert_eq!(history.state_id(), 0);
    assert_eq!(buffer.text(), "");
}

fn cursor_at(buffer: &Buffer, char_idx: usize) -> Selection {
    Selection::cursor(Position::from_char(buffer, char_idx))
}

fn record_insert(history: &mut History, buffer: &mut Buffer, char_idx: usize, text: &str) {
    let before = cursor_at(buffer, char_idx);
    let edit = Edit::insert(char_idx, text);
    edit.apply(buffer);
    let after = cursor_at(buffer, char_idx + text.chars().count());
    history.record(Transaction::single(edit, before, after));
}

#[test]
fn undo_reverts_a_single_insert() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "hello");

    assert_eq!(buffer.text(), "hello");
    let restored = history.undo(&mut buffer).unwrap();
    assert_eq!(buffer.text(), "");
    assert_eq!(restored, vec![cursor_at(&buffer, 0)]);
}

#[test]
fn redo_reapplies_an_undone_transaction() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "hi");

    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "");
    let restored = history.redo(&mut buffer).unwrap();
    assert_eq!(buffer.text(), "hi");
    assert_eq!(restored, vec![cursor_at(&buffer, 2)]);
}

#[test]
fn recording_a_new_transaction_clears_redo() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "a");
    history.undo(&mut buffer);
    assert!(history.can_redo());

    record_insert(&mut history, &mut buffer, 0, "b");
    assert!(!history.can_redo());
}

#[test]
fn consecutive_typing_coalesces_into_one_undo_step() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "h");
    record_insert(&mut history, &mut buffer, 1, "i");

    assert_eq!(buffer.text(), "hi");
    let restored = history.undo(&mut buffer).unwrap();
    assert_eq!(buffer.text(), "");
    assert_eq!(restored, vec![cursor_at(&buffer, 0)]);
    assert!(!history.can_undo());
}

#[test]
fn punctuation_and_a_new_word_start_their_own_undo_steps() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "h");
    record_insert(&mut history, &mut buffer, 1, "i");
    record_insert(&mut history, &mut buffer, 2, "!");
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "hi");
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "");

    for (idx, ch) in ["h", "e", "l", "l", "o", " ", "w"].into_iter().enumerate() {
        record_insert(&mut history, &mut buffer, idx, ch);
    }
    assert_eq!(buffer.text(), "hello w");
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "hello");
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "");
    assert!(!history.can_undo());
}

#[test]
fn non_adjacent_inserts_do_not_coalesce() {
    let mut buffer = Buffer::from_bytes(b"0123456789").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "a");
    record_insert(&mut history, &mut buffer, 9, "b"); // not adjacent to the first

    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "a0123456789");
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "0123456789");
}

#[test]
fn multi_edit_transactions_never_coalesce_with_anything() {
    let mut buffer = Buffer::from_bytes(b"ab").unwrap();
    let mut history = History::new();
    // A single N-cursor transaction: two inserts applied atomically,
    // back-to-front (rightmost cursor's edit first) so the leftmost
    // edit's char index isn't invalidated by the other.
    let edits = vec![Edit::insert(2, "Y"), Edit::insert(0, "X")];
    for edit in &edits {
        edit.apply(&mut buffer);
    }
    history.record(Transaction::new(edits, vec![], vec![]));
    assert_eq!(buffer.text(), "XabY");

    record_insert(&mut history, &mut buffer, 4, "Z");
    assert_eq!(buffer.text(), "XabYZ");

    history.undo(&mut buffer); // undoes only "Z"
    assert_eq!(buffer.text(), "XabY");
    history.undo(&mut buffer); // undoes the N-cursor transaction as one step
    assert_eq!(buffer.text(), "ab");
}

#[test]
fn backspace_chain_coalesces_and_undoes_as_one_step() {
    let mut buffer = Buffer::from_bytes(b"hello").unwrap();
    let mut history = History::new();
    for char_idx in (0..5).rev() {
        let before = cursor_at(&buffer, char_idx + 1);
        let edit = Edit::delete(&buffer, char_idx, 1);
        edit.apply(&mut buffer);
        let after = cursor_at(&buffer, char_idx);
        history.record(Transaction::single(edit, before, after));
    }

    assert_eq!(buffer.text(), "");
    history.undo(&mut buffer);
    assert_eq!(buffer.text(), "hello");
    assert!(!history.can_undo());
}

#[test]
fn c4_word_and_pause_groups_restore_selections() {
    let mut buffer = Buffer::from_bytes(b"").unwrap();
    let mut history = History::new();
    record_insert(&mut history, &mut buffer, 0, "a");
    record_insert(&mut history, &mut buffer, 1, "b");
    history.note_typing_instant(
        std::time::Instant::now() - (TYPING_PAUSE + std::time::Duration::from_millis(1)),
    );
    record_insert(&mut history, &mut buffer, 2, "c");
    assert_eq!(buffer.text(), "abc");
    let after_word = history.undo(&mut buffer).unwrap();
    assert_eq!(buffer.text(), "ab");
    assert_eq!(after_word, vec![cursor_at(&buffer, 2)]);
    let origin = history.undo(&mut buffer).unwrap();
    assert_eq!(buffer.text(), "");
    assert_eq!(origin, vec![cursor_at(&buffer, 0)]);
}

#[test]
fn undone_and_redone_edits_are_the_edits_applied_in_order() {
    let mut buffer = Buffer::from_bytes(b"abc").unwrap();
    let mut history = History::default();
    let edits = vec![Edit::insert(3, "!"), Edit::insert(0, ">")];
    for edit in &edits {
        edit.apply(&mut buffer);
    }
    history.record(Transaction::new(edits.clone(), Vec::new(), Vec::new()));
    assert_eq!(history.redone_edits(), edits);
    history.undo(&mut buffer);
    let undone = history.undone_edits();
    let mut replay = Buffer::from_bytes(b">abc!").unwrap();
    for edit in &undone {
        edit.apply(&mut replay);
    }
    assert_eq!(replay.text(), buffer.text());
    assert_eq!(buffer.text(), "abc");
    history.redo(&mut buffer);
    assert_eq!(history.redone_edits(), edits);
}
