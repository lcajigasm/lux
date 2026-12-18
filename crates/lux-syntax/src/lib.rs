//! Tree-sitter based incremental syntax highlighting.
//!
//! Grammars are vendored and compiled directly into this crate's binary
//! output (see `docs/adr/0008-tree-sitter-grammars-compiled-in.md`) rather
//! than pulled in as independently-versioned crates, to avoid tree-sitter
//! upstream issue #3095 (ABI/version drift between the core crate and
//! grammar crates).

use std::borrow::Cow;
use std::ops::{ControlFlow, Range};
use std::time::{Duration, Instant};
use tree_sitter::{
    ParseOptions, Parser, Query, QueryCursor, QueryCursorOptions, StreamingIterator, Tree,
};

pub mod brackets;
pub mod folding;
pub mod html_preview;
pub mod incremental;
pub mod indent_rules;
pub mod injections;
mod intern;
pub mod language;
mod markdown;
mod mirror;
mod structure;
pub mod symbols;
pub use structure::Structure;
pub mod theme;
mod tree_diff;
mod worker;

pub use html_preview::preview_html;
pub use incremental::{Highlights, shift_tokens};
pub use language::LanguageId;
pub use markdown::{PreviewBlock, PreviewSpan, preview_document};
pub use mirror::{TokenMirror, TokenUpdate, VersionedUpdate};
pub use symbols::{
    DocumentSymbol, SymbolKind, document_symbols, extract_fallback_symbols,
    extract_symbols_from_source,
};
pub use tree_sitter::{InputEdit, Point};
pub use worker::{BackgroundHighlighter, DEFAULT_INCREMENTAL_PARSE_TIMEOUT, HighlightResult, Job};

/// One highlighted span: a byte range plus the highlight query capture name
/// that matched it (e.g. `"keyword"`, `"function"`, `"string"`).
///
/// `kind` is interned: every token of one capture shares one `&'static str`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: &'static str,
}

/// An incrementally-parsed document: owns the parser, the last parse tree
/// (so an edit only reparses the changed range instead of the whole file —
/// `Parser::parse` reuses the unchanged subtrees of the old tree), and the
/// compiled highlight query. The query is compiled once here, not on every
/// `highlight`/`highlight_range` call: `Query::new` parses and validates
/// the language's entire `highlights.scm` pattern set (hundreds of lines),
/// which measured as the dominant cost in `highlight_range`'s benchmark —
/// recompiling it per keystroke would undo most of the benefit of scoping
/// the query to the visible range in the first place.
pub struct Document {
    language: LanguageId,
    parser: Parser,
    tree: Option<Tree>,
    highlight_query: Query,
    query_cursor: std::cell::RefCell<QueryCursor>,
    capture_kinds: Vec<&'static str>,
    injections: injections::Cache,
    markdown_inline: Option<std::cell::RefCell<markdown::InlineHighlighter>>,
}

impl Document {
    #[must_use]
    pub fn new(language: LanguageId) -> Self {
        let mut parser = Parser::new();
        parser
            .set_language(&language.ts_language())
            .unwrap_or_else(|err| {
                panic!("{} grammar ABI: {err}", language.name());
            });
        let highlight_query = Query::new(&language.ts_language(), language.highlights_query())
            .unwrap_or_else(|err| {
                panic!("{} highlights.scm: {err}", language.name());
            });
        Self {
            injections: injections::Cache::default(),
            markdown_inline: markdown::inline_for(language),
            capture_kinds: intern::capture_kinds(&highlight_query),
            language,
            parser,
            tree: None,
            highlight_query,
            query_cursor: std::cell::RefCell::new(QueryCursor::new()),
        }
    }

    /// Parses `source` from scratch, discarding any previous tree.
    pub fn set_text(&mut self, source: &str) {
        self.tree = self.parser.parse(source, None);
    }

