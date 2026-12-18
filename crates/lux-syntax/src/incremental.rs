//! Incremental highlighting and folding (TODO B-01).
//!
//! After an edit only the lines that can have new colors are queried again:
//! the edited bytes plus the spans whose tree shape changed
//! ([`tree_diff`](crate::tree_diff)) grown to the node around them, each
//! grown over the cached tokens it touches and widened to whole lines. Every other token is shifted by the
//! edit and kept. Fold ranges are recomputed in a separate step, after the
//! tokens are handed over.
//!
//! The result is the token list a full highlight of the same tree would
//! produce; the tests check that against random edit sequences in five
//! grammars.

use std::ops::Range;
use std::time::{Duration, Instant};

use ropey::Rope;
use tree_sitter::{InputEdit, Tree};

use crate::folding::{self, FoldRange};
use crate::{Document, Token, TokenUpdate, markdown, parse_rope_with_timeout, tree_diff};

/// Above this many changed spans after one edit, they are merged into one.
const MAX_SHAPE_SPANS: usize = 32;

/// The highlight tokens and fold ranges of one document, kept current edit
/// by edit. Tokens are sorted by `(start_byte, end_byte)`.
#[derive(Debug, Clone, Default)]
pub struct Highlights {
    tokens: Vec<Token>,
    folds: Vec<FoldRange>,
    /// Set by an edit; [`Self::refresh_folds`] recomputes them.
    folds_stale: bool,
    /// The tree before the last edit, dropped in [`Self::refresh_folds`] so
    /// freeing it does not delay the tokens.
    retired: Option<Tree>,
    /// No token is longer than this, so the tokens that can meet a range
    /// are found by binary search on their starts. An upper bound: edits
    /// that insert inside a token raise it, a fresh highlight resets it.
    longest: usize,
    /// What the last [`Self::full`] or [`Self::apply`] did to the tokens,
    /// for [`Self::update`].
    change: Change,
    /// Sorted, disjoint byte ranges of `ERROR`/`MISSING` nodes in the
    /// current tree. Shifted with each edit so [`tree_diff::changed_spans`]
    /// checks pre-existing error sites without scanning the whole tree via
    /// `Tree::changed_ranges`.
    error_spans: Vec<Range<usize>>,
    /// Optional wall-clock limit for one incremental [`Self::apply`]
    /// (reparse + dirty-range highlight). When exceeded, last-good shifted
    /// colors and folds are kept until a later edit parses within budget
    /// (ADR 0027).
    parse_timeout: Option<Duration>,
    /// Edited byte ranges from timed-out parses, shifted across later edits
    /// so the next parse that finishes re-highlights them too.
    pending_dirty: Vec<Range<usize>>,
}

/// See [`Highlights::update`].
#[derive(Debug, Clone, Default)]
enum Change {
    #[default]
    Whole,
    /// Tokens `removed` of the shifted list were replaced by `inserted`
    /// tokens starting at `removed.start`.
    Splice {
        removed: Range<usize>,
        inserted: usize,
    },
}

impl Highlights {
    /// Parses `rope` from scratch and highlights all of it.
    pub fn full(doc: &mut Document, rope: &Rope) -> Self {
        doc.set_rope(rope);
        let tokens = doc.highlight_rope(rope);
        let error_spans = doc
            .tree()
            .map(|tree| merge(tree_diff::error_spans(tree, None)))
            .unwrap_or_default();
        Self {
            longest: tokens.iter().map(len).max().unwrap_or(0),
            tokens,
            folds: folding::folding_ranges(doc),
            folds_stale: false,
            retired: None,
            change: Change::Whole,
            error_spans,
            parse_timeout: None,
            pending_dirty: Vec::new(),
        }
    }

    /// Sets a wall-clock timeout for incremental [`Self::apply`] calls.
    /// `None` (the default) runs without a timeout.
    pub fn set_parse_timeout(&mut self, timeout: Option<Duration>) {
        self.parse_timeout = timeout;
    }

    #[must_use]
    pub fn parse_timeout(&self) -> Option<Duration> {
        self.parse_timeout
    }

    /// Whether a previous [`Self::apply`] timed out and is holding shifted
    /// last-good colors until a subsequent parse finishes.
    #[must_use]
    pub fn has_pending_reparse(&self) -> bool {
        !self.pending_dirty.is_empty()
    }

    /// What the last [`Self::full`] or [`Self::apply`] changed, for a
    /// [`crate::TokenMirror`]: the whole list after a fresh parse, else the
    /// slice that was re-highlighted.
    #[must_use]
    pub fn update(&self) -> TokenUpdate {
        match &self.change {
            Change::Whole => TokenUpdate::Full(self.tokens.clone()),
            Change::Splice { removed, inserted } => TokenUpdate::Splice {
                removed: removed.clone(),
                tokens: self.tokens[removed.start..removed.start + inserted].to_vec(),
            },
        }
    }

