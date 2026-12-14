# Lux — Path to #1 (native ultra-fast code editor)

> Rewritten **2026-12-10** from a full competitive review (Sublime Text 4,
> Zed, Peeknext, Nova, Kate, CudaText, Lite XL, Neovim, Helix, VS Code as
> expectation baseline) plus a fresh audit of the Lux workspace (15 crates,
> `docs/STATUS.md`, `docs/PERFORMANCE.md`, `docs/NON-GOALS.md`, CI, LSP/Git/
> plugin/syntax paths). This file **replaces** the prior 2.0 backlog in full.
>
> Binding documents: [`CLAUDE.md`](CLAUDE.md), [`docs/NON-GOALS.md`](docs/NON-GOALS.md),
> [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md), [`docs/STATUS.md`](docs/STATUS.md),
> [`docs/adr/`](docs/adr/), [`docs/IDEAS.md`](docs/IDEAS.md).

---

## 0. Category and victory condition

### What “#1” means here

Lux’s category is **native, GPU-accelerated, privacy-first GUI code editors
optimized for editing feel and measured latency** — not Electron IDEs, not
terminal modals, not AI-first agents.

**Win when**, on the reference MacBook Pro M-series and with honest STATUS
rows for Windows/Linux:

1. **Feel:** multi-cursor, Goto Anything, splits, find/replace, and keymap
   presets match or beat Sublime Text 4 muscle memory.
2. **Intelligence:** LSP completion, hover, definition, references, rename,
   code actions, signature help, and format are first-class in the UI (Zed’s
   built-in language bar without Zed’s AI/collab).
3. **Speed:** every budget in `docs/PERFORMANCE.md` holds end-to-end in the
   running app on gated hardware — cold start, key→pixel, scroll, huge files.
4. **Honesty:** no simulated command, no STATUS overclaim, no I/O on the UI
   thread, no polling (golden rules 1, 5, 6, 8).
5. **Platforms:** macOS remains the craft flagship; Windows and Linux are
   verified first-class peers with CI evidence in STATUS.
6. **Extensibility:** a real WASM plugin surface (themes, grammars, commands,
   LSP defs) that is safe by default — without a hosted marketplace
   (non-goal).

Out of scope forever until an ADR reopens them (see §9): DAP/debugger,
real-time collaboration, AI assistants, telemetry, cloud sync, hosted
marketplace, notebooks, browser/WASM build.

### How to work this backlog

1. Order: **P0 → P1 → P2**. Within a priority, tracks assume earlier tracks
   where noted.
2. One item ≈ one PR (or a short stack). Conventional Commits; `main` green.
3. Done = verified in the running app **and** STATUS updated.
4. Can’t reach the target → stop, write it up (rule 10), park partial work
   behind `experimental.*`.
5. States: `OPEN` · `IN_PROGRESS` · `BLOCKED` · `DONE`.

---

## 1. Competitive deep dive (2026-12)

Sources: product docs and compare pages (Zed↔Sublime/VS Code, May 2026),
independent latency/large-file benches (Peeknext, MakeUseOf Jul 2026),
Sublime LSP/Package Control docs, Helix/Neovim 2026 comparisons, Kate /
CudaText / Lite XL / Nova / Peeknext feature pages, and Lux’s own STATUS +
code.

### 1.1 Competitor map

| Competitor | Positioning | Lux must beat them on | Lux must not chase |
|---|---|---|---|
| **Sublime Text 4** | Legendary editing feel, Package Control, paid | Startup/latency honesty, multi-cursor parity, Goto Anything, project search, minimap readability, keymap contexts, `.sublime-build` | Proprietary package ecosystem breadth |
| **Zed** | Rust+GPU, built-in LSP/Git/terminal, AI+collab | Editing latency with LSP on, outline/breadcrumbs, structural selection, tree-sitter depth, cross-platform maturity | AI agents, multiplayer, DAP (non-goals) |
| **Peeknext** | Mac-native C++, measured huge-file king | Open/edit millions of lines with syntax + low p95 latency | Local AI (non-goal); Mac-only is narrower than Lux’s roadmap |
| **Nova** | Polished paid macOS IDE-editor | Native chrome craft, extensions that feel first-party | Paid lock-in; Mac-only |
| **Kate** | Free cross-platform “almost IDE” | Cross-platform shipping, LSP+projects+terminal without bloat | DAP, 300+ languages as a vanity metric |
| **CudaText** | Pascal native, 300+ lexers, Python plugins, hex/huge binary | Lexers/language count, binary/hex unlimited files, plugin manager UX | Retro UI; Python host model |
| **Lite XL** | Tiny footprint, Lua plugins | Binary size / idle RSS narrative | Becoming a barebones sandbox |
| **Neovim / Helix** | Terminal modal excellence | Keyboard-first density, tree-sitter textobjects, zero-config language map (Helix) | Modal-only UX; TUI-only |
| **VS Code** | Expectation baseline (extensions, LSP UX) | Completion/rename/actions UX quality, settings discoverability | Extension marketplace breadth, Electron memory |

