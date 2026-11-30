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
/// `edited` spans every byte the edits inserted, in new coordinates.
pub(crate) fn changed_spans(old: &Tree, new: &Tree, edited: &Range<usize>) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    // A worklist, not recursion: error recovery can nest nodes deeper than
    // a thread's stack allows.
    let mut pending = vec![(old.root_node(), new.root_node())];
    while let Some((old, new)) = pending.pop() {
        compare(old, new, edited, &mut spans, &mut pending);
    }
    spans
}

/// How many pairs of previous children the walk backs up over before it
/// reports everything before the edit in the node instead.
/// `TreeCursor::goto_previous_sibling` restarts from the parent, so each
/// step costs as much as the child's index.
const MAX_STEPS_BACK: usize = 64;

/// Compares the children of `old` and `new` around the edit, reporting
/// differing spans and queueing pairs to look inside.
fn compare<'t>(
    old: Node<'t>,
    new: Node<'t>,
    edited: &Range<usize>,
    spans: &mut Vec<Range<usize>>,
    pending: &mut Vec<(Node<'t>, Node<'t>)>,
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
    let mut old_side = Start::at(old, edited.start);
    let mut new_side = Start::at(new, edited.start);
    // Error recovery can rebuild children before the edit (a string that
    // lost its inserted closing quote), so step back over every pair of
    // previous children that differ until one pair is the same subtree.
    let mut steps = 0;
    loop {
        match (old_side.previous(), new_side.previous()) {
            (None, None) => break,
            (Some(x), Some(y)) if x.id() == y.id() => break,
            _ if steps == MAX_STEPS_BACK => {
                let start = old.start_byte().min(new.start_byte());
                spans.push(start..edited.start.max(start));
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
    loop {
        match (a, b) {
            (None, None) => return,
            (Some(x), None) | (None, Some(x)) => {
                // One side has children the other lacks: all of them differ.
                let end = old.end_byte().max(new.end_byte());
                spans.push(x.start_byte()..end);
                return;
            }
            (Some(x), Some(y)) => {
                if x.id() == y.id() {
                    if x.start_byte() >= edited.end {
                        return;
                    }
                    a = next(&mut old_cursor);
                    b = next(&mut new_cursor);
                } else if x.start_byte() == y.start_byte()
                    && x.kind_id() == y.kind_id()
                    && x.is_named() == y.is_named()
                {
                    pending.push((x, y));
                    a = next(&mut old_cursor);
                    b = next(&mut new_cursor);
                } else {
                    spans.push(union(&x, &y));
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
