use ropey::Rope;
use tree_sitter::{InputEdit, Point};

use super::*;
use crate::{LanguageId, TokenMirror, VersionedUpdate};

/// A small deterministic generator, so a failure reproduces.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize
    }

    fn below(&mut self, n: usize) -> usize {
        self.next() % n.max(1)
    }
}

fn point(rope: &Rope, byte: usize) -> Point {
    let row = rope.byte_to_line(byte);
    Point {
        row,
        column: byte - rope.line_to_byte(row),
    }
}

fn char_boundary(rope: &Rope, byte: usize) -> usize {
    rope.char_to_byte(rope.byte_to_char(byte))
}

/// Applies one random insert or delete to `rope`, returning its edit.
fn random_edit(rope: &mut Rope, rng: &mut Lcg, snippets: &[&str]) -> InputEdit {
    let len = rope.len_bytes();
    let at = char_boundary(rope, rng.below(len + 1));
    if len > 0 && rng.below(3) == 0 {
        let end = char_boundary(rope, (at + 1 + rng.below(24)).min(len));
        let end = if end <= at { len } else { end };
        let start_position = point(rope, at);
        let old_end_position = point(rope, end);
        rope.remove(rope.byte_to_char(at)..rope.byte_to_char(end));
        InputEdit {
            start_byte: at,
            old_end_byte: end,
            new_end_byte: at,
            start_position,
            old_end_position,
            new_end_position: start_position,
        }
    } else {
        let text = snippets[rng.below(snippets.len())];
        let start_position = point(rope, at);
        rope.insert(rope.byte_to_char(at), text);
        InputEdit {
            start_byte: at,
            old_end_byte: at,
            new_end_byte: at + text.len(),
            start_position,
            old_end_position: start_position,
            new_end_position: point(rope, at + text.len()),
        }
    }
}