### 1.2 Feature matrix (Lux vs leaders)

Legend: ✅ strong · ~ partial · ❌ missing · ◐ non-goal (parked)

| Capability | Sublime | Zed | Peeknext | Lux (STATUS 2026-12) |
|---|---|---|---|---|
| Cold start / typing latency (claimed/measured) | ✅ legendary | ✅ native Rust | ✅ published benches | ~ component passes; e2e budgets not gated |
| Multi-cursor / box / Cmd+D family | ✅ | ✅ | ✅ | ✅ |
| Goto Anything (`:` `@` `#`) | ✅ | ~ | ✅ | ✅ (+ transient preview partial) |
| Splits + cloned views | ✅ | ✅ | ✅ | ✅ |
| Syntax-colored minimap + drag | ✅ | ~ | ✅ | ✅ |
| Find in files streaming | ✅ | ✅ (multibuffer) | ✅ | ✅ (polish left) |
| LSP diagnostics | via package | ✅ | ❌ (local AI instead) | ✅ |
| LSP completion / hover / def / refs | via package | ✅ | buffer-word | ~ (completion polish, refs UI gaps) |
| Rename / code actions / signature / inlays | via package | ✅ | ❌ | ❌ in UI (`lux-lsp` has them headless) |
| Outline + breadcrumbs | goto symbol | ✅ | outline | ❌ |
| Tree-sitter injections | sublime-syntax embeds | ✅ | limited | ❌ |
| Structural expand/shrink | partial | ✅ | ~ | ~ expand-to-scope only |
| Git gutter + staging UI | Sublime Merge | ✅ | ~ | ~ (gutter/commit prompt yes; panel depth open) |
| Terminal PTY | ❌ | ✅ | shell cmds | ✅ |
| Build systems | `.sublime-build` | tasks | shell | ~ (loader yes; interactive verify open) |
| User keymap + `when` contexts | ✅ | ✅ | ✅ | ~ (`when` parsed, not fully evaluated) |
| Per-language / `.editorconfig` | ✅ | ✅ | ✅ | ~ layers exist; wiring incomplete |
| Huge files (millions of lines) | ✅ | weak at 5M+ | ✅ leader | ~ detect only; enforcement deferred |
| Plugin / extension API | Python + PC | WASM growing | Python scripts | ~ empty Linker; experimental flag |
| Debugger / AI / collab | packages / no / no | ✅ / ✅ / ✅ | no / local AI / no | ◐ / ◐ / ◐ |
| Windows + Linux verified | ✅ | ✅ | Mac only | ❌ STATUS: macOS only fully verified |
| Zero telemetry | paid privacy | open | ✅ | ✅ (hard non-goal) |

### 1.3 What each competitor teaches Lux

**Sublime Text 4**
- Editing is a craft: selection algebra, marks, jump history, incremental
  find (`Cmd+I`), preserve-case replace, column rulers, whitespace modes.
- Chrome typography: UI face for chrome, mono only for code.
- Scope selectors + italics/bold make themes look “real.”
- Package Control’s trust model and discoverability set the bar for any
  local plugin install UX (even without a hosted market).

**Zed**
- Language intelligence is table stakes, not a package.
- Outline, breadcrumbs, structural selection, and semantic tokens are the
  difference between “text editor with LSP” and “code editor.”
- GPUI proves GPU UI can feel native; Lux’s custom wgpu path must match
  that polish without adopting Zed’s product surface (AI/collab/DAP).

**Peeknext**
- Publishes reproducible typing-latency and large-file numbers. Lux’s
  marketing claims must be gated the same way (`PERFORMANCE.md` + B-05).
- Million-line editing with syntax is a category-defining wedge.

**Nova**
- macOS craftsmanship (title bar, materials, extension polish) is a
  differentiator Lux already started (ADR 0024/0025) and must finish.

**Kate / CudaText / Lite XL**
- Cross-platform honesty beats Mac-only excellence for “#1” claims.
- Language breadth (CudaText 300+ lexers) and tiny RSS (Lite XL) are
  narrative weapons — Lux needs golden tokens for all grammars and idle
  RSS < 150 MB with 10 tabs.

**Neovim / Helix**
- Batteries-included language maps and selection-first editing density.
- Lux should steal Helix’s “server mapped per language, zero ceremony”
  for L-06 defaults — without becoming modal.

