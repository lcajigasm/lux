//! The mirror of an open document's text, kept as a rope so that applying
//! one edit and turning offsets into LSP positions cost `O(log n)` instead
//! of a copy of the whole document.
//!
//! Lines are the rope's lines (as in the app's own LSP positions): `\n`,
//! `\r\n` and `\r` as the spec says, plus the Unicode line separators ropey
//! also breaks on.

use async_lsp::lsp_types::{Position, Range};
use ropey::Rope;

use super::TextEdit;

/// One edit in the order the client applied it, in char offsets of the
/// text the previous edit left: remove `removed` chars at `start`, then
/// insert `inserted` there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharEdit<'a> {
    pub start: usize,
    pub removed: usize,
    pub inserted: &'a str,
}

/// The LSP position of char offset `char_idx`: its line, and its column in
/// UTF-16 code units.
pub(crate) fn char_to_position(rope: &Rope, char_idx: usize) -> Position {
    let char_idx = char_idx.min(rope.len_chars());
    let line = rope.char_to_line(char_idx);
    let line_start = rope.line_to_char(line);
    let column = rope.char_to_utf16_cu(char_idx) - rope.char_to_utf16_cu(line_start);
    Position {
        line: line as u32,
        character: column as u32,
    }
}

/// The char offset of LSP position `position`. A column past the end of
/// its line resolves to the end of the line's text (before its line
/// break); a line past the end of the document resolves to its end.
pub(crate) fn position_to_char(rope: &Rope, position: Position) -> usize {
    let line = position.line as usize;
    if line >= rope.len_lines() {
        return rope.len_chars();
    }
    let line_start = rope.line_to_char(line);
    let line_end = line_start + content_len(rope, line);
    let start_units = rope.char_to_utf16_cu(line_start);
    let end_units = rope.char_to_utf16_cu(line_end);
    let target = (start_units + position.character as usize).min(end_units);
    // A column inside a surrogate pair lands after the character, as the
    // spec's "between characters" reading of an invalid column allows.
    let char_idx = rope.utf16_cu_to_char(target);
    if rope.char_to_utf16_cu(char_idx) < target {
        char_idx + 1
    } else {
        char_idx
    }
}

/// The number of chars on `line`, not counting its line break.
fn content_len(rope: &Rope, line: usize) -> usize {
    let slice = rope.line(line);
    let mut len = slice.len_chars();
    if len > 0 && is_break(slice.char(len - 1)) {
        len -= 1;
        if len > 0 && slice.char(len) == '\n' && slice.char(len - 1) == '\r' {
            len -= 1;
        }
    }
    len
}

