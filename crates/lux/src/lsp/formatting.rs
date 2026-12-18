//! Format on a cheap snapshot, then commit exactly one undo step if the
//! original document is still current. No buffer replacement or disk I/O.
use lux_core::buffer::Buffer;
use lux_core::edit::Edit;
use lux_core::history::Transaction;
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position as CorePosition;
use lux_core::selection::Selection;
use lux_lsp::async_lsp::lsp_types::{Position, TextEdit};

use crate::app::App;

pub(crate) struct Prepared {
    edits: Vec<Edit>,
    shifts: Vec<Shift>,
}

impl Prepared {
    pub(super) fn is_empty(&self) -> bool {
        self.edits.is_empty()
    }
}

struct Shift {
    start: usize,
    end: usize,
    new_start: usize,
    new_end: usize,
}

pub(super) fn can_format(app: &App) -> bool {
    !app.buffer.is_huge_file_mode() && !app.editing_blocked() && !app.ime.is_composing()
}

// Completion clamps out-of-range positions. Formatting must instead reject
// malformed edits (including positions halfway through a surrogate pair).
pub(super) fn offset(buffer: &Buffer, pos: Position) -> Result<usize, String> {
    let index = super::completion_accept::lsp_position_to_char(buffer, pos);
    let rope = buffer.rope();
    let line = rope.char_to_line(index);
    let units = rope.char_to_utf16_cu(index) - rope.char_to_utf16_cu(rope.line_to_char(line));
    if line == pos.line as usize && units == pos.character as usize {
        Ok(index)
    } else {
        Err("invalid UTF-16 position".into())
    }
}

/// Validate the entire batch against the same snapshot. LSP permits several
/// inserts at one offset followed by a replacement there. Apply edits in
/// reverse order so their coordinates stay valid and inserts keep wire order.
pub(super) fn prepare(buffer: &Buffer, mut changes: Vec<TextEdit>) -> Result<Prepared, String> {
    changes.sort_by_key(|edit| edit.range.start);
    let mut previous_end = 0;
    let mut edits = Vec::new();
    let mut shifts = Vec::new();
    for change in changes {
        let start = offset(buffer, change.range.start)?;
        let end = offset(buffer, change.range.end)?;
        if end < start || start < previous_end {
            return Err("overlapping or reversed formatting ranges".into());
        }
        previous_end = end;
        let old = buffer.text_range(start..end);
        let new = change
            .new_text
            .replace("\r\n", "\n")
            .replace(['\r', '\n'], buffer.eol().as_str());
        if old == new {
            continue;
        }
        map_replacement(&mut shifts, start, &old, &new);
        // Reversed below: delete the original text before inserting.
        if !new.is_empty() {
            edits.push(Edit::insert(start, new));
        }
        if !old.is_empty() {
            edits.push(Edit::Delete {
                char_idx: start,
                text: old,
            });
        }
    }
    edits.reverse();
    Ok(Prepared { edits, shifts })
}

// Whole-document formatters often return one edit even if only indentation
// changed. Align non-whitespace characters so a selection still covers its
// identifier after reflow. For a rewritten token, retain the shared suffix
// and clamp interior carets to the new span.
fn map_replacement(shifts: &mut Vec<Shift>, start: usize, old: &str, new: &str) {
    let mut left = old.chars().peekable();
    let mut right = new.chars().peekable();
    let mut i = start;
    let mut j = shifts.last().map_or(start, |s| s.new_end + (start - s.end));
    while left.peek().is_some() || right.peek().is_some() {
        if left.peek() == right.peek() {
            left.next();
            right.next();
            i += 1;
            j += 1;
            continue;
        }
        let (from, to) = (i, j);
        while left.next_if(|c| c.is_whitespace()).is_some() {
            i += 1;
        }
        while right.next_if(|c| c.is_whitespace()).is_some() {
            j += 1;
        }
        if left.peek() != right.peek() {
            let suffix = left
                .clone()
                .rev()
                .zip(right.clone().rev())
                .take_while(|(a, b)| a == b)
                .count();
            i += left.by_ref().count() - suffix;
            j += right.by_ref().count() - suffix;
        }
        shifts.push(Shift {
            start: from,
            end: i,
            new_start: to,
            new_end: j,
        });
    }
}

fn remap(shifts: &[Shift], index: usize, stick_left: bool) -> usize {
    let count = shifts.partition_point(|s| s.start < index || (!stick_left && s.start == index));
    let Some(s) = shifts[..count].last() else {
        return index;
    };
    if index >= s.end {
        s.new_end + (index - s.end)
    } else {
        (s.new_start + (index - s.start)).min(s.new_end)
    }
}