**VS Code (baseline only)**
- Users expect completion that replaces the prefix, lightbulb actions,
  Problems panel navigation, format-on-save, and settings search. Match
  the *UX contracts*, not the architecture.

### 1.4 Lux’s current edge (keep and amplify)

- Rust workspace with hard core/UI isolation and limit scripts.
- Real PTY, in-process `gix`, tree-sitter, wgpu atlas, AccessKit on macOS.
- Sublime/VS Code/JetBrains keymap presets and settings importers.
- Zero telemetry as architecture, not a toggle.
- Honest experimental flag for plugins.
- 20 curated themes with WCAG AA checks; Retina screenshot discipline.

### 1.5 Lux’s current deficits (must close to lead)

1. **E2E performance not gated** — budgets exist; cold start / key→pixel /
   huge-file / scroll still fail or are unproven on gated hardware.
2. **Language UX unfinished** — `lux-lsp` is rich; UI still partial
   (completion polish, rename/actions/signature/inlays absent).
3. **Platforms** — Linux packages build; Windows MSI is out of CI; STATUS
   marks Linux/Windows ❌ for almost all desktop rows.
4. **Huge files** — Peeknext/Sublime win this narrative today.
5. **Plugin host** — wasmtime Linker empty; guests can only `run() -> u32`.
6. **Visual parity** — scope selectors, italics, gutter, UI typography lag
   Sublime side-by-side captures.
7. **Config depth** — user keymap contexts and layered per-language
   settings not fully wired.
8. **Remaining UI-thread / polling debt** — Goto Anything index paths,
   git revert hunk, `git/live.rs` sleep, etc. (see §7).

---

## 2. Source audit — internal findings (2026-12-10)

Evidence sampled from the working tree (not the Nov 2026 TODO narrative).

### 2.1 Architecture health (good)

- `./scripts/check-limits.sh` green (≤600 lines / ≤25 fields).
- 15 crates, ~582 `.rs` files, 26 ADRs — layering matches
  `docs/ARCHITECTURE.md`.
- Track A truth pass largely landed: git commit uses `user.name` /
  `user.email` + message prompt; plugins gated; STATUS compacted.
- LSP session binding is real (`LspState::session` / `sync` / `bindings`);
  F1 “dead session” finding is **obsolete**.
- Incremental syntax (`lux-syntax` mirror / tree_diff / intern) is in flight
  with allocation tests; B-01 still open on error-recovery cost.

### 2.2 Critical gaps (code)

| ID | Finding | Evidence | Track |
|---|---|---|---|
| AF-01 | Plugin `Linker` empty; host I/O stubs return `Unimplemented` | `crates/lux-plugin/src/host.rs` | X-02 |
| AF-02 | LSP rename / code actions / signature / inlays exist in `lux-lsp` but not wired in `crates/lux/src/lsp` | STATUS rows ❌/~; no UI modules | L-03, L-05 |
| AF-03 | Completion: buffer-word fallback marked `dead_code`; popup merge incomplete | `lsp/auto_complete.rs` | L-02 |
| AF-04 | Format applies outside undo contract (STATUS) | STATUS LSP formatting ~ | L-04 |
| AF-05 | Tree-sitter golden tokens 27/54; no injections module | STATUS; `lux-syntax` sources | L-07 |
| AF-06 | Huge-file detect without streaming edit path | `lux-core/src/huge_file.rs`; STATUS ~ | B-03 |
| AF-07 | UI-thread / sync FS debt still annotated | Resolved in Q-02 (`goto/worker.rs`, `git/snapshot.rs`, `menu/recent.rs`, `ui_io::assert_off_ui_thread`) | Q-02 |
| AF-08 | `git/live.rs` uses `thread::sleep` | Resolved in Q-02 (replaced test sleep with `Condvar` gate) | G / Q |
| AF-09 | `unimplemented!()` arms in git/conflict/about paths | `git/mod.rs`, `conflict.rs`, `about.rs` | Q-03 / G |
| AF-10 | `when` clauses on keymaps not fully evaluated in dispatch | config has `when`; C-01 still open | C-01 |
| AF-11 | `lux-ui` RTL / i18n catalog unused in painted strings | STATUS i18n/RTL ❌ | P-04 |
| AF-12 | Windows absent from CI; Linux behavioral STATUS ❌ | `.github/workflows/ci.yml`; STATUS header | P-01 |
| AF-13 | Real-server LSP tests not required in CI | ignored tests; Q-04 | Q-04 |
| AF-14 | Dead-code expects clustered in menu/LSP/autocomplete | `rg allow/expect(dead_code)` | Q-03 |
| AF-15 | Syntax worker error-recovery path can explode latency | Resolved by B-01 / ADR 0027 (error-anchored `tree_diff` + 250 ms parse timeout keeping last-good colors) | B-01 (`DONE`) |