    /// Parses from a `ropey::Rope` using chunk-based streaming without materializing
    /// full text copies.
    pub fn set_rope(&mut self, rope: &ropey::Rope) {
        self.tree = parse_rope(&mut self.parser, rope, None);
    }

    /// Applies `edit` to the previous tree, then reparses `new_source`.
    /// Tree-sitter reuses the subtrees outside the edited range, so this is
    /// a range-local reparse, not a full-file one.
    pub fn edit(&mut self, edit: &InputEdit, new_source: &str) {
        if let Some(tree) = self.tree.as_mut() {
            tree.edit(edit);
        }
        self.tree = self.parser.parse(new_source, self.tree.as_ref());
    }

    /// Applies `edit` to the previous tree, then reparses `rope` incrementally
    /// using chunk-based streaming without materializing full text copies.
    pub fn edit_rope(&mut self, edit: &InputEdit, rope: &ropey::Rope) {
        if let Some(tree) = self.tree.as_mut() {
            tree.edit(edit);
        }
        self.tree = parse_rope(&mut self.parser, rope, self.tree.as_ref());
    }

    /// Applies multiple `edits` to the previous tree in sequence, then reparses `rope`
    /// incrementally using chunk-based streaming.
    pub fn edit_rope_batch(&mut self, edits: &[InputEdit], rope: &ropey::Rope) {
        if let Some(tree) = self.tree.as_mut() {
            for edit in edits {
                tree.edit(edit);
            }
        }
        self.tree = parse_rope(&mut self.parser, rope, self.tree.as_ref());
    }

    /// Runs this document's language's highlight query over the current
    /// tree, returning every capture as a token ordered by position.
    #[must_use]
    pub fn highlight(&self, source: &str) -> Vec<Token> {
        self.highlight_range(source, 0..source.len())
    }

    /// Scans the entire tree with highlight queries over `rope` chunks.
    #[must_use]
    pub fn highlight_rope(&self, rope: &ropey::Rope) -> Vec<Token> {
        self.highlight_range_rope(rope, 0..rope.len_bytes())
    }

    /// Like [`Self::highlight`], scoped to `byte_range`.
    #[must_use]
    pub fn highlight_range(&self, source: &str, byte_range: Range<usize>) -> Vec<Token> {
        let Some(tree) = self.tree.as_ref() else {
            return Vec::new();
        };
        let mut cursor = QueryCursor::new();
        cursor.set_byte_range(byte_range.clone());
        let mut tokens = Vec::new();
        let mut captures =
            cursor.captures(&self.highlight_query, tree.root_node(), source.as_bytes());
        while let Some((mat, index)) = captures.next() {
            let capture = mat.captures[*index];
            if capture.node.end_byte() <= capture.node.start_byte() {
                continue;
            }
            tokens.push(Token {
                start_byte: capture.node.start_byte(),
                end_byte: capture.node.end_byte(),
                kind: self.capture_kinds[capture.index as usize],
            });
        }
        let _ = self.inject(
            &byte_range,
            |span| Cow::Borrowed(source.get(span).unwrap_or_default()),
            &mut tokens,
            None,
        );
        if let Some(inline) = &self.markdown_inline {
            let mut text =
                |range: Range<usize>| Cow::Borrowed(source.get(range).unwrap_or_default());
            markdown::append_inline_tokens(
                inline,
                tree.root_node(),
                byte_range,
                &mut text,
                &mut tokens,
            );
        }
        tokens.sort_by_key(|t| (t.start_byte, t.end_byte));
        tokens
    }

    /// Scoped highlight over `rope` chunks without intermediate string allocations.
    #[must_use]
    pub fn highlight_range_rope(&self, rope: &ropey::Rope, byte_range: Range<usize>) -> Vec<Token> {
        self.highlight_range_rope_until(rope, byte_range, None)
            .unwrap_or_default()
    }