    #[must_use]
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    #[must_use]
    pub fn folds(&self) -> &[FoldRange] {
        &self.folds
    }

    pub(crate) fn is_current(&self) -> bool {
        self.pending_dirty.is_empty()
    }

    /// Whether an edit since the last [`Self::refresh_folds`] may have moved
    /// the folds.
    #[must_use]
    pub fn folds_stale(&self) -> bool {
        self.folds_stale
    }

    /// Applies `edits` to `doc`'s tree (in order, each in the coordinates the
    /// previous one left), reparses `rope`, and re-highlights only the lines
    /// that may have changed. Returns those line-aligned byte ranges. The
    /// folds stay as they were until [`Self::refresh_folds`].
    pub fn apply(
        &mut self,
        doc: &mut Document,
        edits: &[InputEdit],
        rope: &Rope,
    ) -> Vec<Range<usize>> {
        let Some(mut old) = doc.tree.take() else {
            let timeout = self.parse_timeout;
            *self = Self::full(doc, rope);
            self.parse_timeout = timeout;
            return std::iter::once(0..rope.len_bytes()).collect();
        };
        for edit in edits {
            old.edit(edit);
            shift_tokens_from(&mut self.tokens, edit, self.longest);
            shift_ranges(&mut self.error_spans, edit);
            shift_ranges(&mut self.pending_dirty, edit);
            self.longest += edit.new_end_byte.saturating_sub(edit.old_end_byte);
        }
        let deadline = self.parse_timeout.map(|limit| Instant::now() + limit);
        let edited = edited_ranges(edits);
        let Some(new) =
            parse_rope_with_timeout(&mut doc.parser, rope, Some(&old), self.parse_timeout)
        else {
            self.keep_last_good(doc, old, edited);
            return Vec::new();
        };
        let mut ranges = edited.clone();
        ranges.extend(self.pending_dirty.iter().cloned());
        let mut windows = Vec::with_capacity(self.error_spans.len() + ranges.len() + 1);
        let edit_window = ranges.iter().map(|range| range.start).min().unwrap_or(0)
            ..ranges.iter().map(|range| range.end).max().unwrap_or(0);
        windows.push(edit_window);
        windows.extend(self.error_spans.iter().cloned());
        let windows = merge(windows);
        let mut shape = tree_diff::changed_spans(&old, &new, &windows);
        // Finding the node around a span costs as much as the number of
        // siblings on its path, so when error recovery rebuilt many nodes
        // they are covered by one span from the first to the last.
        if shape.len() > MAX_SHAPE_SPANS {
            let start = shape.iter().map(|span| span.start).min().unwrap_or(0);
            let end = shape.iter().map(|span| span.end).max().unwrap_or(0);
            shape = std::iter::once(start..end).collect();
        }
        // A query pattern can capture a node that did not change because a
        // sibling did (`name: (identifier) @function value: (arrow_function)`),
        // so each change of shape covers the node around it in both trees.
        ranges.extend(
            shape
                .iter()
                .map(|span| tree_diff::with_context(&new, &tree_diff::with_context(&old, span))),
        );
        doc.tree = Some(new);
        let dirty = dirty_ranges(doc, self, ranges, rope);
        if !self.rehighlight(doc, rope, &dirty, deadline) {
            self.keep_last_good(doc, old, edited);
            return Vec::new();
        }
        self.pending_dirty.clear();
        self.retired = Some(old);
        self.folds_stale = true;
        self.update_error_spans(doc, &dirty);
        dirty
    }

    /// Preserves the shifted last-good tokens and folds when parsing or
    /// giant-error re-highlighting exceeds [`Self::parse_timeout`].
    fn keep_last_good(&mut self, doc: &mut Document, old: Tree, edited: Vec<Range<usize>>) {
        doc.tree = Some(old);
        self.pending_dirty.extend(edited);
        self.pending_dirty = merge(std::mem::take(&mut self.pending_dirty));
        self.change = Change::Splice {
            removed: 0..0,
            inserted: 0,
        };
    }

    /// Recomputes the fold ranges if an edit left them stale, returning
    /// whether it did. Kept apart from [`Self::apply`] so the worker can hand
    /// over the new colors first: the fold walk visits every multi-line node
    /// (milliseconds on a large file), and an edit inside an error can move
    /// rows far from where the tree's shape changed.
    pub fn refresh_folds(&mut self, doc: &Document) -> bool {
        self.retired = None;
        if !self.folds_stale {
            return false;
        }
        self.folds = folding::folding_ranges(doc);
        self.folds_stale = false;
        true
    }