### 2.3 Performance audit snapshot

- Documented budgets: cold start <150 ms, key→pixel p99 <8 ms, scroll
  frame ≤16 ms, 100 MB open <1 s & RSS <3×, idle RSS <150 MB / 10 tabs.
- Historical e2e miss (macOS CI run cited in prior backlog): cold start
  ~706 ms, key→pixel p99 ~28.8 ms, 100 MB ~9 s, scroll ~51.6 ms — **must
  be re-measured** after B-01/B-02; do not treat component benches as
  product proof.
- `macos-perf.yml` / `h2-present.yml` exist; gating on quiet hardware
  (B-05) is still the missing institutional control.

### 2.4 Product honesty audit

- STATUS correctly marks Linux/Windows mostly ❌ and LSP advanced rows ❌.
- Experimental plugins flagged — good.
- Remaining honesty risks: marketing numbers on README/site must track
  the latest gated PERFORMANCE rows; incomplete completion UX must not be
  sold as “Zed-grade LSP.”

---

## 3. Track B — Performance (P0) — category foundation

### B-01 — Incremental highlighting under error recovery
- Priority: P0 · State: `DONE`
- Scope: replaced whole-tree `Tree::changed_ranges` fallback with
  error-anchored `tree_diff::changed_spans`; reused `QueryCursor` per
  `Document`; added optional parse/query timeout keeping shifted last-good
  colors and folds (`DEFAULT_INCREMENTAL_PARSE_TIMEOUT = 250 ms` on
  `BackgroundHighlighter`, ADR 0027).
- Evidence: 20k-line Rust keystroke reparse+highlight measured **1.64 ms**
  (normal) and **1.78 ms** (transient syntax error) vs < 2 ms budget
  (`phase3_budgets`, see `docs/PERFORMANCE.md`); 200-seed × 5-language fuzz
  tests (`incremental_tests`) confirm incremental tokens/folds ≡ full
  highlight, plus dedicated distant-error and parse-timeout recovery tests.

### B-02 — No whole-buffer copies on the edit path
- Priority: P0 · State: `DONE` (carry verification)
- Re-verify allocation tests still green after L-02/L-03 land; keep git
  gutter / Markdown preview copies off the keystroke path (see B-04).

### B-03 — Huge files (beat Peeknext/Sublime narrative)
- Priority: P0 · State: `OPEN`
- Scope: chunked worker load; first screen before full decode; editable
  past 10 MB; syntax off over threshold; incremental line index; peak RSS
  < 3×; binary/hex read-only viewer for non-text (CudaText parity wedge).
- Acceptance: 100 MB < 1 s to first frame; typing works; published receipt
  beside Sublime/Zed/Peeknext method.

### B-04 — Cold start and scroll
- Priority: P0 · State: `OPEN`
- Scope: defer grammars/themes/session/git/watchers until after first
  frame; inactive split panes highlight on worker; bound glyph/minimap
  work while scrolling; stop Markdown full reparse every frame; never
  `recv` the first parse on the UI thread.
- Acceptance: cold start < 150 ms; no scroll frame > 16 ms on 50k lines.

### B-05 — Gate budgets on repeatable hardware
- Priority: P0 · State: `OPEN`
- Scope: self-hosted macOS runner or committed manual protocol; run
  `check-bench-regression.sh`; same harness times Sublime and Zed for a
  public comparison table on the site.
- Acceptance: a failed budget fails the job.

### B-06 — Idle RSS and binary size narrative
- Priority: P1 · State: `OPEN`
- Scope: idle RSS < 150 MB with 10 tabs; compressed desktop binary < 40 MB;
  document vs VS Code / Zed / Lite XL in PERFORMANCE.md.

---

## 4. Track L — Language intelligence (P0/P1) — beat Zed’s editor core

### L-01 — LSP session wiring
- Priority: P0 · State: `DONE`
- Keep regression tests; expand Q-04 CI.

### L-02 — Completion that feels native
- Priority: P0 · State: `DONE`
- Done: live fuzzy-filtered completion popup (`lux-search::fuzzy::rank_by` with
  match highlights and viewport clamping/flipping); lazy `completionItem/resolve`
  documentation card off the UI thread; offline buffer-word fallback wired with
  case preservation and zero `dead_code` expects (closes AF-03); server
  `triggerCharacters` support; Replace vs Insert modes (`editor.completionMode` +
  `Shift+Tab`/`Shift+Enter` + `InsertReplaceEdit`); atomic undo-safe acceptance
  including `textEdit`, `additionalTextEdits`, and snippet expansion.
