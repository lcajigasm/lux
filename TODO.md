# Lux 2.0 — Backlog

> Rewritten 2026-11-29 from a top-to-bottom review of the workspace (all 15
> crates, CI, docs) against Sublime Text 4 and Zed. It replaces the 1.x
> "Sublime parity" backlog. Items that were still open there are carried over
> below with their old IDs in brackets.
>
> Binding documents, not repeated here: [`CLAUDE.md`](CLAUDE.md) (the ten
> rules), [`docs/NON-GOALS.md`](docs/NON-GOALS.md),
> [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md), [`docs/STATUS.md`](docs/STATUS.md),
> [`docs/adr/`](docs/adr/).

## What 2.0 is

**1.x proved the architecture. 2.0 must make the product honest, fast, and a
real code editor.**

- **Honest:** every menu item, palette command and key does what it says, and
  `docs/STATUS.md` claims nothing the binary doesn't do. Today it does not
  meet that bar (see "Findings" below).
- **Fast:** the end-to-end budgets in `docs/PERFORMANCE.md` hold in the
  running app on gated hardware, not just in component benchmarks.
- **A real code editor:** Sublime Text's editing feel plus Zed-grade language
  intelligence (LSP, tree-sitter structure, git), all inside the existing
  non-goals: no debugger, no AI, no collaboration, no cloud, no telemetry.

The version number is earned by the release criteria at the end of this file,
not by a date.

## How to work this backlog

1. **Order:** P0 → P1 → P2. Within a priority, follow the track order: later
   tracks assume earlier ones.
2. **One item = one PR** (or a short stack). Conventional Commits, branch off
   `main`, `cargo run -p xtask` green.
3. **Done means verified in the running app.** Tests are required but not
   sufficient. The PR updates `docs/STATUS.md` with what was verified and on
   which platform.
4. **Can't reach the target?** Stop and write it up (rule 10). Put partial
   work behind `experimental.*` (rule 1).
5. **States:** `OPEN` · `IN_PROGRESS` · `BLOCKED` · `DONE`.

---

## Findings from the review (2026-11-29)

### Where Lux stands against Sublime Text 4 and Zed

| Area | Sublime Text 4 | Zed | Lux 1.5.12 |
|---|---|---|---|
| Multi-cursor, column select, Cmd+D family | yes | yes | **yes** |
| Goto Anything with `:` `@` `#` | yes | partial | **yes** |
| Transient preview tabs | yes | yes (preview tabs) | no (only Cmd+P live preview) |
| Split panes, cloned views | yes | yes | **yes** |
| Minimap | syntax-colored, draggable | optional, colored | monochrome bars, click only |
| Find / replace / preserve case / in selection | yes | yes | **yes** |
| Find in Files streaming to a results buffer | yes | multibuffer | **yes** |
| Buffer-word autocomplete | yes | yes | no |
| LSP completion / hover / definition / references | via LSP package | yes | **wired to nothing** (see F1) |
| Rename, code actions, signature help, inlay hints | via LSP package | yes | implemented in `lux-lsp`, not in UI |
| Outline / breadcrumbs | goto symbol | outline panel + breadcrumbs | goto symbol only |
| Tree-sitter injections (HTML+JS, Markdown fences) | sublime-syntax embeds | yes | no |
| Structural selection (expand/shrink node) | partial | yes | expand to scope only |
| Git gutter + tree badges | yes | yes | **yes** |
| Git commit / staging UI, inline blame, diff view | Sublime Merge | git panel, inline blame | fixed message + fake author (F3); blame is a hash dump |
| Build systems with `file_regex` + F4 | `.sublime-build` | tasks.json | built-in detectors; no `.sublime-build` |
| Terminal | no | yes | real PTY, but output not event-driven (F6) |
| User keybindings with contexts | yes | yes | no user file; `when` not evaluated |
| Per-language settings, `.editorconfig` | yes | yes | no (layers exist in `lux-config`, unused) |
| Extensions | Python API, Package Control | WASM extensions | WASM host with an empty linker (F2) |
| Smooth scroll / caret animation | yes | yes | no |
| Huge files | streams, editable | good | read whole file; read-only over 10 MB |
| Platforms | mac/win/linux | mac/linux (win beta) | macOS only in practice; no Windows CI |

### Findings that block 2.0

- **F1 — LSP is dead past diagnostics.** `LspState.sync` and
  `LspState.current_session` (`crates/lux/src/lsp.rs:91-92`) are only ever set
  to `None`. The spawn thread builds the session and drops it, so completion,
  hover, goto definition, references and format return early, and
  `didChange`/`didSave` are never sent. F12, Ctrl+Space and four palette
  commands are UI wired to nothing (rule 1). Diagnostics come from a
  `thread::sleep(150 ms)` loop (rule 5).
- **F2 — The plugin host has no API.** The wasmtime `Linker` is empty; a
  plugin can only export `run() -> u32`. STATUS marks extension points as
  implemented. "Plugin: Install Sample Plugins" copies from the build
  machine's `CARGO_MANIFEST_DIR` and does I/O on the UI thread.
