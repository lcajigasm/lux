# 0027. Error-anchored incremental highlighting and parse timeouts

## Status

Accepted, 2026-12-14.

## Context

Incremental syntax highlighting (`crates/lux-syntax`, TODO B-01) already
re-highlighted only dirty lines on error-free edits, hitting < 2 ms on a
20,000-line Rust file. However, two paths still violated the latency budget
under transient syntax errors:

1. Whenever either the old or new parse tree had `has_error() == true`,
   `Highlights::apply` fell back to `Tree::changed_ranges`, which scans every
   top-level node in the document (~1.1 ms on 20k lines). That pushed a
   single-keystroke transient error (e.g. typing `(` inside a literal) over
   the 2 ms budget.
2. Pathological error recovery (e.g. an unclosed `/*` or giant `ERROR` node
   spanning tens of thousands of lines) could make tree-sitter's reparse or
   dirty-range query run for tens of milliseconds or more. Worse, if
   `parse_rope` returned `None`, `Highlights::apply` cleared all tokens and
   folds, flashing uncolored text.

## Decision

1. **Error-anchored `tree_diff` instead of whole-tree `Tree::changed_ranges`.**
   `Highlights` tracks the sorted, disjoint byte ranges of `ERROR` and
   `MISSING` nodes in the current tree (`error_spans`). On each edit,
   `error_spans` are shifted alongside tokens and passed with the edit window
   to `tree_diff::changed_spans`. Subtrees with `!node.has_error()` are
   skipped in O(1) when updating `error_spans` over the dirty ranges only.
   Error-free trees clear `error_spans` in O(1). This eliminates the
   whole-tree scan on every error keystroke while keeping exact token and
   fold parity with a full highlight.
2. **Bounded parse and query timeout keeping last-good colors.**
   `Highlights` supports an optional wall-clock `parse_timeout` enforced via
   tree-sitter's `ParseOptions::progress_callback` and
   `QueryCursorOptions::progress_callback`. `BackgroundHighlighter::spawn`
   enables a 250 ms default (`DEFAULT_INCREMENTAL_PARSE_TIMEOUT`); callers and
   deterministic fuzz tests may disable or override it. When a reparse or
   dirty-range query exceeds the timeout:
   - The edited previous tree is restored on `Document` (never discarded).
   - Shifted last-good tokens and folds are preserved and a no-op splice is
     emitted so `TokenMirror` stays synchronized with zero color flicker.
   - The un-highlighted edit ranges are retained in `pending_dirty` (shifted
     across subsequent edits) so the next parse that finishes within budget
     re-highlights them and converges to exact full-highlight parity.

## Consequences

- Single-keystroke reparse + incremental highlight on 20k-line Rust files
  stays under 2 ms even when introducing or editing through transient syntax
  errors, without scanning untouched top-level nodes.
- Pathological giant-`ERROR` recovery on the background worker is bounded
  and never blanks the editor's colors.
- Because a timed-out edit defers re-highlighting until a subsequent edit
  parses within budget, colors remain at their shifted last-good state while
  the document is in a pathological parse state.