- Evidence: `crates/lux/src/lsp/completion_tests.rs`, `crates/lux-lsp/src/completion.rs`.

### L-03 — References, rename, code actions, signature help
- Priority: P0 · State: `OPEN`
- Scope: references results list + F4; rename preview of `WorkspaceEdit`;
  gutter lightbulb + Cmd+.; signature help while typing args;
  `workspace/applyEdit`; every edit through undo history.
- Acceptance: rename across 3 Rust files; undo restores all; verified with
  rust-analyzer **and** typescript-language-server.

### L-04 — Formatting
- Priority: P1 · State: `OPEN`
- Scope: format doc/selection with tab/editorconfig options; format on
  save; one undo step; never replace the buffer outside history.

### L-05 — Inlay hints and semantic tokens
- Priority: P2 · State: `OPEN`
- Scope: dimmed virtual text that does not shift caret math; semantic
  tokens over tree-sitter, off by default per language.

### L-06 — User-configurable language servers (Helix-grade defaults)
- Priority: P1 · State: `OPEN`
- Scope: `lsp.servers` settings; multiple servers per language; watched
  files; workspace symbols in Goto; status/restart commands; curated
  default map for popular languages (install instructions, not bundling
  Node runtimes without ADR).

### L-07 — Tree-sitter depth
- Priority: P1 · State: `OPEN`
- Scope: injections (HTML↔JS/CSS, Markdown fences, template strings);
  `folds.scm` / `indents.scm` / `locals.scm`; golden tokens for **all**
  bundled grammars (27 → 54+).
- Acceptance: fenced Rust in Markdown highlights as Rust.

### L-08 — Structural selection and navigation
- Priority: P1 · State: `OPEN`
- Scope: expand/shrink by syntax node (Zed Alt+Up/Down); sibling moves;
  select enclosing brackets/tags.

### L-09 — Outline and breadcrumbs
- Priority: P1 · State: `OPEN`
- Scope: clickable breadcrumbs; outline sidebar following caret;
  tree-sitter first, `documentSymbol` when available.

### L-10 — Problems UX parity
- Priority: P1 · State: `OPEN`
- Scope: keyboard nav, severity filters, “next problem in file,” status
  bar counts clickable into the panel (VS Code contract).

---

## 5. Track E — Editing parity (P1) — beat Sublime muscle memory

### E-01 — Expose core text operations
- Priority: P1 · State: `OPEN`
- Sort / Reverse / Unique / Shuffle; case transforms; snake/camel/kebab;
  Wrap Paragraph; Join; tabs↔spaces; line-ending conversion — palette,
  menu, keymap.

### E-02 — Jump history and marks
- Priority: P1 · State: `OPEN`
- Jump Back/Forward across files; Sublime marks (`Cmd+K Space`, select to
  mark, swap).

### E-03 — Whitespace and visual aids
- Priority: P1 · State: `OPEN`
- `editor.renderWhitespace` modes; trailing whitespace highlight;
  per-language rulers.

### E-04 — Incremental find and quick find
- Priority: P2 · State: `OPEN`
- Cmd+I, Cmd+E / Cmd+Shift+E, Alt+F3 / Ctrl+Cmd+G.

### E-05 — Smooth scrolling and caret animation
- Priority: P2 · State: `OPEN`
- Display-link driven; respect reduced motion.

### E-06 — Snippets ecosystem
- Priority: P2 · State: `OPEN`
- User/project snippet files; Tab-trigger discoverability; HTML/CSS
  convenience without becoming an IDE.

---

## 6. Track V — Views and navigation (P1)

### V-01 — Transient preview tabs everywhere
- Priority: P1 · State: `DONE`
- Done: Goto Anything, sidebar single-click, Find Results (F4/Shift+F4/panel
  clicks), and LSP references all reuse the window's single transient
  preview tab; Escape restores previous tab/carets/scroll; editing or
  double-clicking promotes to a permanent tab (`v01_preview_tests`).

### V-02 / V-03 — Minimap
- Priority: P1 · State: `DONE` (syntax color + drag)
- Keep frame budget under B-04 load.

### V-05 — Project symbol search timing
- Priority: P1 · State: `DONE`
- Cmd+Shift+R indexes unsaved (untitled and dirty) buffers off the UI
  thread (`lux-workspace::SymbolIndexer::index_unsaved`, `goto/symbols.rs`);
  background indexer runs at lowered OS thread priority (`QOS_CLASS_UTILITY`
  on macOS, `setpriority` on Linux, `THREAD_PRIORITY_BELOW_NORMAL` on
  Windows); verified on a 50k-line multi-file Rust fixture
  (`fifty_thousand_line_project_indexes_and_searches_within_budget`).