pub(super) fn finish(app: &mut App, revision: u64, result: Result<Prepared, String>) -> bool {
    if app.buffer.revision() != revision || !can_format(app) {
        return false;
    }
    let Prepared { edits, shifts } = match result {
        Ok(prepared) => prepared,
        Err(error) => {
            app.documents.message = Some(format!("Formatting failed: {error}"));
            return true;
        }
    };
    if edits.is_empty() {
        return false;
    }

    // Use the live selection: users can move the caret while awaiting the
    // server. History reconstructs MultiCursor with the primary cursor last.
    let before = crate::input::with_primary_last(&app.cursors);
    for edit in &edits {
        edit.apply(&mut app.buffer);
    }
    let after: Vec<_> = before
        .iter()
        .map(|selection| {
            let upper = selection.ordered().1.char;
            let position = |index| {
                let stick_left = !selection.is_empty() && index == upper;
                CorePosition::from_char(&app.buffer, remap(&shifts, index, stick_left))
            };
            Selection::new(
                position(selection.anchor.char),
                position(selection.head.char),
            )
        })
        .collect();
    app.cursors = MultiCursor::from_cursors(after.clone());
    app.snippet_session = None;
    super::completion_popup::dismiss_completion(app);
    app.ui.lsp.hover_popup = None;
    app.history
        .record(Transaction::formatting(edits.clone(), before, after));
    app.note_edit_for_soft_undo(&edits);
    app.update_goal_columns();
    app.sync_syntax_incremental(&edits);
    if app.ui.split.is_active() {
        crate::split::clone_view::sync_cloned_panes_after_edit(app, &edits);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use lux_core::buffer::Eol;
    use lux_lsp::async_lsp::lsp_types::Range;

    fn app_with(text: &str) -> App {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
        app
    }

    fn change(start: (u32, u32), end: (u32, u32), new_text: &str) -> TextEdit {
        TextEdit {
            range: Range::new(Position::new(start.0, start.1), Position::new(end.0, end.1)),
            new_text: new_text.into(),
        }
    }

    #[test]
    fn whole_document_format_follows_tokens_and_restores_primary_and_scroll() {
        let original = "🦀=α;\r\nfoo();\r\n";
        let mut app = app_with(original);
        let change = change((0, 0), (2, 0), "🦀 = α;\n    foo();\n");
        let revision = app.buffer.revision();
        let reply = prepare(&app.buffer, vec![change]);
        // A selection made after the request also has to survive.
        let pos = |idx| CorePosition::from_char(&app.buffer, idx);
        let original_cursors = MultiCursor::from_cursors(vec![
            Selection::new(pos(6), pos(9)),
            Selection::new(pos(3), pos(2)),
        ]);
        app.cursors = original_cursors.clone();
        app.viewport.scroll_y = 47.0;
        assert!(finish(&mut app, revision, reply));
        assert_eq!(app.buffer.eol(), Eol::Crlf);
        assert_eq!(app.buffer.text(), "🦀 = α;\r\n    foo();\r\n");
        assert_eq!(app.viewport.scroll_y, 47.0);
        let formatted = app.cursors.clone();
        assert_eq!(formatted.primary().head.char, 4);
        assert_eq!(formatted.primary().anchor.char, 5);
        assert_eq!(formatted.cursors()[1].anchor.char, 12);
        assert_eq!(formatted.cursors()[1].head.char, 15);
        assert!(app.undo_step());
        assert_eq!(app.cursors, original_cursors);
        assert_eq!(app.buffer.text(), original);
        assert!(!app.undo_step());
        assert!(app.redo_step());
        assert_eq!(app.buffer.text(), "🦀 = α;\r\n    foo();\r\n");
        assert_eq!(app.cursors, formatted);
        assert_eq!(app.viewport.scroll_y, 47.0);
    }

    #[test]
    fn multiple_unsorted_utf16_edits_and_same_offset_inserts_are_one_step() {
        let mut app = app_with("🦀ab");
        let revision = app.buffer.revision();
        let result = prepare(
            &app.buffer,
            vec![
                change((0, 3), (0, 4), "z"),
                change((0, 2), (0, 2), "x"),
                change((0, 2), (0, 2), "y"),
            ],
        );
        assert!(finish(&mut app, revision, result));
        assert_eq!(app.buffer.text(), "🦀xyaz");
        assert!(app.undo_step());
        assert_eq!(app.buffer.text(), "🦀ab");
        assert!(!app.undo_step());
        assert!(app.redo_step());
        assert_eq!(app.buffer.text(), "🦀xyaz");
    }

    #[test]
    fn late_reply_after_typing_or_reopening_cannot_replace_text() {
        let mut app = app_with("old");
        for reopen in [false, true] {
            let revision = app.buffer.revision();
            let reply = prepare(&app.buffer, vec![change((0, 0), (0, 3), "new")]);
            if reopen {
                app.buffer = Buffer::from_bytes(b"old!").unwrap();
            } else {
                app.buffer.insert(3, "!");
            }
            assert!(!finish(&mut app, revision, reply));
            assert_eq!(app.buffer.text(), "old!");
            assert!(!app.undo_step());
        }
    }

    #[test]
    fn failed_empty_identical_and_invalid_edits_leave_history_untouched() {
        let mut app = app_with("🦀abc\r\n");
        let revision = app.buffer.revision();
        for edits in [vec![], vec![change((0, 0), (1, 0), "🦀abc\n")]] {
            let result = prepare(&app.buffer, edits);
            assert!(!finish(&mut app, revision, result));
        }
        for invalid in [
            change((0, 1), (0, 2), "bad"),
            change((0, 3), (0, 2), "bad"),
            change((0, 2), (0, 5), "overlap"),
            change((0, 9), (0, 9), "bad"),
            change((3, 0), (3, 0), "bad"),
        ] {
            let reply = prepare(&app.buffer, vec![change((0, 2), (0, 3), "x"), invalid]);
            assert!(reply.is_err());
            assert!(finish(&mut app, revision, reply));
        }
        assert!(finish(
            &mut app,
            revision,
            Err("server disconnected".into())
        ));
        assert_eq!(
            app.documents.message.as_deref(),
            Some("Formatting failed: server disconnected")
        );
        assert_eq!(app.buffer.revision(), revision);
        assert_eq!(app.buffer.text(), "🦀abc\r\n");
        assert!(!app.undo_step());
    }
}