    /// Like [`Self::highlight_range_rope`], aborting and returning `None` if
    /// `deadline` expires before the query finishes.
    pub(crate) fn highlight_range_rope_until(
        &self,
        rope: &ropey::Rope,
        byte_range: Range<usize>,
        deadline: Option<Instant>,
    ) -> Option<Vec<Token>> {
        let Some(tree) = self.tree.as_ref() else {
            return Some(Vec::new());
        };
        let mut cursor = self.query_cursor.borrow_mut();
        cursor.set_byte_range(byte_range.clone());
        let mut tokens = Vec::new();
        let mut text_provider = |node: tree_sitter::Node<'_>| {
            let range = node.byte_range();
            let start = range.start.min(rope.len_bytes());
            let end = range.end.min(rope.len_bytes());
            let slice_range = if start <= end {
                start..end
            } else {
                start..start
            };
            rope.byte_slice(slice_range).chunks()
        };
        if let Some(limit) = deadline {
            let mut timed_out = false;
            let mut ticks = 0u32;
            let mut progress = |_: &tree_sitter::QueryCursorState| {
                ticks = ticks.wrapping_add(1);
                if ticks & 31 == 0 && Instant::now() >= limit {
                    timed_out = true;
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            };
            let options = QueryCursorOptions::new().progress_callback(&mut progress);
            let mut captures = cursor.captures_with_options(
                &self.highlight_query,
                tree.root_node(),
                &mut text_provider,
                options,
            );
            while let Some((mat, index)) = captures.next() {
                let capture = mat.captures[*index];
                if capture.node.end_byte() <= capture.node.start_byte() {
                    continue;
                }
                tokens.push(Token {
                    start_byte: capture.node.start_byte(),
                    end_byte: capture.node.end_byte(),
                    kind: self.capture_kinds[capture.index as usize],
                });
            }
            drop(captures);
            if timed_out {
                return None;
            }
        } else {
            let mut captures =
                cursor.captures(&self.highlight_query, tree.root_node(), &mut text_provider);
            while let Some((mat, index)) = captures.next() {
                let capture = mat.captures[*index];
                if capture.node.end_byte() <= capture.node.start_byte() {
                    continue;
                }
                tokens.push(Token {
                    start_byte: capture.node.start_byte(),
                    end_byte: capture.node.end_byte(),
                    kind: self.capture_kinds[capture.index as usize],
                });
            }
        }
        self.inject(
            &byte_range,
            |span| Cow::Owned(rope.byte_slice(span).to_string()),
            &mut tokens,
            deadline,
        )?;
        if let Some(inline) = &self.markdown_inline {
            let mut text = |range: Range<usize>| {
                let end = range.end.min(rope.len_bytes());
                let start = range.start.min(end);
                Cow::Owned(rope.byte_slice(start..end).to_string())
            };
            markdown::append_inline_tokens(
                inline,
                tree.root_node(),
                byte_range,
                &mut text,
                &mut tokens,
            );
        }
        tokens.sort_by_key(|t| (t.start_byte, t.end_byte));
        Some(tokens)
    }

    /// The current parse tree, for modules (`brackets`, `folding`,
    /// `indent_rules`) that walk its structure directly instead of going
    /// through a highlight query. `None` before the first [`Self::set_text`].
    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    /// This document's language, for modules that need per-grammar
    /// configuration (`indent_rules`).
    pub fn language(&self) -> LanguageId {
        self.language
    }
}

/// Parses `rope` by streaming its chunks, reusing `old`'s unchanged subtrees.
pub(crate) fn parse_rope(
    parser: &mut Parser,
    rope: &ropey::Rope,
    old: Option<&Tree>,
) -> Option<Tree> {
    parse_rope_with_timeout(parser, rope, old, None)
}