### V-06 — Find in Files completeness
- Priority: P1 · State: `DONE`
- Done: match columns, whole-word matching, context lines with hunk
  separators, result cap, search across unsaved/untitled buffers,
  non-UTF-8 file reporting in Find Results footer, and frame-budgeted
  streaming across 5k files (`lux-search` + `find_in_files_v06_tests`).

### V-07 — Multibuffer / multi-file edit surface (Zed-inspired, scoped)
- Priority: P2 · State: `OPEN`
- Optional results buffer that supports multi-file edits as one undo
  group — ADR required; do not fake it.

### V-08 — Distraction-free and zen polish
- Priority: P2 · State: `OPEN`
- Match Nova/Sublime focus modes: chrome fade, centered column, typewriter
  scrolling option.

---

## 7. Track D — Visual design (P1) — win side-by-side screenshots

Each item closes with a fresh `docs/compare/` capture vs Sublime and Zed.

### D-01 — Scope selectors and font styles
- Priority: P1 · State: `OPEN`
- Real TextMate-style specificity; `font_style` italic/bold/underline;
  load real italic/bold faces (synthetic fallback only).

### D-02 — UI typography
- Priority: P1 · State: `OPEN`
- System UI face for tabs, status, sidebar, goto, panels; mono for code
  only.

### D-03 — Gutter layout
- Priority: P1 · State: `OPEN`
- Right-aligned numbers, padding, caret-line highlight, fold column,
  git marks between numbers and text; indent guides not reading as carets.

### D-04 — Overlay polish
- Priority: P2 · State: `OPEN`
- Dim keybindings; informative icons only; selected-row action footer
  (Zed-like).

### D-05 — Sidebar icons and states
- Priority: P2 · State: `OPEN`
- Bundled file/folder icons; hover/selection/focus from scheme.

### D-06 — Notices in-window
- Priority: P2 · State: `OPEN`
- Title = document + folder only; recovery/errors as dismissible banners.

### D-07 — No empty Untitled tab on Open Folder
- Priority: P2 · State: `OPEN`

### D-08 — Theme fidelity pack
- Priority: P2 · State: `OPEN`
- Re-bless popular schemes after D-01; pixel diffs in CI for fixtures.

---

## 8. Track G — Git (P1)

### G-01 — Staging panel + commit editor
- Priority: P1 · State: `OPEN`
- Staged/unstaged list; discard confirm; subject/body; amend; hooks policy
  ADR (gix vs system `git`).

### G-02 — Hunk actions and inline blame
- Priority: P1 · State: `OPEN`
- Inline diff popup Revert/Stage; caret-line blame; full blame view.

### G-03 — Side-by-side diff
- Priority: P2 · State: `OPEN`
- File vs HEAD / staged vs HEAD; hunk navigation.

### G-04 — Safety and remotes
- Priority: P1 · State: `OPEN`
- Refuse destructive branch switches; stash compatibility; fetch/pull/push
  via system `git` on a worker (ADR); replace `git/live.rs` sleep with
  event-driven updates.

### G-05 — Conflict completeness
- Priority: P1 · State: `OPEN`
- Resolve rename and delete/modify conflicts (STATUS limitation); remove
  `unimplemented!()` arms or hide UI.

---

## 9. Track C — Configuration (P1)

### C-01 — User keybindings + evaluated contexts
- Priority: P1 · State: `OPEN`
- `keymap.user.jsonc`; evaluate `when` (`selection_empty`,
  `overlay_visible`, `auto_complete_visible`, …); move hardcoded LSP/menu
  chords into keymap; conflict report.

### C-02 — Per-language / project / `.editorconfig`
- Priority: P1 · State: `OPEN`
- Wire existing layering; status bar shows indent source.

### C-03 — Side-by-side settings + JSONC comment preserve
- Priority: P2 · State: `OPEN`

### C-04 — Build systems interactive verify
- Priority: P1 · State: `DONE`
- Verified Cmd+B → F4 / Shift+F4 in a real macOS window (`scripts/build-f4-e2e.sh`, `macos-ui-suite.sh`); fixed macOS menu bar `F4`/`Shift+F4` routing to build errors, editor focus return on jump, lexical `./` path tab reuse, and viewport resize on build dock open.

### C-05 — Settings search and migration UX
- Priority: P2 · State: `OPEN`
- Fuzzy settings search (VS Code contract); importer coverage tests for
  real VS Code / Sublime user files.

---

## 10. Track T — Terminal and tasks (P1/P2)

### T-01 / T-02 — Event-driven PTY + build panel
- State: `DONE` — protect with regression tests.