/// How many seeds each language runs: 25 by default, more with
/// `LUX_SYNTAX_FUZZ_SEEDS` (1000 per language passed when this landed).
fn seeds() -> u64 {
    std::env::var("LUX_SYNTAX_FUZZ_SEEDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(25)
}

/// Runs `rounds` random edit batches and checks after each one that the
/// incremental tokens and folds equal a from-scratch highlight.
fn check_matches_full(
    language: LanguageId,
    source: &str,
    snippets: &[&str],
    seed: u64,
    rounds: usize,
) {
    let mut rng = Lcg(seed);
    let mut rope = Rope::from_str(source);
    let mut doc = Document::new(language);
    let mut highlights = Highlights::full(&mut doc, &rope);
    // The UI's copy, fed the worker's updates late and in random bursts.
    let mut mirror = TokenMirror::default();
    let mut in_flight = std::collections::VecDeque::from([VersionedUpdate {
        version: 0,
        update: highlights.update(),
    }]);
    for round in 0..rounds {
        let batch = 1 + rng.below(3);
        let edits: Vec<InputEdit> = (0..batch)
            .map(|_| random_edit(&mut rope, &mut rng, snippets))
            .collect();
        let version = round + 1;
        mirror.edit(version, edits.clone());
        highlights.apply(&mut doc, &edits, &rope);
        in_flight.push_back(VersionedUpdate {
            version,
            update: highlights.update(),
        });
        for _ in 0..rng.below(in_flight.len() + 1) {
            assert!(mirror.apply(in_flight.pop_front().unwrap()));
        }
        if in_flight.is_empty() || round + 1 == rounds {
            for update in in_flight.drain(..) {
                assert!(mirror.apply(update));
            }
            assert_eq!(
                &*mirror,
                highlights.tokens(),
                "{language:?} seed {seed} round {round}: the mirror differs for\n{rope}"
            );
        }
        assert!(highlights.refresh_folds(&doc));

        // Against a full highlight of the same tree: an incremental reparse
        // may recover from errors differently than a parse from scratch,
        // which is tree-sitter's business, not this module's.
        let full_tokens = doc.highlight_rope(&rope);
        let full_folds = crate::folding::folding_ranges(&doc);
        assert_eq!(
            highlights.tokens(),
            full_tokens.as_slice(),
            "{language:?} seed {seed} round {round}: tokens differ for\n{rope}"
        );
        assert_eq!(
            highlights.folds(),
            full_folds.as_slice(),
            "{language:?} seed {seed} round {round}: folds differ for\n{rope}"
        );
    }
}

const RUST: &str = "/// Docs.\nfn one() -> i32 {\n    let s = \"é\";\n    1\n}\n\nstruct Two {\n    a: u8,\n}\n\nimpl Two {\n    fn get(&self) -> u8 { self.a }\n}\n";
const RUST_SNIPPETS: &[&str] = &[
    "a",
    "{",
    "}",
    "\n",
    "/*",
    "*/",
    "\"",
    "'",
    "fn x() {}\n",
    "// c\n",
    "let y = 2;",
    "é",
    " ",
    "r#\"",
    "(",
];

#[test]
fn rust_edits_match_a_full_highlight() {
    for seed in 1..=seeds() {
        check_matches_full(LanguageId::Rust, RUST, RUST_SNIPPETS, seed, 40);
    }
}

const MARKDOWN: &str = "# Title\n\nSome *text* and `code` here\nwith a [link](x).\n\n- item **bold**\n- two\n\n```rust\nfn x() {}\n```\n";
const MARKDOWN_SNIPPETS: &[&str] = &[
    "*", "**", "`", "\n", "\n\n", "# ", "[", "](u)", "a", "```\n", "- ", "_",
];

#[test]
fn markdown_edits_match_a_full_highlight() {
    for seed in 1..=seeds() {
        check_matches_full(LanguageId::Markdown, MARKDOWN, MARKDOWN_SNIPPETS, seed, 40);
    }
}

const PYTHON: &str = "def f(x):\n    \"\"\"Doc.\"\"\"\n    return x + 1\n\nclass A:\n    y = 'z'\n";
const PYTHON_SNIPPETS: &[&str] = &[
    "\"\"\"",
    "'",
    "\n",
    "    ",
    "def g():\n    pass\n",
    "#",
    "a",
    ":",
    "(",
];

#[test]
fn python_edits_match_a_full_highlight() {
    for seed in 1..=seeds() {
        check_matches_full(LanguageId::Python, PYTHON, PYTHON_SNIPPETS, seed, 40);
    }
}

#[test]
fn typing_inside_a_literal_only_requeries_that_line() {
    let source = "fn a() {\n    let x = 1;\n}\nfn b() {\n    let y = 2;\n}\n";
    let mut rope = Rope::from_str(source);
    let mut doc = Document::new(LanguageId::Rust);
    let mut highlights = Highlights::full(&mut doc, &rope);
    let at = source.find('1').unwrap() + 1;
    let start = point(&rope, at);
    rope.insert(rope.byte_to_char(at), "0");
    let edit = InputEdit {
        start_byte: at,
        old_end_byte: at,
        new_end_byte: at + 1,
        start_position: start,
        old_end_position: start,
        new_end_position: Point {
            row: start.row,
            column: start.column + 1,
        },
    };
    let dirty = highlights.apply(&mut doc, &[edit], &rope);
    let line = rope.line_to_byte(1)..rope.line_to_byte(2);
    assert_eq!(dirty, vec![line]);
}

#[test]
fn a_token_that_ends_where_text_is_inserted_does_not_grow() {
    let mut tokens = vec![Token {
        start_byte: 0,
        end_byte: 2,
        kind: "keyword",
    }];
    let at = Point { row: 0, column: 2 };
    shift_tokens(
        &mut tokens,
        &InputEdit {
            start_byte: 2,
            old_end_byte: 2,
            new_end_byte: 3,
            start_position: at,
            old_end_position: at,
            new_end_position: Point { row: 0, column: 3 },
        },
    );
    assert_eq!(tokens[0].end_byte, 2);
}

const JAVASCRIPT: &str = "// c\nfunction f(a) {\n  const s = `x ${a}`;\n  return [1, 2];\n}\nclass B { m() { return /re/g; } }\n";
const JAVASCRIPT_SNIPPETS: &[&str] = &[
    "`", "${", "}", "{", "/*", "*/", "\n", "'", "\"", "x", "=>", "/", "(",
];

#[test]
fn javascript_edits_match_a_full_highlight() {
    for seed in 1..=seeds() {
        check_matches_full(
            LanguageId::JavaScript,
            JAVASCRIPT,
            JAVASCRIPT_SNIPPETS,
            seed,
            40,
        );
    }
}

const HTML: &str = "<!doctype html>\n<html>\n<head><style>a { color: red; }</style></head>\n<body class=\"x\">\n<!-- c -->\n<p>Hi <b>there</b></p>\n<script>let a = 1;</script>\n</body>\n</html>\n";
const HTML_SNIPPETS: &[&str] = &[
    "<",
    ">",
    "</p>",
    "<!--",
    "-->",
    "\"",
    "=",
    "\n",
    "<script>",
    "</script>",
    "a",
];

#[test]
fn html_edits_match_a_full_highlight() {
    for seed in 1..=seeds() {
        check_matches_full(LanguageId::Html, HTML, HTML_SNIPPETS, seed, 40);
    }
}

/// Random edits kept only when the file still parses without errors, so
/// the walk that skips tree-sitter's whole-tree scan is the one checked.
fn check_error_free_edits(
    language: LanguageId,
    source: &str,
    snippets: &[&str],
    seed: u64,
    rounds: usize,
) {
    let mut rng = Lcg(seed);
    let mut rope = Rope::from_str(source);
    let mut doc = Document::new(language);
    let mut highlights = Highlights::full(&mut doc, &rope);
    let mut probe = Document::new(language);
    for round in 0..rounds {
        let edit = (0..200).find_map(|_| {
            let mut candidate = rope.clone();
            let edit = random_edit(&mut candidate, &mut rng, snippets);
            probe.set_rope(&candidate);
            let clean = probe
                .tree()
                .is_some_and(|tree| !tree.root_node().has_error());
            clean.then_some((candidate, edit))
        });
        let Some((next, edit)) = edit else {
            continue;
        };
        rope = next;
        highlights.apply(&mut doc, &[edit], &rope);
        if doc.tree().is_some_and(|tree| tree.root_node().has_error()) {
            continue;
        }
        assert!(highlights.refresh_folds(&doc));
        assert_eq!(
            highlights.tokens(),
            doc.highlight_rope(&rope).as_slice(),
            "{language:?} seed {seed} round {round}: tokens differ for\n{rope}"
        );
    }
}

#[test]
fn error_free_rust_edits_match_a_full_highlight() {
    let snippets = &[
        "a",
        "1",
        " ",
        "\n",
        "fn y() {}\n",
        "// c\n",
        "let z = 3;\n",
        "_",
    ];
    for seed in 1..=seeds() {
        check_error_free_edits(LanguageId::Rust, RUST, snippets, seed, 30);
    }
}

#[test]
fn error_free_python_edits_match_a_full_highlight() {
    let snippets = &[
        "a",
        "1",
        " ",
        "\n",
        "    ",
        "def h():\n    pass\n",
        "# c\n",
        "x = 2\n",
    ];
    for seed in 1..=seeds() {
        check_error_free_edits(LanguageId::Python, PYTHON, snippets, seed, 30);
    }
}

/// An error early in a long flat file makes tree-sitter nest the rest of
/// the file thousands of levels deep and rebuild every item after it: the
/// shape walk once recursed through that nesting (stack overflow), the
/// fold walk paid for `TreeCursor::depth` at every node, and each changed
/// item paid for a walk over its siblings.
#[test]
fn an_error_early_in_a_long_flat_file_stays_linear() {
    let text = "fn value() -> usize { compute(42) }\n".repeat(20_000);
    let mut rope = Rope::from_str(&text);
    let mut doc = Document::new(LanguageId::Rust);
    let mut highlights = Highlights::full(&mut doc, &rope);
    let at = rope.line_to_char(100);
    for (offset, piece) in ["y", "x"].iter().enumerate() {
        let start_byte = rope.char_to_byte(at + offset);
        rope.insert(at + offset, piece);
        let start = Point {
            row: 100,
            column: offset,
        };
        let edit = InputEdit {
            start_byte,
            old_end_byte: start_byte,
            new_end_byte: start_byte + 1,
            start_position: start,
            old_end_position: start,
            new_end_position: Point {
                row: 100,
                column: offset + 1,
            },
        };
        highlights.apply(&mut doc, &[edit], &rope);
        highlights.refresh_folds(&doc);
        assert_eq!(highlights.tokens(), doc.highlight_rope(&rope).as_slice());
        assert_eq!(highlights.folds(), folding::folding_ranges(&doc).as_slice());
    }
}

fn insert_at(rope: &mut Rope, byte: usize, text: &str) -> InputEdit {
    let start_position = point(rope, byte);
    rope.insert(rope.byte_to_char(byte), text);
    let new_end_byte = byte + text.len();
    InputEdit {
        start_byte: byte,
        old_end_byte: byte,
        new_end_byte,
        start_position,
        old_end_position: start_position,
        new_end_position: point(rope, new_end_byte),
    }
}

fn delete_range(rope: &mut Rope, start_byte: usize, end_byte: usize) -> InputEdit {
    let start_position = point(rope, start_byte);
    let old_end_position = point(rope, end_byte);
    rope.remove(rope.byte_to_char(start_byte)..rope.byte_to_char(end_byte));
    InputEdit {
        start_byte,
        old_end_byte: end_byte,
        new_end_byte: start_byte,
        start_position,
        old_end_position,
        new_end_position: start_position,
    }
}

/// An edit far away from a pre-existing syntax error must still keep tokens
/// and folds identical to a full highlight, and clearing that error later
/// must clear the cached error anchors too.
#[test]
fn distant_preexisting_error_stays_exact_across_edits() {
    let text = "fn f() -> i32 {\n    let x = 1;\n    x + 1\n}\n".repeat(400);
    let mut rope = Rope::from_str(&text);
    let mut doc = Document::new(LanguageId::Rust);
    let mut highlights = Highlights::full(&mut doc, &rope);

    // Introduce a syntax error near the top (line 1).
    let err_pos = rope.line_to_byte(1) + 12;
    let e1 = insert_at(&mut rope, err_pos, "(");
    highlights.apply(&mut doc, &[e1], &rope);
    highlights.refresh_folds(&doc);
    assert_eq!(highlights.tokens(), doc.highlight_rope(&rope).as_slice());
    assert_eq!(highlights.folds(), folding::folding_ranges(&doc).as_slice());

    // Edit far away near the bottom while the top error still exists.
    let far_pos = rope.line_to_byte(1_401) + 12;
    let e2 = insert_at(&mut rope, far_pos, "0");
    highlights.apply(&mut doc, &[e2], &rope);
    highlights.refresh_folds(&doc);
    assert_eq!(highlights.tokens(), doc.highlight_rope(&rope).as_slice());
    assert_eq!(highlights.folds(), folding::folding_ranges(&doc).as_slice());

    // Fix the top error and verify exact parity again.
    let e3 = delete_range(&mut rope, err_pos, err_pos + 1);
    highlights.apply(&mut doc, &[e3], &rope);
    highlights.refresh_folds(&doc);
    assert_eq!(highlights.tokens(), doc.highlight_rope(&rope).as_slice());
    assert_eq!(highlights.folds(), folding::folding_ranges(&doc).as_slice());
}

/// When an incremental parse exceeds `parse_timeout`, shifted last-good
/// colors and folds are preserved (never cleared), `TokenMirror` stays in
/// sync, and the next edit that parses within budget converges to exact
/// full-highlight parity.
#[test]
fn parse_timeout_keeps_last_good_colors_and_converges_on_recovery() {
    let text = "fn f() -> i32 {\n    let x = 1;\n    x + 1\n}\n".repeat(100);
    let mut rope = Rope::from_str(&text);
    let mut doc = Document::new(LanguageId::Rust);
    let mut highlights = Highlights::full(&mut doc, &rope);
    let mut mirror = TokenMirror::default();
    assert!(mirror.apply(VersionedUpdate {
        version: 0,
        update: highlights.update(),
    }));

    let mut expected_shifted = highlights.tokens().to_vec();
    let expected_folds = highlights.folds().to_vec();
    assert!(!expected_shifted.is_empty());
    assert!(!expected_folds.is_empty());

    // Force timeout on a giant-comment opener (`/*`) near the top.
    highlights.set_parse_timeout(Some(std::time::Duration::ZERO));
    let at = rope.line_to_byte(1) + 4;
    let open = insert_at(&mut rope, at, "/* ");
    shift_tokens(&mut expected_shifted, &open);
    mirror.edit(1, vec![open]);
    let dirty = highlights.apply(&mut doc, &[open], &rope);

    assert!(dirty.is_empty());
    assert!(highlights.has_pending_reparse());
    assert_eq!(highlights.tokens(), expected_shifted.as_slice());
    assert_eq!(highlights.folds(), expected_folds.as_slice());
    assert!(mirror.apply(VersionedUpdate {
        version: 1,
        update: highlights.update(),
    }));
    assert_eq!(&*mirror, expected_shifted.as_slice());

    // Now close the comment with an unbounded timeout: must converge to exact
    // full highlight and folds, with mirror matching.
    highlights.set_parse_timeout(None);
    let close = insert_at(&mut rope, at + 3, "*/ ");
    mirror.edit(2, vec![close]);
    highlights.apply(&mut doc, &[close], &rope);
    assert!(!highlights.has_pending_reparse());
    assert!(mirror.apply(VersionedUpdate {
        version: 2,
        update: highlights.update(),
    }));
    highlights.refresh_folds(&doc);

    let full_tokens = doc.highlight_rope(&rope);
    let full_folds = folding::folding_ranges(&doc);
    assert_eq!(highlights.tokens(), full_tokens.as_slice());
    assert_eq!(&*mirror, full_tokens.as_slice());
    assert_eq!(highlights.folds(), full_folds.as_slice());
}