/// Like [`parse_rope`], aborting and returning `None` if `timeout` elapses
/// before tree-sitter finishes (used to bound giant-`ERROR` recovery while
/// keeping last-good colors; see ADR 0027).
pub(crate) fn parse_rope_with_timeout(
    parser: &mut Parser,
    rope: &ropey::Rope,
    old: Option<&Tree>,
    timeout: Option<Duration>,
) -> Option<Tree> {
    let mut read = |offset: usize, _| {
        if offset >= rope.len_bytes() {
            return &[] as &[u8];
        }
        let (chunk, chunk_start, _, _) = rope.chunk_at_byte(offset);
        &chunk.as_bytes()[offset - chunk_start..]
    };
    let Some(limit) = timeout else {
        return parser.parse_with_options(&mut read, old, None);
    };
    if limit.is_zero() {
        return None;
    }
    let deadline = Instant::now() + limit;
    let mut ticks = 0u32;
    let mut progress = |_: &tree_sitter::ParseState| {
        ticks = ticks.wrapping_add(1);
        if ticks & 31 == 0 && Instant::now() >= deadline {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut progress);
    parser.parse_with_options(&mut read, old, Some(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_delegates_to_highlight_range_over_the_whole_source() {
        let source = "fn main() {\n    let x = 1;\n}\n";
        let mut doc = Document::new(LanguageId::Rust);
        doc.set_text(source);
        assert_eq!(
            doc.highlight(source),
            doc.highlight_range(source, 0..source.len())
        );
    }

    #[test]
    fn highlight_range_excludes_tokens_outside_the_range() {
        let source = "fn one() {}\nfn two() {}\nfn three() {}\n";
        let mut doc = Document::new(LanguageId::Rust);
        doc.set_text(source);

        let full = doc.highlight(source);
        assert!(
            full.len() > 3,
            "expected multiple tokens across 3 functions"
        );

        // Scope to just the second line ("fn two() {}").
        let second_line_start = source.find("fn two").unwrap();
        let second_line_end = source.find("fn three").unwrap();
        let scoped = doc.highlight_range(source, second_line_start..second_line_end);

        assert!(!scoped.is_empty());
        assert!(scoped.len() < full.len());
        for token in &scoped {
            assert!(token.start_byte >= second_line_start);
            assert!(token.end_byte <= second_line_end);
        }
    }

    #[test]
    fn highlight_range_on_a_never_parsed_document_is_empty() {
        let doc = Document::new(LanguageId::Rust);
        assert_eq!(doc.highlight_range("fn f() {}", 0..9), Vec::new());
    }

    #[test]
    fn rope_based_parsing_matches_str_parsing() {
        let source = "fn add(a: i32, b: i32) -> i32 { a + b }";
        let rope = ropey::Rope::from_str(source);
        let mut doc = Document::new(LanguageId::Rust);
        doc.set_rope(&rope);

        let tokens_rope = doc.highlight_rope(&rope);
        let mut doc_str = Document::new(LanguageId::Rust);
        doc_str.set_text(source);
        let tokens_str = doc_str.highlight(source);

        assert_eq!(tokens_rope, tokens_str);
    }

    #[test]
    fn background_highlighter_processes_rope_jobs_and_waker() {
        // The worker queues the result and then wakes. `recv` can return
        // before that wake runs, so the test waits on the waker's own signal.
        let (woke_tx, woke_rx) = crossbeam_channel::bounded::<()>(1);
        let highlighter = BackgroundHighlighter::spawn(
            LanguageId::Rust,
            Some(std::sync::Arc::new(move || {
                let _ = woke_tx.try_send(());
            })),
        );

        let source = "fn test() { let val = 123; }";
        let rope = ropey::Rope::from_str(source);
        assert!(highlighter.submit(Job::SetRope { rope, version: 1 }));

        let result = highlighter.recv().expect("should receive parse result");
        assert_eq!(result.version, 1);
        assert!(matches!(
            result.updates.as_slice(),
            [VersionedUpdate { version: 1, update: TokenUpdate::Full(tokens) }] if !tokens.is_empty()
        ));
        assert!(
            result.fold_ranges.is_some(),
            "a fresh parse sends its folds too"
        );
        woke_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .expect("waker should run after the result is queued");
    }
}
