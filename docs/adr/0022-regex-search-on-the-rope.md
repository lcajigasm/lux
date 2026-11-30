# 0022. In-buffer search runs on the rope with `regex-cursor`

## Status

Accepted, 2026-11-30. Extends [ADR 0009](0009-search-and-fuzzy-matching.md),
which covers Find in Files; this covers search inside one open buffer.

## Context

Find All, the search bar's live match list, Cmd+D (select next occurrence)
and expand-to-tag all searched a `String` made from the whole buffer with
`Buffer::text()`. That is a copy of the document on every search, and the
search bar refreshes its matches after every edit while it is open. On a
4.9 MB buffer one expand-to-tag copied it once per candidate tag (9.4 GB
allocated, 142 s in a debug build). TODO B-02 requires that no keystroke or
Cmd+D allocates in proportion to the buffer.

`regex` and `regex-automata` search only contiguous `&str`/`&[u8]`
haystacks. `ropey` stores text in chunks of about 1 KB.

## Decision

Add `regex-cursor` 0.1.5 (MIT OR Apache-2.0) to `lux-core`, with its
`ropey` feature. It is a fork of `regex-automata`'s meta engine that
searches through a cursor over discontiguous chunks, and it is what Helix
uses for the same job. Same pattern syntax as `regex` (it reuses
`regex-syntax` and `regex-automata` 0.4, already in the tree; only `log`
is new). `lux-core::rope_search` wraps it; Find All, the search bar, Cmd+D
and the closing-tag search use it. Literal searches escape the needle, as
`find_replace` already did for every mode.

Replace All and replace-one still read the matched text or the document
into a `String` to expand capture groups with `regex::Captures`: they are
explicit commands, not something every keystroke runs.

## Alternatives considered

- **`memchr::memmem` over chunks with a carry buffer** covers Cmd+D only;
  Find All needs regex, case-insensitive and whole-word modes.
- **Search line by line** breaks patterns that match across lines (`\n`
  in a regex, `(?s)`), which the search bar allows today.
- **Keep a contiguous copy of the buffer** for searching is the cost being
  removed.

## Consequences

`regex-cursor` is a 0.1 crate by one maintainer, described by its author as
a prototype for upstream streaming support in `regex`. The tests in
`lux-core::rope_search` compare its matches with `regex` across chunk
boundaries; if it stops building or falls behind `regex-automata`, those
tests are the contract a replacement has to meet. Error messages for
invalid patterns still come from `regex`, which points at the error.