    /// Replaces every token that meets a `dirty` range with a fresh query
    /// of that range, keeping the list sorted. Returns `false` without
    /// mutating `self.tokens` if `deadline` expires before the queries finish.
    fn rehighlight(
        &mut self,
        doc: &Document,
        rope: &Rope,
        dirty: &[Range<usize>],
        deadline: Option<Instant>,
    ) -> bool {
        if dirty.is_empty() {
            self.change = Change::Splice {
                removed: 0..0,
                inserted: 0,
            };
            return true;
        }
        // `dirty` is sorted and disjoint and a token is contiguous, so a
        // token that met an earlier range also meets the one just before.
        let mut fresh = Vec::new();
        for (index, range) in dirty.iter().enumerate() {
            let previous = index.checked_sub(1).map(|earlier| &dirty[earlier]);
            let Some(queried) = doc.highlight_range_rope_until(rope, range.clone(), deadline)
            else {
                return false;
            };
            fresh.extend(
                queried
                    .into_iter()
                    .filter(|token| meets(token, range))
                    .filter(|token| !previous.is_some_and(|earlier| meets(token, earlier))),
            );
        }
        fresh.sort_by_key(key);
        self.longest = self.longest.max(fresh.iter().map(len).max().unwrap_or(0));

        // Only the tokens between the first and last dirty range can meet
        // one; that slice is rebuilt and spliced back in.
        let first = self.window(&dirty[0]).start;
        let last = self.window(&dirty[dirty.len() - 1]).end;
        let mut fresh = fresh.into_iter().peekable();
        let mut rebuilt = Vec::with_capacity(last - first + fresh.len());
        for kept in &self.tokens[first..last] {
            // Tokens emptied by the edit go here too: shifting keeps them so
            // indices stay stable for the mirror (see `shift_tokens`).
            if kept.start_byte == kept.end_byte || meets_any(kept, dirty) {
                continue;
            }
            while let Some(token) = fresh.next_if(|token| key(token) < key(kept)) {
                rebuilt.push(token);
            }
            rebuilt.push(*kept);
        }
        rebuilt.extend(fresh);
        self.change = Change::Splice {
            removed: first..last,
            inserted: rebuilt.len(),
        };
        self.tokens.splice(first..last, rebuilt);
        true
    }

    /// Updates cached error spans from `dirty` only, never scanning the
    /// untouched parts of the tree.
    fn update_error_spans(&mut self, doc: &Document, dirty: &[Range<usize>]) {
        let Some(tree) = doc.tree() else {
            self.error_spans.clear();
            return;
        };
        if !tree.root_node().has_error() {
            self.error_spans.clear();
            return;
        }
        self.error_spans.retain(|span| {
            !dirty
                .iter()
                .any(|d| span.start <= d.end && span.end >= d.start)
        });
        for range in dirty {
            self.error_spans
                .extend(tree_diff::error_spans(tree, Some(range)));
        }
        self.error_spans = merge(std::mem::take(&mut self.error_spans));
        if self.error_spans.len() > MAX_SHAPE_SPANS {
            let start = self.error_spans.first().map_or(0, |r| r.start);
            let end = self.error_spans.last().map_or(0, |r| r.end);
            self.error_spans = std::iter::once(start..end).collect();
        }
    }

    /// The index range of the tokens that can meet or touch `range`.
    fn window(&self, range: &Range<usize>) -> Range<usize> {
        let from = range.start.saturating_sub(self.longest);
        let start = self.tokens.partition_point(|token| token.start_byte < from);
        let end =
            start + self.tokens[start..].partition_point(|token| token.start_byte <= range.end);
        start..end
    }
}

fn len(token: &Token) -> usize {
    token.end_byte - token.start_byte
}

fn key(token: &Token) -> (usize, usize) {
    (token.start_byte, token.end_byte)
}

fn meets(token: &Token, range: &Range<usize>) -> bool {
    token.start_byte < range.end && token.end_byte > range.start
}

/// Whether `token` meets any of `ranges`, which are sorted and disjoint.
fn meets_any(token: &Token, ranges: &[Range<usize>]) -> bool {
    let first_after = ranges.partition_point(|range| range.end <= token.start_byte);
    ranges
        .get(first_after)
        .is_some_and(|range| meets(token, range))
}

/// Where a token that starts at `pos` starts after `edit`. A start inside
/// removed text moves to the end of the inserted text.
fn map_start(pos: usize, edit: &InputEdit) -> usize {
    if pos >= edit.old_end_byte {
        pos - edit.old_end_byte + edit.new_end_byte
    } else if pos <= edit.start_byte {
        pos
    } else {
        edit.new_end_byte
    }
}