fn is_break(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// The range and text of the change event that performs `edit` on `rope`
/// (before it applies). LSP has no position between the `\r` and `\n` of a
/// line break, so an end of the edit that falls there is moved out over the
/// `\r` or `\n` and that character is sent again as part of the text.
pub(crate) fn lsp_change(rope: &Rope, edit: &CharEdit<'_>) -> (Range, String) {
    let len = rope.len_chars();
    let mut start = edit.start.min(len);
    let mut end = (edit.start + edit.removed).min(len).max(start);
    let mut text = String::with_capacity(edit.inserted.len() + 2);
    if inside_crlf(rope, start) {
        start -= 1;
        text.push('\r');
    }
    text.push_str(edit.inserted);
    if inside_crlf(rope, end) {
        end += 1;
        text.push('\n');
    }
    let range = Range {
        start: char_to_position(rope, start),
        end: char_to_position(rope, end),
    };
    (range, text)
}

fn inside_crlf(rope: &Rope, char_idx: usize) -> bool {
    char_idx > 0
        && char_idx < rope.len_chars()
        && rope.char(char_idx - 1) == '\r'
        && rope.char(char_idx) == '\n'
}

/// Applies `edit` to `rope`, clamping offsets past the end.
pub(crate) fn apply_char_edit(rope: &mut Rope, edit: &CharEdit<'_>) {
    let start = edit.start.min(rope.len_chars());
    let end = (edit.start + edit.removed).min(rope.len_chars());
    rope.remove(start..end);
    rope.insert(start, edit.inserted);
}

/// Splices a server-style `edit` (UTF-16 positions) into `rope`.
pub(crate) fn apply_text_edit(rope: &mut Rope, edit: &TextEdit) {
    let start = position_to_char(rope, edit.range.start);
    let end = position_to_char(rope, edit.range.end).max(start);
    rope.remove(start..end);
    rope.insert(start, &edit.new_text);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(line: u32, character: u32) -> Position {
        Position { line, character }
    }

    fn edit(start: Position, end: Position, new_text: &str) -> TextEdit {
        TextEdit {
            range: Range { start, end },
            new_text: new_text.into(),
        }
    }

    fn applied(text: &str, edit: &TextEdit) -> String {
        let mut rope = Rope::from_str(text);
        apply_text_edit(&mut rope, edit);
        rope.to_string()
    }

    #[test]
    fn applies_a_single_line_replacement() {
        let text = "fn add(a: i32, b: i32) -> i32 { a + b }\n";
        assert_eq!(
            applied(text, &edit(pos(0, 3), pos(0, 6), "sum")),
            "fn sum(a: i32, b: i32) -> i32 { a + b }\n"
        );
    }

    #[test]
    fn applies_an_insertion_at_a_zero_width_range() {
        assert_eq!(
            applied("fn add() {}\n", &edit(pos(0, 9), pos(0, 9), "/* body */")),
            "fn add() /* body */{}\n"
        );
    }

    #[test]
    fn applies_a_multi_line_replacement() {
        assert_eq!(
            applied(
                "line one\nline two\nline three\n",
                &edit(pos(1, 5), pos(2, 4), "TWO")
            ),
            "line one\nline TWO three\n"
        );
    }

    #[test]
    fn resolves_utf16_columns_past_a_multi_byte_character() {
        // 'é' is 2 bytes in UTF-8 but 1 UTF-16 code unit.
        assert_eq!(
            applied("héllo\n", &edit(pos(0, 2), pos(0, 5), "LLO")),
            "héLLO\n"
        );
    }

    #[test]
    fn a_column_past_the_line_stops_before_its_break() {
        assert_eq!(
            applied("ab\r\ncd\n", &edit(pos(0, 99), pos(0, 99), "!")),
            "ab!\r\ncd\n"
        );
        assert_eq!(applied("ab\n", &edit(pos(7, 0), pos(7, 0), "!")), "ab\n!");
    }

    #[test]
    fn positions_count_utf16_code_units() {
        // '😀' is two UTF-16 code units.
        let rope = Rope::from_str("a😀b\nc");
        assert_eq!(char_to_position(&rope, 2), pos(0, 3));
        assert_eq!(char_to_position(&rope, 4), pos(1, 0));
        assert_eq!(position_to_char(&rope, pos(0, 3)), 2);
        // Inside the surrogate pair: after the character.
        assert_eq!(position_to_char(&rope, pos(0, 2)), 2);
    }

    #[test]
    fn a_char_edit_round_trips_through_its_range() {
        let mut rope = Rope::from_str("let x = 1;\nlet y = 2;\n");
        let change = CharEdit {
            start: 8,
            removed: 7,
            inserted: "10;\nlet z = ",
        };
        let (range, text) = lsp_change(&rope, &change);
        assert_eq!(range, Range::new(pos(0, 8), pos(1, 4)));
        let mut by_range = rope.clone();
        apply_text_edit(&mut by_range, &edit(range.start, range.end, &text));
        apply_char_edit(&mut rope, &change);
        assert_eq!(rope, by_range);
        assert_eq!(rope.to_string(), "let x = 10;\nlet z = y = 2;\n");
    }

    #[test]
    fn an_edit_inside_a_crlf_covers_the_whole_line_break() {
        let rope = Rope::from_str("ab\r\ncd");
        let split = CharEdit {
            start: 3,
            removed: 0,
            inserted: "X",
        };
        let (range, text) = lsp_change(&rope, &split);
        assert_eq!(range, Range::new(pos(0, 2), pos(1, 0)));
        assert_eq!(text, "\rX\n");
    }
}
