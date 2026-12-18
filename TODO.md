# Lux after 1.9.0

The first open milestone is the native performance and data-safety run.
Use the release build on a fixed Mac before tuning rendering or changing
which experimental features are on by default.

This is a planning checklist against [1.9.0](CHANGELOG.md), reviewed 2026-12-18.
[Platform evidence](docs/STATUS.md) determines what ships. Assignments and
delivery status live in Notion. Keep existing identifiers for traceability.

## What to learn from other editors

| Reference workflow | Lux 1.9.0 on macOS | Next test |
|---|---|---|
| [Sublime Text selections](https://www.sublimetext.com/docs/multiple_selection_with_the_keyboard.html) | Add, skip, split and column selection already work | Edit 1,000 selections, undo once and verify every caret and the frame time |
| [Zed multibuffers](https://zed.dev/docs/multibuffers) | Project search, transient tabs and replace previews cover inspection and bulk replacement | Compare editing three distinct hits in separate files with one editable results view, counting navigation and errors |
| [VS Code refactoring](https://code.visualstudio.com/docs/editing/refactoring) | Completion and diagnostics work. Rename and code actions lack desktop integration | Preview a cross-file rename, reject a stale file and undo the entire accepted edit |

Use the same checkout, fixtures, keyboard layout and clean profiles. Record
app versions, required extensions, elapsed time, mistakes and recovery steps.
These are documentation comparisons. No head-to-head speed ranking is available.

Checked rows cover the tested desktop workflow. Hardware, OS and release
checks remain separate. [Verification notes](docs/VERIFICATION.md) describe
the evidence, experimental flags and limitations.

## P0 · Protect edits and measure the application

- [x] L-04. Apply formatting through editor transactions. Preserve selections,
  scroll and EOL. Drop late replies after typing. Verify undo and redo with
  Unicode, multiple cursors, empty edits and a formatter failure.
  Verified by [formatting tests](crates/lux/src/lsp/formatting.rs) and a real clangd round trip in the desktop app test harness.
- [x] B-03. Enforce huge/binary detection before decoding. Offer a bounded
  read-only view or cancel. Never silently truncate on save. Test a single
  long line, invalid bytes, a sparse gigabyte file and a file changed on disk.
  Verified by [bounded I/O tests](crates/lux-core/src/buffer/open.rs) and desktop open, conflict and replace regression tests.
- [ ] B-05. Run release builds on fixed M-series hardware. Archive commit,
  OS, refresh rate, input files, raw samples and variance. Separate cold and
  warm runs. Gate only repeatable rows in [PERFORMANCE](docs/PERFORMANCE.md).
  - [x] Archive raw data and require explicit calibration before gating. Four performance harness tests passed.
- [ ] B-04. Trace startup to interactive frame (<150 ms), key to presented
  frame (p99 <8 ms) and worst redraw during 50k-line scrolling (≤16 ms).
  Repeat during indexing, syntax recovery and terminal output. Profile misses.
  - [x] Prepare repeatable stress inputs and record presented frames independently of key-to-pixel measurements.
- [ ] B-06. Measure ten idle tabs (<150 MB RSS), compressed binary (<40 MB),
  1 MB first render (<50 ms) and 100 MB open (<1 s, extra RSS <3× size).
  Track retained memory after closing all tabs.
  - [x] Measure the local arm64 release build with gzip -9 (18,274,864 bytes before the final acceptance check).
- [ ] Q-04. Exercise actual windows and real language servers in CI. Cover
  closing the last project via sidebar, restoring dirty tabs after a crash,
  cancelling project replace, failed saves and external edits. Fail on lost data.
  - [x] Exercise clangd and gopls against the desktop app test harness. The real-window script still needs a GUI session.

## P1 · Complete one language workflow at a time

1. [x] L-03a. Negotiate incremental document sync with full-text fallback.
   Reject obsolete versions. Test UTF-16 offsets across emoji and CRLF,
   reconnect, cancellation and server exit during a request. Verified by all four [protocol tests](crates/lux-lsp/tests/document_sync.rs), including real clangd.
2. [x] L-03b. Show all definition and reference targets with keyboard preview,
   return history and empty/error states. Verify multiple roots and duplicate paths.
   Verified by [preview tests](crates/lux/src/input/goto_tests/v01_preview_tests.rs) and [clangd integration](crates/lux/src/lsp/real_server_tests.rs).
3. [ ] L-03c. Build a shared WorkspaceEdit preview after L-04 and L-03a.
   Validate versions, overlapping ranges, write access and dirty buffers before
   applying. Reject unsupported file operations explicitly. Simulate a partial
   write failure and prove rollback across open and closed files.
   - [x] Recheck disk contents, encoding, writable flags and canonical paths on acceptance. Reject the entire plan if a closed target changed.
   - [x] Validate a failed second write and rollback in the project-replace worker. Workspace edits themselves stay unsaved.
   - [x] Reject obsolete versions, overlapping ranges and invalid UTF-16 in open buffers before any mutation. See [batch test](crates/lux-lsp/tests/workspace_edit.rs).
4. [ ] L-03d. Wire rename and quick fixes through that preview. Test invalid
   names, cancellation, one-step undo and redo with rust-analyzer and gopls.
   - [x] Verify two-file rename, cancel, undo and redo with gopls and text-only quick fixes with clangd.
5. [x] L-05. Present signature help, active parameter, inlay hints and semantic
   token overlays independently. Hide stale hints and preserve selection geometry.
6. [x] L-06/L-10. Expose server command, root, restart and logs per language.
   Group problems by file and severity. Jump to the range and clear fixed errors.
7. [x] L-07/L-08/L-09. Add golden fixtures for each grammar, nested injections,
   structural expand/shrink, outline and breadcrumbs. Test malformed Markdown
   fences, embedded scripts and a missing parser with plain-text fallback.

## P1 · Daily editing and review

- [x] E-01/E-02. Audit palette and menus against core operations. Round-trip
  marks and jumps across splits, renamed files and closed tabs without focus loss.
- [x] E-03/E-04. Test whitespace, rulers, wrap and incremental find together.
  Restore the original selection on cancel and explain invalid regexes inline.
- [x] E-05/E-06. Respect reduced motion for caret and scrolling. Import snippets
  with mirrored placeholders and escaped dollars. Report unsupported syntax.
- [x] C-01. Evaluate keybinding contexts and chord collisions in editor, popup,
  terminal and search. Show which binding won and allow reset per command.
- [x] C-02/C-03/C-05. Show effective settings and their source across defaults,
  user, project, language and EditorConfig. Preserve JSONC comments on edits.
  Test settings search, invalid values and reversible preset migration.
- [x] D-01/D-02/D-03. Compare scope styles, font weight, gutter alignment,
  diagnostics and fold targets at 1× and 2× with mixed scripts and long lines.
- [x] D-04/D-05/D-06/D-07/D-08. Test overlay boundaries, sidebar states,
  actionable errors and opening a folder without a stray blank tab. Check
  contrast in every bundled theme with selection and inactive panes.
- [x] V-08. Restore split widths, panels and focus after distraction-free mode.
  Recheck preview promotion, Escape and minimap dragging on each layout.
  - [x] Check preview promotion, Escape and minimap dragging after switching modes on every preset.
  - [x] Restore ratios and panel focus across all seven presets in [desktop input tests](crates/lux/src/input/distraction_free_tests.rs).
- [x] G-01/G-02/G-03. Regression-test existing staging, amend, side-by-side
  diff and hunk revert. Verify partial staging, inline blame, binary diffs,
  missing identity and hook failures against the actual index and worktree.
- [ ] G-04/G-05. Explain remote failures without exposing credentials. Require
  confirmation for destructive choices. Test rename/delete and binary conflicts
  without marking unresolved paths clean.
  - [x] Test conflict classification, amend confirmation and redacted errors locally. Remote transport remains unavailable.
- [x] T-03/T-04. Persist task profiles and shell choices. Test Unicode paste,
  resize, scrollback limits, clickable errors and cancellation of child processes.
  Keep build → F4 navigation working after rerun.

## P1 · Platform and release readiness

- [ ] P-01/M-01/M-02. Run Windows and Linux GUI smoke tests before claiming
  parity. Verify install, file associations, IME, clipboard, save, reopen,
  PTY and uninstall on clean hosts. Publish checksums with verified packages.
- [ ] P-04/P-05. Connect translated strings and RTL layout. Test mixed-direction
  selections, keyboard focus, zoom and announcements with VoiceOver on macOS,
  NVDA on Windows and Orca on Linux.
  - [x] Exercise mixed-direction selections, focus, zoom and AccessKit announcements in the desktop harness.
  - [x] Correct swapped screen reader labels in STATUS.
- [ ] P-06/M-03. Test upgrade and rollback with existing settings. Explain
  manual upgrades, CLI setup and keymap choice on first use.
  - [x] Document manual upgrade and rollback, CLI and keymap selection in both languages.
- [x] Q-01/Q-03/Q-07. Inspect near-limit modules, dead paths and panic arms.
  Split by responsibility and standardize error reporting with regression tests.
  [Audit evidence](docs/evidence/code-health.md) records the fixes and remaining risks.
- [ ] Q-05. Audit dependency advisories, licenses, locked builds and release
  provenance. Verify signatures and checksums from a fresh machine.
  - [x] Offline cargo-deny check against RustSec snapshot 79da0be (2026-12-17) passed advisories, bans, licenses and sources with warnings.
- [ ] Q-06/M-04/M-05. Check both locales, wiki links, screenshots, release
  assets and guide versions on each release. Publish benchmark methodology,
  failed runs and comparable endpoints alongside results.
  - [x] Check local guide versions, both sites, paired screenshots, release references and wiki source links.

## P2 · Dependent work

- [x] V-07. After L-03c, prototype editable search excerpts behind an opt-in
  flag. Deduplicate overlapping edits and preserve source positions after undo.
  Keep only if the three-file comparison reduces effort without extra errors.
  The [three-file test](crates/lux/src/lsp/workspace/excerpt_tests.rs) took three tab switches for direct navigation and zero while drafting excerpts. No human timing study was performed.
- [x] X-02/X-03. Keep plugins experimental. Bind the WIT host interface,
  deny undeclared capabilities and bound execution. Test a local sample,
  timeout, permission denial, disable and removal. Document API compatibility.
- [ ] P-07. Define a separate mobile capability matrix before promising delivery.
  Validate touch selection, hardware keyboards, file access and resume on device.
  - [x] Separate [mobile acceptance matrix](docs/MOBILE.md) from desktop claims.

## Release evidence

For each change attach a reproducible fixture, a failure case, a running-app
check and the platform row in STATUS. Preserve completion fallback, search
streaming, preview tabs and event-driven workers. Recheck 1,000-caret insertion
(<5 ms), 10k-line reparse (<2 ms), 100k-file Goto (<30 ms first, <150 ms full)
and 1 GB search (<2 s). Run the [contribution checks](CONTRIBUTING.md).

[Non-goals](docs/NON-GOALS.md) still apply. Debugging, AI, collaboration,
marketplace and other scope changes require a separate product decision.
Record proposals in [IDEAS](docs/IDEAS.md) before scheduling implementation.
