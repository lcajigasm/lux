//! Where two parses of one document differ in shape, found by walking only
//! the part of each tree around the edit (TODO B-01).
//!
//! An incremental reparse reuses untouched subtrees of the old tree as is,
//! so a child with the same id in both trees is the same subtree with the
//! same text and nothing inside it needs looking at. At each level the walk
//! starts at the first child that reaches the edit, backs up over the
//! children just before it that were rebuilt (error recovery can redo
//! those), and goes forward, pairing old and new children by position:
//!
//! - same id: identical; past the edit this means the trees agree again
//!   and the walk stops;
//! - same start and kind with children: the walk goes inside;
//! - tokens with the same kind and bytes: equal (the reparse re-lexes the
//!   tokens next to an edit even when they come out the same, and a change
//!   of text alone is inside the edit, which the caller re-highlights);
//! - anything else: both spans are reported and the one that ends first is
//!   left behind, until the two sides line up again.
//!
//! `Tree::changed_ranges` answers the same question by scanning every
//! top-level node; that took about 1 ms after one keystroke in the 20k-line
//! benchmark file, where this walk follows the edited path only.

use std::ops::Range;

use tree_sitter::{Node, Tree, TreeCursor};

/// The byte ranges, in the new tree's coordinates, whose structure differs
/// between `old` (already edited to the new coordinates) and `new`.
/// `windows` must be sorted, disjoint, and non-empty: typically the edited
/// span plus any error spans from `old`, so error recovery at a distant
/// pre-existing error is found without scanning the whole tree.
pub(crate) fn changed_spans(old: &Tree, new: &Tree, windows: &[Range<usize>]) -> Vec<Range<usize>> {
    if windows.is_empty() {
        return Vec::new();
    }
    let mut spans = Vec::new();
    // A worklist, not recursion: error recovery can nest nodes deeper than
    // a thread's stack allows.
    let mut pending = vec![(old.root_node(), new.root_node(), 0usize)];
    while let Some((old, new, hint)) = pending.pop() {
        compare(old, new, windows, hint, &mut spans, &mut pending);
    }
    spans
}

/// Byte ranges of `ERROR` and `MISSING` nodes in `tree`, optionally scoped
/// to `within`. Subtrees with `!node.has_error()` are skipped in O(1), so
/// an error-free tree returns immediately and a scoped scan after an edit
/// touches only the dirty slice.
pub(crate) fn error_spans(tree: &Tree, within: Option<&Range<usize>>) -> Vec<Range<usize>> {
    let root = tree.root_node();
    if !root.has_error() {
        return Vec::new();
    }
    let mut spans = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if !node.has_error() {
            continue;
        }
        if let Some(range) = within
            && (node.end_byte() < range.start || node.start_byte() > range.end)
        {
            continue;
        }
        if node.is_error() || node.is_missing() {
            spans.push(node.byte_range());
            continue;
        }
        let mut cursor = node.walk();
        let started = match within {
            Some(range) => cursor
                .goto_first_child_for_byte(range.start.saturating_sub(1))
                .is_some(),
            None => cursor.goto_first_child(),
        };
        if !started {
            continue;
        }
        loop {
            let child = cursor.node();
            if let Some(range) = within
                && child.start_byte() > range.end
            {
                break;
            }
            if child.has_error() {
                pending.push(child);
            }
            if !cursor.goto_next_sibling() {
                break;
            }
        }
    }
    spans
}

/// How many pairs of previous children the walk backs up over before it
/// reports everything before the edit in the node instead.
/// `TreeCursor::goto_previous_sibling` restarts from the parent, so each
/// step costs as much as the child's index.
const MAX_STEPS_BACK: usize = 64;

/// Compares the children of `old` and `new` around `windows`, reporting
/// differing spans and queueing pairs to look inside.
fn compare<'t>(
    old: Node<'t>,
    new: Node<'t>,
    windows: &[Range<usize>],
    hint: usize,
    spans: &mut Vec<Range<usize>>,
    pending: &mut Vec<(Node<'t>, Node<'t>, usize)>,
) {
    if old.id() == new.id() {
        return;
    }
    let (old_leaf, new_leaf) = (old.child_count() == 0, new.child_count() == 0);
    if old_leaf && new_leaf {
        if old.kind_id() != new.kind_id() || old.byte_range() != new.byte_range() {
            spans.push(union(&old, &new));
        }
        return;
    }
    if old_leaf || new_leaf || old.kind_id() != new.kind_id() {
        spans.push(union(&old, &new));
        return;
    }
    // A node that grew or shrank changes what its own captures cover (and,
    // for Markdown, what its inline text parses to) even when its children
    // line up, so the bytes it gained or lost are reported.
    if old.start_byte() != new.start_byte() {
        spans.push(old.start_byte().min(new.start_byte())..old.start_byte().max(new.start_byte()));
    }
    if old.end_byte() != new.end_byte() {
        spans.push(old.end_byte().min(new.end_byte())..old.end_byte().max(new.end_byte()));
    }
    let node_start = old.start_byte().min(new.start_byte());
    let node_end = old.end_byte().max(new.end_byte());
    let first = windows.partition_point(|w| w.end < node_start);
    let last = first + windows[first..].partition_point(|w| w.start <= node_end);
    let idx_range = if first < last {
        first..last
    } else {
        hint..hint + 1
    };
    let mut covered_end: Option<usize> = None;
    for idx in idx_range {
        let window = &windows[idx];
        if covered_end.is_some_and(|end| end >= window.end && window.end > window.start) {
            continue;
        }
        let reached = compare_window(old, new, window, idx, covered_end, spans, pending);
        covered_end = Some(covered_end.map_or(reached, |prev| prev.max(reached)));
    }
}