- **F3 — Simulated features in the shipping UI.** `Git: Commit Staged
  Changes` always commits "Commit from Lux" as `Lux User <lux@example.com>`.
  The VS Code/Sublime settings importers apply hardcoded values when the
  source file is missing; the JetBrains importer never reads the user's
  files. "View: Switch Language to Spanish/English" writes a locale nothing
  reads. "Terminal: Run Project Task" always runs `cargo check`.
- **F4 — STATUS overclaims.** RTL (`lux_ui::rtl` is never called), i18n,
  auto-update (`lux-pack` verification is never called), extension points,
  and several LSP features. It is 2,855 lines with duplicated paragraphs.
- **F5 — End-to-end budgets fail.** The macOS CI run 43471189705 recorded
  cold start 706 ms (budget 150), key-to-frame p99 28.8 ms (8), open 10 MB
  706 ms (150), open 100 MB 9.0 s (1 s), slowest scroll frame 51.6 ms (16),
  extra RSS 4.84× (3×). Nothing gates them.
- **F6 — Rule violations in live code.** UI-thread I/O in
  `goto/search.rs:160,221`, `conflict.rs:63,120`, `lsp/actions.rs:202`,
  settings importers and build detection. The PTY reader has no waker, so
  terminal output repaints only when something else wakes the loop.
- **F7 — Whole-buffer work per keystroke.** Syntax re-highlights and
  re-folds the whole rope after each batch; LSP `DocumentSync` rebuilds a
  `String` per edit; `app/syntax.rs` copies `buffer.text()` per edit; Find
  All, Cmd+D and tag matching copy the buffer into a `String`.
- **F8 — Structural debt at the limits.** `App` and `UiOverlays` have
  exactly 25 fields; 23 files are ≥ 550 lines; 29 `#[allow(dead_code)]`;
  `lux-ui` modules `rtl`, `surfaces`, `motion` are unused.

### Design review against the captures

Read from `docs/compare/monokai-side-by-side.png`, `selectors.png`,
`tree.png` (macos-15 runs, 2026-11-02/12, Lux beside Sublime Text 4 and Zed
on the same fixture), then re-checked on 2026-11-29 against fresh frames of
the current release build (`lux --snapshot`, Retina 2×, empty `HOME`):
`monokai.rs`, the palette with `sel`, and the fixtures folder. Each finding
below says whether the fresh frame confirms it.

- **D1 — Syntax color is coarse.** On the same Rust file Sublime colors the
  parameter `name` (orange italic), `&str` and `String` (cyan italic) and the
  `{name}` format placeholders (purple). Lux paints most of that white.
  `color_scheme.rs` collapses every scheme rule into ~40 buckets, keeps only
  `foreground`, and nothing in the renderer draws italic or bold
  (`font_style` is ignored; no crate mentions italics). Monokai, Dracula and
  One Dark all rely on italics. *Confirmed 2026-11-29:* `name`, `times` and
  `->` are plain foreground, nothing is italic.
- **D2 — Chrome typography is mixed.** The tab title, status bar and goto
  rows are the monospace editor face; the palette is the system UI face.
  Sublime and Zed set all chrome in the UI face and keep monospace for code.
  *Confirmed 2026-11-29:* tab, status bar and sidebar are monospace; the
  palette is SF.
- **D3 — Gutter.** Line numbers are flush left against the window edge with
  the fold arrow touching them. Sublime right-aligns numbers, pads both
  sides, and brightens the caret line's number; Zed does the same.
  *Confirmed 2026-11-29* (numbers start ~5 px from the window edge).
- **D4 — Indent guide on the first column** of an indented block reads as a
  second caret (vertical bar at the start of `let` in the capture).