### T-03 — Terminal polish
- Priority: P2 · State: `OPEN`
- True color, OSC 8, bracketed paste, configurable scrollback, Cmd+click
  `file:line`, reuse `visible_cells` buffer.

### T-04 — Task profiles
- Priority: P2 · State: `OPEN`
- Named tasks beyond `.sublime-build`; problem matchers; parallel tasks
  without becoming a full task runner IDE.

---

## 11. Track X — Extensions (P1) — without a marketplace

### X-01 — Experimental gate
- State: `DONE`

### X-02 — Real WIT/plugin API
- Priority: P1 · State: `OPEN`
- Host imports: commands, buffer R/W as one undo step, events, quick-pick,
  status; declarative themes/grammars/snippets/LSP defs; fuel + grants;
  install from bundle on worker; sample “sort imports” extension.
- Acceptance: sample runs from palette; theme extension appears in picker.

### X-03 — Local extension manager UX
- Priority: P2 · State: `OPEN`
- Install/enable/disable from disk/URL with trust prompts; no remote
  discovery index (non-goal). Document Package Control → Lux migration
  patterns.

---

## 12. Track P — Platforms and accessibility (P0/P1)

### P-01 — Windows and Linux first-class
- Priority: P0 · State: `OPEN` (for a credible #1 claim)
- Windows CI (build/test/ConPTY); Linux behavioral STATUS fills; menus
  (muda or in-window, ADR); IME/clipboard/dialogs/fonts verified.

### P-02 — macOS craft
- Priority: P1 · State: `DONE` (unified title bar / fullscreen)
- Verify inactive traffic lights on light themes; proxy icon polish.

### P-03 — Font fallback
- Priority: P1 · State: `DONE`
- Pixel-checked box drawing, CJK (Han/kana/Hangul), color emoji (including variation selectors), and dynamic CoreText fallback at 1× and 2× on dark (system SF Mono) and light (bundled JetBrains Mono) themes (`scripts/font-fallback.sh`, `scripts/font_fallback_pixels.py`, `macos-ui-suite.sh`, `font::fallback::tests::box_drawing_cjk_and_emoji_rasterize_cleanly_at_1x_and_2x`).

### P-04 — i18n and RTL: ship or delete
- Priority: P2 · State: `OPEN`
- Wire `Locale` catalog into painted strings + `lux_ui::rtl`, or remove
  dead modules and correct STATUS/IDEAS.

### P-05 — Accessibility depth
- Priority: P1 · State: `OPEN`
- VoiceOver regression suite; NVDA/Orca plans for P-01; high-contrast and
  reduced-motion audits on all 20 themes.

### P-06 — Auto-update honesty
- Priority: P2 · State: `OPEN`
- Wire `lux-pack` verification into the update path or remove UI promises.

### P-07 — Mobile capability profile (later phases)
- Priority: P2 · State: `OPEN`
- UIKit/JNI backends per ADR 0004/0006 — editor+Git+syntax only; no fake
  terminal/LSP UI on iOS.

---

## 13. Track Q — Code health (continuous)

### Q-01 — Break up god-adjacent state
- Priority: P1 · State: `OPEN`
- Extract cohesive sub-states before any struct sits at the 25-field cap;
  collapse duplicated LSP request helpers.

### Q-02 — Eliminate remaining UI-thread I/O / polling
- Priority: P0 · State: `DONE`
- Workerized Goto Anything candidate walk and off-tab `file@symbol` /
  `file#term` search (`goto/worker.rs`); moved `revert_gutter_hunk` off
  the UI thread and into undo history (`git/snapshot.rs`, `git/job.rs`);
  moved `menu/recent.rs` initial load onto `lux-recent`; purged `Q-02`
  debt expects; replaced `git/live.rs` test sleep with a `Condvar` gate;
  added debug/test UI-thread FS panic guard (`ui_io::enter_ui_thread` /
  `assert_off_ui_thread`).

### Q-03 — Dead code, `unimplemented!`, file pressure
- Priority: P2 · State: `OPEN`
- Use or delete rtl/surfaces/motion leftovers; clear dead_code expects;
  split files approaching 550+ lines; replace or hide `unimplemented!`
  arms in git/conflict/about.

### Q-04 — Real integration tests in CI
- Priority: P1 · State: `OPEN`
- Install rust-analyzer (+ one JS/Python server); run ignored LSP tests;
  git/terminal integration where feasible.

### Q-05 — Dependency and supply-chain hygiene
- Priority: P2 · State: `OPEN`
- Keep `cargo deny` green; wasmtime pin policy; grammar vendor audit
  (`lux-syntax/vendor/SOURCES.md`); reproducible release builds.

### Q-06 — Docs/STATUS/README/site single source of truth
- Priority: P1 · State: `OPEN`
- Automated check that README/site performance claims ⊆ PERFORMANCE.md ⊆
  STATUS evidence; bilingual guide drift checks.

### Q-07 — Internal API consistency
- Priority: P2 · State: `OPEN`
- One position/encoding story (bytes/chars/UTF-16) documented; shared
  apply-edit path for LSP format/rename/actions; shared overlay motion.

---

## 14. Track M — Distribution, trust, and adoption (P1)

### M-01 — Windows release in CI
- Priority: P1 · State: `OPEN`
- Signed MSI (or documented equivalent) beside macOS DMG and Linux deb.

### M-02 — Linux desktop integration
- Priority: P1 · State: `OPEN`
- `.desktop`, icon, MIME, Flatpak/AppImage evaluation ADR; Wayland/X11
  smoke tests.

### M-03 — Onboarding
- Priority: P1 · State: `OPEN`
- First-run: keymap preset picker, font, theme, import from VS
  Code/Sublime; “10 seconds to muscle memory” checklist in guides.

### M-04 — Competitive benchmark page
- Priority: P1 · State: `OPEN`
- Public, reproducible methodology vs Sublime/Zed/Peeknext/VS Code on the
  site — numbers only from B-05 receipts.

### M-05 — Contributor / plugin docs
- Priority: P2 · State: `OPEN`
- Finish `docs/plugins/API.md` against X-02; example repo; ADR index
  readability pass.

---

## 15. Priority roadmap (suggested sequencing)

```
Phase α (truth + speed):     Q-02, B-01, B-04, B-05, B-03, P-01(start)
Phase β (language editor):   L-02, L-03, L-04, L-06, L-09, L-10, Q-04
Phase γ (Sublime craft):     D-01..D-03, E-01..E-03, V-01, V-05, V-06, C-01, C-02
Phase δ (git + build):       G-01..G-05, C-04, T-03
Phase ε (extensibility):     X-02, X-03, L-07, L-08, L-05
Phase ζ (platforms + love):  P-01 finish, P-03..P-06, M-01..M-04, B-06
```

---

## 16. Release criteria — “Lux is #1 in category”

Tag a leadership release only when **all** hold:

1. **P0 tracks green:** B-01, B-03, B-04, B-05, L-02, L-03, Q-02, P-01
   STATUS columns filled with verified evidence for macOS **and** at least
   one of Windows/Linux at feature parity for Core editing + LSP + Git +
   Terminal.
2. **Performance:** H-budgets in PERFORMANCE.md pass on gated hardware;
   public comparison table published (M-04).
3. **Language:** completion, hover, definition, references, rename, code
   actions, format verified against rust-analyzer and one web stack server.
4. **Editing/visual:** D-01..D-03 and E-01..E-02 done with compare
   captures; V-01 complete.
5. **Git:** G-01 and G-02 done; no simulated git identity or messages.
6. **Extensions:** X-02 usable behind `experimental.plugins` or promoted
   with STATUS honesty.
7. **Honesty:** `cargo run -p xtask` green; README/site ⊆ STATUS;
   NON-GOALS untouched without ADR.
8. **Independent narrative:** can open a ≥100 MB / ≥1M-line file and remain
   editable with documented latency — closing the Peeknext/Sublime gap.

---

## 17. Explicitly out of scope (do not add here)

From [`docs/NON-GOALS.md`](docs/NON-GOALS.md) — park in
[`docs/IDEAS.md`](docs/IDEAS.md) only:

- Debugging / DAP / breakpoints / call stacks
- Real-time collaboration / presence / follow mode
- Hosted, signed, remotely discoverable marketplace
- Cloud settings sync / accounts / login
- Telemetry (even opt-in)
- AI assistants / model autocomplete / integrated chat
- Notebooks / data preview / DB clients
- Lux-specific refactorings beyond LSP
- Web / WASM-in-browser editor

Competitor features in those rows are **not** deficits for Lux’s #1 claim
in this category; chasing them repeats the lux-edit failure mode
(ADR 0001).

---

## 18. Assumptions for the reader

- “#1” is defined in §0 (native ultra-fast GUI code editor), not “most
  features of VS Code/Zed.”
- macOS remains the craft reference; Windows/Linux must become evidence-
  backed peers before leadership marketing.
- Prior TODO items marked `DONE` were re-audited; obsolete findings (dead
  LSP session, fake git identity) were dropped. Open items were refreshed
  against the 2026-12 tree and competitor landscape.
- Re-measure all PERFORMANCE claims before quoting them externally; some
  historical failures may already be improved by B-01/B-02 work.