/// Where a token that ends at `pos` ends after `edit`. A token that ends
/// exactly where text is inserted does not grow over it.
fn map_end(pos: usize, edit: &InputEdit) -> usize {
    if pos <= edit.start_byte {
        pos
    } else if pos >= edit.old_end_byte {
        pos - edit.old_end_byte + edit.new_end_byte
    } else {
        edit.new_end_byte
    }
}

/// Moves `tokens` by `edit` so cached colors stay on their text while a
/// reparse is pending. Order is kept, and so is every token: one whose text
/// was deleted becomes empty and stays until a re-highlight of its line
/// drops it, so indices mean the same before and after a shift (the
/// [`crate::TokenMirror`] patches by index).
pub fn shift_tokens(tokens: &mut [Token], edit: &InputEdit) {
    for token in tokens {
        token.start_byte = map_start(token.start_byte, edit);
        token.end_byte = map_end(token.end_byte, edit).max(token.start_byte);
    }
}

/// Like [`shift_tokens`], skipping tokens that end before `edit.start_byte`
/// using the upper bound `longest` on token length.
fn shift_tokens_from(tokens: &mut [Token], edit: &InputEdit, longest: usize) {
    let from = edit.start_byte.saturating_sub(longest);
    let start = tokens.partition_point(|token| token.start_byte < from);
    shift_tokens(&mut tokens[start..], edit);
}

fn shift_ranges(ranges: &mut [Range<usize>], edit: &InputEdit) {
    for range in ranges {
        *range = map_start(range.start, edit).min(map_end(range.start, edit))
            ..map_end(range.end, edit).max(map_start(range.end, edit));
    }
}

/// Each edit's inserted span, carried through the edits after it, in the
/// coordinates of the text after all of them.
fn edited_ranges(edits: &[InputEdit]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::with_capacity(edits.len());
    for edit in edits {
        for range in &mut ranges {
            *range = map_start(range.start, edit).min(map_end(range.start, edit))
                ..map_end(range.end, edit).max(map_start(range.end, edit));
        }
        ranges.push(edit.start_byte..edit.new_end_byte);
    }
    ranges
}

/// The byte ranges, in the new text, whose highlights may differ (the
/// edited spans and the structural changes) each grown over the cached tokens it touches, then widened to
/// whole lines (and for Markdown to the paragraphs on them), sorted and
/// merged.
fn dirty_ranges(
    doc: &Document,
    highlights: &Highlights,
    ranges: Vec<Range<usize>>,
    rope: &Rope,
) -> Vec<Range<usize>> {
    let mut lines: Vec<Range<usize>> = ranges
        .into_iter()
        .map(|range| line_span(rope, &widen_to_tokens(highlights, range)))
        .collect();
    if doc.markdown_inline.is_some()
        && let Some(tree) = doc.tree()
    {
        let paragraphs: Vec<Range<usize>> = lines
            .iter()
            .flat_map(|range| markdown::inline_nodes(tree.root_node(), range))
            .map(|range| line_span(rope, &range))
            .collect();
        lines.extend(paragraphs);
    }
    let hosts: Vec<_> = lines
        .iter()
        .flat_map(|line| crate::injections::hosts(doc, line))
        .map(|host| line_span(rope, &host.byte_range()))
        .collect();
    lines.extend(hosts);
    merge(lines)
}

/// Grows `range` over every cached token that meets or touches it, so a
/// token whose node was resized is replaced whole: a change can be found
/// only in the bytes a node gained (a code block whose closing fence stopped
/// matching), and the old token that ends where they begin must go too.
fn widen_to_tokens(highlights: &Highlights, mut range: Range<usize>) -> Range<usize> {
    for token in &highlights.tokens[highlights.window(&range)] {
        if token.start_byte <= range.end && token.end_byte >= range.start {
            range.start = range.start.min(token.start_byte);
            range.end = range.end.max(token.end_byte);
        }
    }
    range
}

/// `ranges` sorted, with overlapping or touching ones joined.
fn merge(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

/// `range` widened to the start of its first line and past its last line.
fn line_span(rope: &Rope, range: &Range<usize>) -> Range<usize> {
    let len = rope.len_bytes();
    let start = range.start.min(len);
    let end = range.end.min(len).max(start);
    let first = rope.line_to_byte(rope.byte_to_line(start));
    let last_line = rope.byte_to_line(end);
    let past = if last_line + 1 < rope.len_lines() {
        rope.line_to_byte(last_line + 1)
    } else {
        len
    };
    first..past
}

#[cfg(test)]
#[path = "incremental_tests.rs"]
mod tests;