- **D5 — Palette density and icons.** In the 2026-11-26 evidence rows were
  ~36 pt with a meaningless glyph each. *Resolved by 2026-11-29* (#163): 13
  rows at 2×, no icons, bold match letters, keybindings right-aligned. What
  remains: keybindings are as bright as titles (Sublime dims them), and Zed's
  footer of actions for the selected row has no equivalent.
- **D6 — Sidebar.** Files have a 2×8 px block instead of a file-type icon;
  folders have a pink double triangle and no folder glyph; there is no
  header row hover/selection treatment comparable to Sublime's.
  *Confirmed 2026-11-29;* the root header is the folder name in muted caps
  with no disclosure.
- **D7 — Window title carries notifications.** "Untitled — Lux — Unsaved
  recovery session available: monokai.rs" puts a transient message in the
  title; Sublime and Zed use the title for the document only and show
  notices in-window.
- **D8 — Minimap** is uniform bars (see V-02); Sublime's is a readable,
  colored miniature. *Confirmed 2026-11-29:* on a 7-line file it is four
  faint strokes in the top corner.
- **D9 — Opening a folder adds an empty "Untitled" tab** (fresh frame,
  2026-11-29). Sublime and Zed open a folder with no tab until a file is
  chosen.

---

## Track A — Truth pass (P0)

*Nothing else ships until the UI stops lying. Small, fast items.*

### A-01 — Remove or flag every simulated surface
- Priority: P0 · State: `DONE`
- Done: git identity from config + message prompt, honest importers, JetBrains importer, locale switches and fake Run Project Task removed; plugin commands flagged (X-01).
- Scope:
  - `Git: Commit Staged Changes`: remove until A-01b/G-01 gives it a real
    message prompt and the identity from git config (`user.name`,
    `user.email`; refuse to commit without them, like `git`).
  - Settings importers: import only from files that exist; when the source
    is missing, say so and change nothing. Remove the JetBrains importer
    until it reads the user's real `options/*.xml`.
  - Remove "Switch Language to Spanish/English" until I18N-01 lands.
  - "Terminal: Run Project Task": run the active build system, or remove.
  - Plugin palette commands: behind `experimental.plugins` (see X-01).
- Acceptance: `rg` finds no hardcoded identity, no fake fallback settings, no
  command whose handler ignores its input. A test per removed fallback.

### A-02 — `experimental.*` flag infrastructure
- Priority: P0 · State: `DONE`
- Scope: a typed `experimental` settings section in `lux-config`; palette,
  menu and keymap entries can declare a required flag and are hidden when it
  is off; `docs/STATUS.md` "Experimental" lists each flag.
- Acceptance: a flagged command is absent from the palette, menu and keymap
  dispatch with the flag off and present with it on.

### A-03 — STATUS.md truth pass
- Priority: P0 · State: `DONE`
- Done: STATUS.md rewritten to 176-line compact capability table; chronological
  notes extracted to `docs/status-history.md` (957 lines). All "works" rows
  verified against current binary; downgraded claims.
- Acceptance: every "works" row links a test or an evidence capture.

### A-04 — Make LSP UI honest in the meantime
- Priority: P0 · State: `DONE` · Superseded by L-01 if L-01 lands first.
- Done by message, not by hiding: a language command with no server reports "No language server for this file" or "still starting".
- Scope: hide LSP commands and keys whose session is absent, instead of
  failing silently; show "No language server for <lang>" in the status bar.

---

## Track B — Performance budgets end to end (P0)

*The reason Lux exists. Each item ends with an H-row of `macos-perf.yml`
within budget on the reference machine.*

### B-01 — Incremental highlighting and folding
- Priority: P0 · State: `IN_PROGRESS`
- Scope: re-highlight only `changed_ranges` ∪ visible range after an edit;
  keep tokens per line in a structure that shifts on line insert/delete;
  recompute folds lazily from changed ranges. Intern capture names (no
  `String` per token).
- Acceptance: 20k-line reparse + highlight < 2 ms after one keystroke
  (today 16.77 ms whole-doc); H2 p99 < 8 ms.
- Done: `lux_syntax::Highlights` re-queries only the edited lines plus the
  spans whose tree shape changed, each grown to the node around it (a
  pattern can capture an unchanged node because a sibling changed) and
  over the cached tokens it touches; the other tokens shift by the edit and
  the changed slice is spliced in. Shape changes come from `tree_diff`,
  which walks only the edited path; when either tree has a syntax error,
  tree-sitter's whole-tree `changed_ranges` scan is added, because error
  recovery rebuilds nodes away from the edit. Capture names are interned (`Token::kind` is
  `&'static str`). The worker sends the colors first and the folds after,
  and skips the fold walk while more edits are queued; the walk itself
  skips one-line subtrees and no longer calls `Node::parent` (9.4 → 3.0 ms
  on 20k lines). Markdown inline tokens are scoped to the paragraphs that
  meet the range instead of copying the whole rope. Measured (dev machine,
  not gated hardware): 1.71 ms after one keystroke on 20k lines, of which
  the tree-sitter reparse is ~1.5 ms; whole-document highlight is 23.2 ms on
  the same machine. Fuzz: tokens and folds equal a full highlight of the
  same tree after random edit batches in Rust, Markdown, Python,
  JavaScript and HTML, plus error-free edit runs in Rust and Python that
  exercise the walk without the fallback (5000 seeds each when this
  landed; `LUX_SYNTAX_FUZZ_SEEDS`).
- Left: a keystroke that leaves a syntax error measures 2.47 ms on the same
  file (2.95 ms when B-01 landed; B-02 removed a quadratic token check),
  over the 2 ms budget: the whole-tree `changed_ranges` scan costs ~1 ms
  there. Typing in the middle of code often passes through such states.
  Bounding that scan needs a walk that is safe under error recovery;
  nothing found so far is.
- Deviations: tokens stay in one sorted list with absolute offsets rather
  than per line; shifting 55k tokens costs ~0.09 ms, so a per-line
  structure did not earn its complexity. Folds are recomputed whole (after
  the colors are sent): an edit inside an error can move rows far from
  any shape change, so limiting the walk was not safe.
- H2 is measured on a plain-text file (`scripts/h2-key-frame.sh`), so it
  does not exercise highlighting; it stays open under B-04 (the macos-15 run
  measured 28.80 ms). A run of the same script on a 20k-line Rust file on
  a developer machine measured 3.93-4.27 ms (B-02).
- Found: opening a split parses and highlights each inactive pane's file
  on the UI thread (`split.rs`, `session.rs::pane_tokens`); added to B-04.
- Found (B-02): an error near the top of a long file can make tree-sitter's
  Rust grammar recover the rest of the file as one deeply nested `ERROR`.
  Each reparse then takes 1.65 s on 20k lines and 4.3 s on 100k (release;
  a fresh parse costs the same), and until the error is fixed every `fn`
  below loses its keyword color and every line gets a fold. The worker
  now applies queued edits in one reparse and stays linear in that tree
  (it used to overflow its stack and go quadratic), but the reparse
  itself is tree-sitter's. Options: a parse timeout through
  `parse_with_options` that keeps the last good tree's colors, or
  limiting a reparse to the edited top-level items. Needs a decision.

### B-02 — No whole-buffer copies on the edit path
- Priority: P0 · State: `DONE`
- Scope: remove `buffer.text()` from `app/syntax.rs` edit sync; LSP sync sends
  incremental `TextDocumentContentChangeEvent`s from the edit transaction
  (UTF-16 ranges) and drops its `String` mirror; Find All / Cmd+D / tag
  matching search the rope (chunked regex or `memchr` over chunks).
- Acceptance: an allocation test proves no allocation proportional to buffer
  size per keystroke or per Cmd+D on a 100k-line file.
- Done: `DocumentSync::edit` sends one ranged change per edit of the
  transaction, in order, from a rope mirror (an edit inside a `\r\n` is
  widened over it, since LSP has no position there; a property test found
  that); undo and redo send their edits too (`App::undo_step`/`redo_step`
  replace four copies), so they no longer reparse from scratch either. The
  syntax worker sends a patch per edit instead of its whole token list (a
  `TokenMirror` on the UI applies it; empty tokens are kept by shifts so
  indices stay valid) and applies queued edits in one reparse. Find All, the
  search bar's live matches, Cmd+D, select all occurrences and
  expand-to-tag search the rope with `regex-cursor` (ADR 0022). Allocation
  tests on 100k lines / 4.9 MB: 37 KB on the UI thread per keystroke with
  the syntax worker running, 1.1 KB of Rust allocations in the worker per
  keystroke (was a 12 MB token clone), < 16 KB per `didChange`, 9-42 KB
  per search. Checked in the release app (20k-line Rust file, 40 keys):
  key to frame p99 3.93-4.27 ms on a developer machine; colors settle to
  a full highlight.
- Fixed on the way: multi-cursor (and Replace All, and undo) edits gave
  tree-sitter offsets computed on the final text, wrong for every edit but
  the last; expand-to-tag mixed byte and char offsets and copied the buffer
  once per candidate tag (9.4 GB allocated, 142 s on 4.9 MB; now 42 KB).
- Deviations: servers that negotiate full sync still get the whole text
  per change (the protocol requires it). Fold ranges are still sent whole,
  once typing pauses (they are recomputed whole, see B-01). Replace All
  reads the document into a string to expand capture groups (an explicit
  command). Lines are ropey's lines, which also break on U+2028, NEL, VT
  and FF where LSP does not; the app's existing positions already did.
- Not covered: the git gutter's worker copies the text to diff it
  (debounced, off the UI thread); the rendered Markdown view copies and
  reparses the document every frame it draws (added to B-04).

### B-03 — Huge files [carries H3/H4/H6]
- Priority: P0 · State: `OPEN`
- Scope: load on a worker in chunks and show the first screen before the
  whole file is decoded; editable above 10 MB with syntax off over a
  threshold; peak RSS < 3× file; line index built incrementally.
- Acceptance: open 100 MB < 1 s to first frame, extra RSS < 3×, typing works.

### B-04 — Cold start and scroll [carries H1/H5]
- Priority: P0 · State: `OPEN`
- Scope: profile the 706 ms / 246 ms cold start; defer everything not needed
  for the first frame (grammars, themes beyond the active one, session tabs
  beyond the active one, git, watchers). Highlight inactive split panes on
  the syntax worker instead of the UI thread. Bound per-frame work while scrolling
  (glyph cache warmup, minimap). The rendered Markdown view copies and
  reparses the whole document every frame it draws (`render/markdown.rs`).
  Opening a file waits on the UI thread for the first parse
  (`App::start_highlighter` calls `recv`).
- Acceptance: cold start < 150 ms; no scroll frame > 16 ms on 50k lines.

### B-05 — Gate budgets on repeatable hardware
- Priority: P0 · State: `OPEN`
- Scope: a self-hosted macOS runner (or a documented manual protocol with
  committed receipts if no runner is available — rule 3 forbids gating on
  noisy hosted runners); `check-bench-regression.sh` runs there; Sublime
  Text and Zed timed with the same method for the comparison table.
- Acceptance: a failing budget fails the job on that runner.

---

## Track L — Language intelligence (P0/P1)

*Zed's strongest advantage over Sublime. `lux-lsp` already implements most
requests; the app must use them.*

### L-01 — Wire the LSP session into the app (fixes F1)
- Priority: P0 · State: `DONE`
- Done: session handed back and bound per document (shared `DocumentSync` per server), full-text `didChange`, `didSave`, `didClose` on last view, event-driven diagnostics (empty lists clear), UTF-16 positions, canonical server URLs, wait for `initialize`, start failures reported. Verified in the app against a real rust-analyzer (`lsp::real_server_tests`, ignored until Q-04 installs servers in CI). `jump_to_location` opens a file that is not open through the document worker and moves the caret when it lands; server locations under the canonical root map back to the app's spelling. The real-server test covers diagnostics, hover docs, same-file and cross-file F12. CI coverage is Q-04.
- Scope: the spawn thread hands `(session, DocumentSync)` back through the
  existing `LspEvent` channel; the app keeps one session per (language,
  root) and routes every open buffer of that language to it; `didChange`
  from B-02, `didSave`, `didClose`; diagnostics pushed through a channel +
  waker instead of the 150 ms sleep loop; UTF-16 position conversion in one
  place; `jump_to_location` opens files through the document worker.
- Acceptance: against a real rust-analyzer (CI job that installs it):
  diagnostics update while typing, F12 jumps across files, hover shows docs.

### L-02 — Completion that feels native
- Priority: P0 · State: `IN_PROGRESS`
- Done: `auto_complete` module with `AutoCompleteState` tracking prefix, debounce,
  trigger chars. Auto-trigger on identifier chars in `input.rs`. Prefix replacement
  via `Edit::delete` + `Edit::insert` (not `insert_at_cursor`) in
  `handle_completion_popup_key`. Snippet expansion via `lux_core::snippets::insert`
  when `InsertTextFormat::SNIPPET`. `CompletionItem` resolve path for `textEdit` /
  `InsertReplaceEdit`. Buffer-word completion fallback (`buffer_word_completion`)
  with `#[expect(dead_code)]`. `completionItem/resolve` for docs. Tab/Enter accept.
  Debounce by event (request_pending flag), not timer.
- Left: LSP response handler wired to show popup items in the UI (completion_popup
  state population from CompletionsReady event); completion popup visible rendering;
  scroll/filter within popup; `completionItem/resolve` for docs on hover; buffer-word
  completion merged into popup when no server present.
- Acceptance: typing `std::col` in Rust lists `collections` within one frame
  of the server reply and accepting replaces the prefix.

### L-03 — References, rename, code actions, signature help
- Priority: P1 · State: `OPEN`
- Scope: references in a results list (reuse the Find Results tab format,
  F4 navigation); rename with a preview of the workspace edit; code actions
  via a lightbulb in the gutter and Cmd+.; signature help popup while
  typing arguments; `workspace/applyEdit` from the server; every edit goes
  through the undo history (no `app.buffer` replacement — fixes the format
  bug).
- Acceptance: rename a Rust function used in 3 files, undo restores all.

### L-04 — Formatting with real options
- Priority: P1 · State: `OPEN`
- Scope: format document/selection with tab size and spaces from settings
  and `.editorconfig`; format on save setting; edits as one undo step.

### L-05 — Inlay hints and semantic tokens
- Priority: P2 · State: `OPEN`
- Scope: inlay hints rendered as dimmed virtual text that does not shift
  caret math; semantic tokens layered over tree-sitter highlight, off by
  default per language.

### L-06 — User-configurable language servers
- Priority: P1 · State: `OPEN`
- Scope: `lsp.servers` in settings (command, args, languages,
  initializationOptions, settings for `workspace/configuration`), more than
  one server per language (e.g. pyright + ruff), `didChangeWatchedFiles` from
  the workspace watcher, `workspace/symbol` merged into Goto Symbol in
  Project, server status and restart in the palette.

### L-07 — Tree-sitter depth
- Priority: P1 · State: `OPEN`
- Scope: injections (HTML ↔ JS/CSS, Markdown fences, Rust/JS template
  strings where grammars allow); `folds.scm`/`indents.scm` replace the
  hand-written node-kind lists; `locals.scm` for highlight of definitions;
  golden token tests for all 54 grammars (27 today).
- Acceptance: a fenced ```rust block in Markdown is highlighted as Rust.

### L-08 — Structural selection and navigation
- Priority: P1 · State: `OPEN`
- Scope: expand/shrink selection by syntax node (Zed `Alt+Up/Down`, Sublime
  `Cmd+Shift+Space` semantics kept), jump to matching bracket/tag, select
  enclosing brackets, move between sibling nodes.

### L-09 — Outline and breadcrumbs
- Priority: P1 · State: `OPEN`
- Scope: breadcrumbs above the editor from the symbol tree (clickable); an
  outline panel in the sidebar following the caret; both from tree-sitter
  symbols, upgraded with `documentSymbol` when a server is present.

---

## Track E — Editing parity (P1)

### E-01 — Expose core operations that have no command
- Priority: P1 · State: `OPEN`
- Scope: Sort Lines (case-sensitive and not), Reverse, Unique, Shuffle;
  Upper/Lower/Title/Swap case; snake/camel/kebab conversions; Wrap
  Paragraph at Ruler (`Alt+Q`); Join; Indentation conversion
  (tabs ↔ spaces); Line Endings conversion. Each in palette, menu and keymap.

### E-02 — Jump history and marks
- Priority: P1 · State: `OPEN`
- Scope: Jump Back/Forward (`Ctrl+-` / `Ctrl+Shift+-`) across files, recorded
  on goto, find, definition and large caret moves; Sublime marks
  (`Cmd+K Space`, select to mark, swap with mark).

### E-03 — Whitespace and visual aids
- Priority: P1 · State: `OPEN`
- Scope: `editor.renderWhitespace` (none/selection/boundary/all), trailing
  whitespace highlight, column rulers already exist — add per-language.

### E-04 — Incremental find and quick find
- Priority: P2 · State: `OPEN`
- Scope: Cmd+I incremental find, Cmd+E use selection for find, Cmd+Shift+E
  for replace, Alt+F3 / Ctrl+Cmd+G quick find all.

### E-05 — Smooth scrolling and caret animation
- Priority: P2 · State: `OPEN`
- Scope: animated scroll for page/goto/minimap jumps (frame-driven by the
  display link, not a timer); optional smooth caret
  (`editor.caretAnimation`). Both respect "reduce motion".

---

## Track V — Views and navigation (P1)

### V-01 — Transient preview tabs [ST-NAV-01]
- Priority: P1 · State: `IN_PROGRESS`
- Done on main (#150): a transient preview tab in Goto Anything. Left: the
  sidebar single click, Find Results and references, per the scope below.
- Scope: one italic preview tab per pane for Cmd+P navigation, single click
  in the sidebar, Find Results jumps and references; it becomes permanent on
  edit, double click or Enter; Escape in Cmd+P restores the previous tab,
  carets and scroll.
- Acceptance: arrowing through 10 files in Cmd+P then Escape leaves the tab
  strip unchanged.

### V-02 — Syntax-colored minimap [ST-MAP-01]
- Priority: P1 · State: `DONE`
- Done on main (#155): syntax-colored word strokes keyed on the token
  generation (`minimap/colors.rs`).
- Scope: per-token micro-strokes colored from the active scheme, cached per
  line and invalidated with the token cache; folded lines hidden; one
  instanced draw.
- Acceptance: the minimap shows function structure and colors; frame budget
  holds on 50k lines.

### V-03 — Interactive minimap [ST-MAP-02]
- Priority: P2 · State: `DONE`
- Done on main (#155): draggable viewport box, git and bookmark marks.
- Scope: drag the viewport box to scroll continuously; theme-derived match
  ticks (not hardcoded gold), bookmarks, git change and diagnostic marks.

### V-04 — Tab drag acceptance [ST-TAB-02]
- Priority: P2 · State: `DONE`
- Done on main (#170): each split group has its own tab strip; dropping a
  tab on another group's strip moves it there.
- Scope: finish drag between panes; verify on a Mac.

### V-05 — Project symbol search timing [ST-NAV-03]
- Priority: P1 · State: `IN_PROGRESS` (carry over)
- Remaining: Cmd+Shift+R timing on a 50k-line project on gated hardware;
  reduced indexer thread priority; index unsaved buffers.

### V-06 — Find in Files remaining [ST-FIND-02]
- Priority: P1 · State: `IN_PROGRESS` (carry over)
- Remaining: frame budget in a real window on 5,000 files; add column/match
  ranges, whole word, context lines, result cap; search unsaved buffers;
  stop skipping non-UTF-8 files silently (report them).

---

## Track D — Visual design (P1)

*Lux is judged side by side with Sublime Text. Each item closes with a new
`docs/compare/` capture beside Sublime and Zed on the same fixture.*

### D-01 — Scope selectors and font styles (fixes D1)
- Priority: P1 · State: `OPEN`
- Scope: map tree-sitter captures to TextMate scope names
  (`variable.parameter`, `storage.type`, `support.type`,
  `constant.other.placeholder`, …) per grammar; match scheme rules with real
  scope-selector specificity instead of fixed buckets; carry `font_style`
  (italic, bold, underline) and `background` to the renderer; load italic
  and bold faces of the active family (synthetic oblique only as fallback).
- Acceptance: the Monokai capture matches Sublime's colors and italics on
  `monokai.rs` token for token.

### D-02 — UI typography (fixes D2)
- Priority: P1 · State: `OPEN`
- Scope: tabs, status bar, sidebar, goto rows and panels use the system UI
  face at the platform size; code, line numbers and code previews stay
  monospace.

### D-03 — Gutter layout (fixes D3, D4)
- Priority: P1 · State: `OPEN`
- Scope: right-aligned numbers with left/right padding, caret-line number
  highlighted from the scheme (`gutter_foreground_highlight`), fold markers
  in their own column shown on hover or for folded regions, git marks
  between numbers and text; indent guides start at the first indent level
  and use the scheme's `guide` / `active_guide` colors.

### D-04 — Overlay polish (rest of D5)
- Priority: P2 · State: `OPEN`
- Scope: density and icons are done (#163). Dim keybindings to the
  scheme's muted foreground; icons only where they carry information (file
  type, symbol kind).

### D-05 — Sidebar icons and states (fixes D6)
- Priority: P2 · State: `OPEN`
- Scope: a small bundled icon set (folder open/closed, common file types,
  generic file) tinted from the theme; hover, selection and focused-row
  treatment from the scheme; disclosure chevrons, not triangles.

### D-07 — No empty tab for a folder (fixes D9)
- Priority: P2 · State: `OPEN`
- Scope: `lux <folder>` and Open Folder show the sidebar and an empty
  editor well with no tab; the first file opened takes the first tab; Cmd+N
  still makes an Untitled tab.

### D-06 — Notices in-window (fixes D7)
- Priority: P2 · State: `OPEN`
- Scope: the title shows document and folder only; recovery, update and
  error notices are a dismissible in-window banner with actions
  (Restore / Discard).

---

## Track G — Git (P1)

### G-01 — Commit and staging panel
- Priority: P1 · State: `OPEN`
- Scope: a sidebar Git view listing staged/unstaged files with stage,
  unstage, discard (with confirmation); a commit message editor
  (subject/body, amend toggle); identity from git config; hooks are not run
  by gix — document that or run them through `git` (ADR).

### G-02 — Hunk actions and inline blame
- Priority: P1 · State: `OPEN` · Carries [ST-SIDE-03] remainder
- Scope: click a gutter mark for an inline diff popup with Revert/Stage
  Hunk; inline blame for the caret line (author, relative date, summary)
  toggled by setting; full blame view with authors and dates; decide and
  document whether unsaved edits color the tree row.

### G-03 — Side-by-side diff view
- Priority: P2 · State: `OPEN`
- Scope: file vs HEAD and staged vs HEAD in two synchronized panes reusing
  the split view, with hunk navigation.

### G-04 — Safety and compatibility
- Priority: P1 · State: `OPEN`
- Scope: refuse branch switch over uncommitted changes that would be
  overwritten; make stash compatible with `git stash` or remove it;
  remotes (fetch/pull/push) via the system `git` binary on a worker with an
  ADR, since gix push is limited.

---

## Track C — Configuration and keymaps (P1)

### C-01 — User keybindings file and contexts [ST-EXT-02]
- Priority: P1 · State: `OPEN`
- Scope: `keymap.user.jsonc` layered over the preset; evaluate `context`
  (`selection_empty`, `overlay_visible`, `auto_complete_visible`,
  `panel_has_focus`, `setting.*`, `selector` by scope); move the hardcoded
  keys in `lsp.rs` and `menu/chords.rs` into the keymap; "Keybindings" opens
  default and user side by side; conflict report in the palette.
- Acceptance: a Tab binding with `auto_complete_visible` only fires with the
  popup open.

### C-02 — Per-language, project and `.editorconfig` settings
- Priority: P1 · State: `OPEN`
- Scope: use the Default/User/Project/Folder/Language layers that already
  exist in `lux-config/src/layering`; wire `.editorconfig`; status bar shows
  the effective indentation and its source.

### C-03 — Side-by-side settings [ST-EXT-01]
- Priority: P2 · State: `OPEN`
- Scope: Cmd+, can open documented defaults (read-only) beside the user file
  in addition to the Settings page; hot reload on save; writes from the
  Settings page preserve JSONC comments (today `set_string_setting` deletes
  them).

### C-04 — `.sublime-build` and task files [ST-BUILD-01]
- Priority: P1 · State: `IN_PROGRESS`
- Done on main (#151): `.sublime-build` files with variables, variants and
  selectors, covered by app-level tests. Left: the interactive check in the
  macOS window before `DONE`.
- Scope: load `.sublime-build` from the project and user dirs (cmd, shell_cmd,
  file_regex, line_regex, working_dir, selector, env, variants, variables
  `${file}` `${file_path}` `${file_name}` `${file_base_name}` `${folder}`
  `${project_path}`); Build With picks variants; F4/Shift+F4 from
  `file_regex`.
- Acceptance: Cmd+B on a file with a compile error, then F4 lands on the
  error's file, line and column.

---

## Track T — Terminal and output (P1)

### T-01 — Event-driven terminal output (fixes F6)
- Priority: P0 · State: `DONE`
- Scope: the PTY reader thread calls the event-loop waker on output.
  (`visible_cells` buffer reuse moved to T-03.)
- Acceptance: `yes | head -100000` repaints continuously without input.

### T-02 — Build output panel [ST-BUILD-02]
- Priority: P1 · State: `DONE`
- Done on main (#153): build output dock with finish and cancel lines.
- Scope: a dedicated output panel separate from the terminal, error/warning
  coloring from `file_regex`, Cancel Build (`Ctrl+C` / menu) shows
  `[Cancelled]`, exit code and elapsed time.

### T-03 — Terminal polish
- Priority: P2 · State: `OPEN`
- Scope: true color, OSC 8 hyperlinks, bracketed paste, configurable
  scrollback, Cmd+click `file:line` opens in the editor; `visible_cells`
  fills a reused buffer instead of allocating rows every frame.

---

## Track X — Extensions (P1/P2)

### X-01 — Flag the plugin host (fixes F2 for now)
- Priority: P0 · State: `DONE`
- Done: every `plugin.*` command behind `experimental.plugins`; STATUS corrected. Sample install from bundle resources on a worker moved to X-02.
- Scope: every plugin command behind `experimental.plugins`; STATUS downgraded.

### X-02 — A real extension API (ADR first)
- Priority: P1 · State: `OPEN`
- Scope: WIT world with host imports: register commands, read buffer and
  selections, apply edits as one undo step, subscribe to events (save,
  open, selection change), show status messages and quick-pick lists.
  Extensions contribute themes, grammars, snippets and language-server
  definitions declaratively (Zed's model). Runs on a worker with fuel
  limits; compiled components cached. Install (including the samples, read
  from the app bundle, not `CARGO_MANIFEST_DIR`) runs on a worker.
- Acceptance: a sample extension that sorts imports runs from the palette
  and is undoable; a theme extension appears in the theme picker.

---

## Track P — Platforms (P1)

### P-01 — Windows and Linux as first-class
- Priority: P1 · State: `OPEN`
- Scope: Windows CI job (build, test, ConPTY tests); a menu for Linux and
  Windows (in-window menu bar or native via `muda`, ADR); verify IME,
  clipboard, file dialogs and fonts on each; STATUS columns filled from those
  runs.

### P-02 — macOS window polish [ST-MAC-02]
- Priority: P1 · State: `DONE`
- Done on main (#162, ADR 0021): unified title bar and native fullscreen.
  Not checked: inactive traffic lights on a light theme.
- Scope: transparent title bar with tabs inset after the traffic lights;
  native fullscreen; proxy icon; window tabbing off.

### P-03 — Font fallback verification [ST-MAC-01]
- Priority: P1 · State: `IN_PROGRESS`
- Done on main (#160): CoreText fallback faces resolved on a worker. Left:
  a pixel check of box drawing, CJK and emoji.
- Scope: coverage fallback exists; verify color emoji, CJK and box drawing at
  1× and 2×, then close or fix with CoreText/DirectWrite/fontconfig lookup.

### P-04 — i18n and RTL, real or removed
- Priority: P2 · State: `OPEN`
- Scope: either load UI strings from a catalog keyed by `chrome.locale` and
  use `lux_ui::rtl` in layout, or delete both and say so in STATUS.

---

## Track Q — Code health (continuous, P1)

### Q-01 — Break up `App` and `UiOverlays`
- Priority: P1 · State: `OPEN`
- Scope: extract cohesive sub-states (editor session, workspace, language
  services, panels) so no struct is at the 25-field cap; collapse the four
  copy-pasted LSP action functions into one request helper.

### Q-02 — Remove UI-thread I/O (fixes F6)
- Priority: P0 · State: `IN_PROGRESS`
- Guard: `crates/lux/clippy.toml` denies blocking `std::fs`/`Path` calls and
  `Buffer::open`/`save` in the app crate (CI runs clippy with `-D warnings`).
  A runtime panic guard cannot intercept `std::fs`, so the lint is the
  guard. Every remaining call carries `#[expect(clippy::disallowed_methods,
  reason = …)]`: worker, startup and CLI sites say so; UI-thread sites say
  "Q-02 debt" — `grep -rn "Q-02 debt" crates/lux/src` is the work left.
- Done (#174): install/uninstall CLI commands migrated to `ui_io` workers
  (`cli/install.rs`, `menu/mod.rs`); `InstallCommand`/`UninstallCommand`
  variants added to `ui_io::Done`; `conflict.rs` Compare/Reload guarded;
  `goto/search.rs` Goto Anything index guarded; `macros/macro_def.rs` save
  guarded; `project.rs` load/save guarded; `menu/recent.rs` load_disk
  guarded; `app_icon.rs` macOS AppKit icon read guarded.
- Rebase onto main (2026-11-30): main's #156-#158 moved the same work to
  workers with its own design (importers, conflict bar, build detection,
  session restore, Quick Switch Project), so this branch's versions were
  dropped and main's kept; every disk call left in the app crate runs on a
  worker or before the event loop. Not covered by the lint and still on
  the UI thread: Goto Anything builds the folder index
  (`goto/search.rs`, `WorkspaceIndex::build`) and Revert Hunk reads git
  and replaces the buffer outside the undo history (`git/mod.rs`,
  `revert_gutter_hunk`); the dropped commits had fixed both.
- Scope: `goto/search.rs` (`file@sym`, `file#term`), `conflict.rs`
  Compare/Reload, build detection `exists()`, settings importers — all
  through the existing worker + notification pattern (ADR 0017).
