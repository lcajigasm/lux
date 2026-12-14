//! Undo-safe completion acceptance (`TextEdit`, `InsertReplaceEdit`,
//! `additionalTextEdits`, snippets, and Replace vs Insert modes) (L-02).

use lux_core::buffer::Buffer;
use lux_core::edit::Edit;
use lux_core::history::Transaction;
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position as CorePosition;
use lux_core::selection::Selection;
use lux_lsp::async_lsp::lsp_types::{
    CompletionItem, CompletionTextEdit, InsertTextFormat, Position, Range, TextEdit,
};

use super::auto_complete::{CompletionMode, word_bounds_at};
use super::completion_popup::dismiss_completion;
use crate::app::App;

/// Converts an LSP UTF-16 `Position` to a rope char index in O(log N) without
/// copying the buffer.
pub(crate) fn lsp_position_to_char(buffer: &Buffer, pos: Position) -> usize {
    let rope = buffer.rope();
    let total_lines = rope.len_lines();
    if total_lines == 0 {
        return 0;
    }
    let line = (pos.line as usize).min(total_lines - 1);
    let line_start_char = rope.line_to_char(line);
    let line_slice = rope.line(line);
    let mut line_chars = line_slice.len_chars();
    if line_chars > 0 && line_slice.char(line_chars - 1) == '\n' {
        line_chars -= 1;
        if line_chars > 0 && line_slice.char(line_chars - 1) == '\r' {
            line_chars -= 1;
        }
    }
    let line_end_char = line_start_char + line_chars;
    let line_start_u16 = rope.char_to_utf16_cu(line_start_char);
    let line_end_u16 = rope.char_to_utf16_cu(line_end_char);
    let target_u16 = (line_start_u16 + pos.character as usize).min(line_end_u16);
    rope.utf16_cu_to_char(target_u16)
}

/// Accepts `item` using `mode` (`Replace` vs `Insert`), recording one atomic
/// undo `Transaction` and keeping cursors, syntax, cloned panes, and LSP sync
/// consistent.
pub(crate) fn accept_completion(app: &mut App, item: &CompletionItem, mode: CompletionMode) {
    if app.buffer.is_huge_file_mode() || app.editing_blocked() {
        dismiss_completion(app);
        return;
    }

    let before_sels = vec![app.cursors.primary()];
    let cursor_char = app.cursors.primary().head.char;

    let (replace_start, replace_end, new_text) =
        resolve_replacement(&app.buffer, cursor_char, item, mode);
    let format = item
        .insert_text_format
        .unwrap_or(InsertTextFormat::PLAIN_TEXT);

    let mut edits: Vec<Edit> = Vec::new();
    let mut after_sel: Selection;

    let delete_len = replace_end.saturating_sub(replace_start);
    if delete_len > 0 {
        let del = Edit::delete(&app.buffer, replace_start, delete_len);
        del.apply(&mut app.buffer);
        edits.push(del);
    }

    if format == InsertTextFormat::SNIPPET {
        let (snippet_edit, session) =
            lux_core::snippets::insert(&mut app.buffer, replace_start, &new_text);
        after_sel = session.current_selection(&app.buffer);
        edits.push(snippet_edit);
        app.snippet_session = Some(session);
    } else {
        if !new_text.is_empty() {
            let ins = Edit::insert(replace_start, &new_text);
            ins.apply(&mut app.buffer);
            edits.push(ins);
        }
        let end_char = replace_start + new_text.chars().count();
        after_sel = Selection::cursor(CorePosition::from_char(&app.buffer, end_char));
    }

    if let Some(additional) = &item.additional_text_edits {
        apply_additional_edits(&mut app.buffer, additional, &mut edits, &mut after_sel);
    }

    if !edits.is_empty() {
        let transaction = Transaction::new(edits.clone(), before_sels, vec![after_sel]);
        app.history.record(transaction);
        app.cursors = MultiCursor::new(after_sel);
        app.note_edit_for_soft_undo(&edits);
        app.reset_goal_columns();
        app.sync_syntax_incremental(&edits);
        if app.ui.split.is_active() {
            crate::split::clone_view::sync_cloned_panes_after_edit(app, &edits);
        }
    }

    dismiss_completion(app);
    app.scheduler.invalidate_all();
}

/// Resolves `(start_char, end_char, new_text)` for accepting `item`.
fn resolve_replacement(
    buffer: &Buffer,
    cursor_char: usize,
    item: &CompletionItem,
    mode: CompletionMode,
) -> (usize, usize, String) {
    if let Some(edit) = &item.text_edit {
        let (range, new_text) = match edit {
            CompletionTextEdit::Edit(te) => (te.range, te.new_text.clone()),
            CompletionTextEdit::InsertAndReplace(ire) => {
                let r = match mode {
                    CompletionMode::Replace => ire.replace,
                    CompletionMode::Insert => ire.insert,
                };
                (r, ire.new_text.clone())
            }
        };
        let start = lsp_position_to_char(buffer, range.start);
        let mut end = lsp_position_to_char(buffer, range.end);
        // When the user kept typing after the server computed `textEdit`,
        // extend `end` to cover the typed prefix up to the cursor (and, in
        // Replace mode, the rest of the identifier).
        let (_, word_end) = word_bounds_at(buffer, cursor_char);
        end = match mode {
            CompletionMode::Replace => end.max(word_end),
            CompletionMode::Insert => end.max(cursor_char),
        };
        return (start, end, new_text);
    }

    let new_text = item
        .insert_text
        .clone()
        .unwrap_or_else(|| item.label.clone());
    let (word_start, word_end) = word_bounds_at(buffer, cursor_char);
    let end = match mode {
        CompletionMode::Replace => word_end,
        CompletionMode::Insert => cursor_char,
    };
    (word_start, end, new_text)
}

/// Applies `additionalTextEdits` (such as auto-imports) in reverse document
/// order, appending them to `edits` and adjusting `after_sel`.
fn apply_additional_edits(
    buffer: &mut Buffer,
    additional: &[TextEdit],
    edits: &mut Vec<Edit>,
    after_sel: &mut Selection,
) {
    if additional.is_empty() {
        return;
    }
    let mut sorted = additional.to_vec();
    sorted.sort_by_key(|e| std::cmp::Reverse(e.range.start));

    let mut sel_anchor = after_sel.anchor.char;
    let mut sel_head = after_sel.head.char;

    for edit in sorted {
        let (start, end) = range_to_chars(buffer, edit.range);
        let removed = end.saturating_sub(start);
        let inserted = edit.new_text.chars().count();
        if removed > 0 {
            let del = Edit::delete(buffer, start, removed);
            del.apply(buffer);
            edits.push(del);
        }
        if inserted > 0 {
            let ins = Edit::insert(start, &edit.new_text);
            ins.apply(buffer);
            edits.push(ins);
        }
        let delta = inserted as isize - removed as isize;
        if end <= sel_anchor {
            sel_anchor = sel_anchor.saturating_add_signed(delta);
        }
        if end <= sel_head {
            sel_head = sel_head.saturating_add_signed(delta);
        }
    }

    *after_sel = Selection::new(
        CorePosition::from_char(buffer, sel_anchor.min(buffer.len_chars())),
        CorePosition::from_char(buffer, sel_head.min(buffer.len_chars())),
    );
}

fn range_to_chars(buffer: &Buffer, range: Range) -> (usize, usize) {
    let start = lsp_position_to_char(buffer, range.start);
    let end = lsp_position_to_char(buffer, range.end).max(start);
    (start, end)
}
