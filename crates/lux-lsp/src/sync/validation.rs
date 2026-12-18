//! Validate against the original snapshot. A malformed server edit must
//! never be clamped to a different character or cross another edit.
use super::{Rope, TextEdit, text};

pub(super) fn valid_ranges(rope: &Rope, descending: &[TextEdit]) -> bool {
    let mut next = None;
    for edit in descending {
        let range = edit.range;
        if range.start > range.end || next.is_some_and(|limit| range.end > limit) {
            return false;
        }
        for pos in [range.start, range.end] {
            if text::char_to_position(rope, text::position_to_char(rope, pos)) != pos {
                return false;
            }
        }
        next = Some(range.start);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_lsp::lsp_types::{Position, Range};

    fn edit(a: u32, b: u32) -> TextEdit {
        TextEdit {
            range: Range::new(Position::new(0, a), Position::new(0, b)),
            new_text: String::new(),
        }
    }

    #[test]
    fn reject_overlap_inversion_surrogate_and_past_crlf() {
        let text = Rope::from_str("a😀b\r\nnext");
        assert!(valid_ranges(&text, &[edit(3, 4), edit(1, 3), edit(0, 1)]));
        assert!(!valid_ranges(&text, &[edit(3, 4), edit(1, 4)]));
        for bad in [edit(4, 3), edit(2, 3), edit(4, 5)] {
            assert!(!valid_ranges(&text, &[bad]));
        }
    }
}
