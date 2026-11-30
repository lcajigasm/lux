//! Regex search over the buffer's rope, chunk by chunk, so a search never
//! copies the document into one string first (ADR 0021).

use std::ops::Range;

use regex_cursor::Input;
use regex_cursor::engines::meta::Regex;
use ropey::Rope;

/// Compiles `pattern` with the same syntax and defaults as `regex::Regex`;
/// the error is the message to show.
pub(crate) fn compile(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|error| error.to_string())
}

/// The byte ranges of every non-overlapping match of `regex` in `rope`
/// that starts at or after byte `from`, in document order. Text before
/// `from` still counts as context for `\b` and `^`.
pub(crate) fn matches<'a>(
    regex: &'a Regex,
    rope: &'a Rope,
    from: usize,
) -> impl Iterator<Item = Range<usize>> + 'a {
    let input = Input::new(rope).range(from.min(rope.len_bytes())..);
    regex.find_iter(input).map(|found| found.range())
}

/// A regex that matches `literal` exactly.
pub(crate) fn literal(literal: &str) -> Regex {
    compile(&regex::escape(literal)).expect("an escaped literal is a valid pattern")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(pattern: &str, text: &str, from: usize) -> Vec<Range<usize>> {
        let rope = Rope::from_str(text);
        let regex = compile(pattern).unwrap();
        matches(&regex, &rope, from).collect()
    }

    #[test]
    fn matches_agree_with_the_regex_crate_across_chunk_boundaries() {
        // Long enough for ropey to split it into many chunks.
        let text = "fóo bar foo\n".repeat(2000) + "end foo";
        let rope = Rope::from_str(&text);
        assert!(rope.chunks().count() > 10);
        for pattern in [
            r"foo",
            r"(?i)FOO",
            r"\bbar\b",
            r"o\nf",
            r"(?m)^f.o$",
            r"ó+",
            r"\w+$",
        ] {
            let expected: Vec<Range<usize>> = regex::Regex::new(pattern)
                .unwrap()
                .find_iter(&text)
                .map(|m| m.range())
                .collect();
            let regex = compile(pattern).unwrap();
            assert_eq!(
                matches(&regex, &rope, 0).collect::<Vec<_>>(),
                expected,
                "{pattern}"
            );
        }
    }

    #[test]
    fn from_skips_earlier_matches_but_keeps_their_context() {
        assert_eq!(found("foo", "foo foo foo", 1), vec![4..7, 8..11]);
        // `bar` at 4 is not a whole word: the `x` before `from` still counts.
        assert_eq!(found(r"\bbar\b", "xbar bar", 1), vec![5..8]);
    }

    #[test]
    fn literals_are_escaped() {
        let rope = Rope::from_str("a.b axb a.b");
        let regex = literal("a.b");
        assert_eq!(
            matches(&regex, &rope, 0).collect::<Vec<_>>(),
            vec![0..3, 8..11]
        );
    }
}