- Acceptance: a debug-build guard that panics on blocking fs calls from the
  UI thread, enabled in tests.

### Q-03 — Dead code and file sizes
- Priority: P2 · State: `OPEN`
- Scope: delete or use `lux-ui` `rtl`/`surfaces`/`motion`/`chrome`; remove the
  29 `#[allow(dead_code)]`; split files ≥ 550 lines before they block work.

### Q-04 — Real-server tests in CI
- Priority: P1 · State: `OPEN`
- Scope: a CI job that installs rust-analyzer (and one more server) and runs
  the ignored LSP tests; same for git and terminal integration tests.

---

## 2.0 release criteria

2.0 is tagged when all of these hold on macOS, and Windows/Linux rows in
STATUS are filled with what was verified there:

1. Track A done: no simulated surface, STATUS true.
2. Track B: H1–H6 within budget on the reference machine, gated (B-05).
3. L-01, L-02, L-03 done against real rust-analyzer and typescript servers.
4. T-01, Q-02 done: no polling, no UI-thread I/O.
5. V-01, V-02, C-01, C-02, C-04, G-01, G-02 done.
6. D-01, D-02, D-03 done, with fresh `docs/compare/` captures.
7. X-01 done (X-02 may ship as experimental).
8. `cargo run -p xtask` green; CHANGELOG and README promise nothing STATUS
   does not confirm.

## Still out of scope

Unchanged from `docs/NON-GOALS.md`: debugger/DAP, collaboration, hosted
marketplace, cloud sync, telemetry, AI features, notebooks, Lux-specific
refactorings, web build. Reopening any of them needs its own ADR and phase,
not a line here. Ideas go to `docs/IDEAS.md`.