/// Walks the children of `old` and `new` around a single `window`, returning
/// the highest byte offset reached by the forward walk.
fn compare_window<'t>(
    old: Node<'t>,
    new: Node<'t>,
    window: &Range<usize>,
    window_idx: usize,
    floor: Option<usize>,
    spans: &mut Vec<Range<usize>>,
    pending: &mut Vec<(Node<'t>, Node<'t>, usize)>,
) -> usize {
    let mut old_side = Start::at(old, window.start);
    let mut new_side = Start::at(new, window.start);
    // Error recovery can rebuild children before the edit (a string that
    // lost its inserted closing quote), so step back over every pair of
    // previous children that differ until one pair is the same subtree.
    let mut steps = 0;
    loop {
        match (old_side.previous(), new_side.previous()) {
            (None, None) => break,
            (Some(x), Some(y)) if x.id() == y.id() => break,
            (Some(x), Some(y))
                if floor.is_some_and(|min| x.end_byte() <= min && y.end_byte() <= min) =>
            {
                break;
            }
            _ if steps == MAX_STEPS_BACK => {
                let start = floor
                    .unwrap_or(0)
                    .max(old.start_byte().min(new.start_byte()));
                spans.push(start..window.start.max(start));
                break;
            }
            (x, y) => {
                steps += 1;
                if x.is_some() {
                    old_side.step_back();
                }
                if y.is_some() {
                    new_side.step_back();
                }
            }
        }
    }
    let (mut old_cursor, mut a) = old_side.into_walk();
    let (mut new_cursor, mut b) = new_side.into_walk();
    let mut reached = window.end;
    loop {
        match (a, b) {
            (None, None) => return reached,
            (Some(x), None) | (None, Some(x)) => {
                // One side has children the other lacks: all of them differ.
                let end = old.end_byte().max(new.end_byte());
                spans.push(x.start_byte()..end);
                return end;
            }
            (Some(x), Some(y)) => {
                if x.id() == y.id() {
                    reached = reached.max(x.end_byte());
                    if x.start_byte() >= window.end {
                        return reached;
                    }
                    a = next(&mut old_cursor);
                    b = next(&mut new_cursor);
                } else if x.start_byte() == y.start_byte()
                    && x.kind_id() == y.kind_id()
                    && x.is_named() == y.is_named()
                {
                    reached = reached.max(x.end_byte().max(y.end_byte()));
                    pending.push((x, y, window_idx));
                    a = next(&mut old_cursor);
                    b = next(&mut new_cursor);
                } else {
                    let span = union(&x, &y);
                    reached = reached.max(span.end);
                    spans.push(span);
                    let (x_end, y_end) = (x.end_byte(), y.end_byte());
                    if x_end <= y_end {
                        a = next(&mut old_cursor);
                    }
                    if y_end <= x_end {
                        b = next(&mut new_cursor);
                    }
                }
            }
        }
    }
}

/// Where the forward walk over one node's children starts.
struct Start<'t> {
    cursor: TreeCursor<'t>,
    /// The walk starts after the child the cursor is on (no child reaches
    /// the edit, so the cursor sits on the last one).
    past_end: bool,
}

impl<'t> Start<'t> {
    /// The first child that ends at or after `byte`, so a token that ends
    /// where the edit starts and may have grown into it is included.
    fn at(node: Node<'t>, byte: usize) -> Self {
        let mut cursor = node.walk();
        if cursor
            .goto_first_child_for_byte(byte.saturating_sub(1))
            .is_some()
        {
            return Self {
                cursor,
                past_end: false,
            };
        }
        let past_end = cursor.goto_last_child();
        Self { cursor, past_end }
    }

    /// The child just before the start, if any.
    fn previous(&self) -> Option<Node<'t>> {
        if self.past_end {
            return Some(self.cursor.node());
        }
        let mut peek = self.cursor.clone();
        (self.cursor.depth() > 0 && peek.goto_previous_sibling()).then(|| peek.node())
    }

    fn step_back(&mut self) {
        if self.past_end {
            self.past_end = false;
        } else {
            self.cursor.goto_previous_sibling();
        }
    }

    /// The cursor and the child the walk starts on.
    fn into_walk(self) -> (TreeCursor<'t>, Option<Node<'t>>) {
        let first = (!self.past_end && self.cursor.depth() > 0).then(|| self.cursor.node());
        (self.cursor, first)
    }
}

fn next<'t>(cursor: &mut TreeCursor<'t>) -> Option<Node<'t>> {
    cursor.goto_next_sibling().then(|| cursor.node())
}

fn union(old: &Node, new: &Node) -> Range<usize> {
    old.start_byte().min(new.start_byte())..old.end_byte().max(new.end_byte())
}

/// `span` grown to the parent of the smallest node of `tree` that holds it,
/// short of the root: the reach of a highlight pattern that matches
/// through a changed child.
pub(crate) fn with_context(tree: &Tree, span: &Range<usize>) -> Range<usize> {
    let root = tree.root_node();
    let Some(node) = root.descendant_for_byte_range(span.start, span.end) else {
        return span.clone();
    };
    let around = match node.parent() {
        Some(parent) if parent.id() != root.id() => parent,
        _ => node,
    };
    span.start.min(around.start_byte())..span.end.max(around.end_byte())
}
