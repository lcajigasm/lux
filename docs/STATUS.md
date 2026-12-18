# Status

> Source of truth for what actually works, per platform (golden rule #8).
> Updated in the same PR that changes behavior. The README promises nothing
> this file does not confirm.

Legend: ✅ works · ❌ not implemented · `~` partial or awaiting platform verification

**macOS** has the broadest desktop test coverage.
**Linux / Windows** — headless tests and cross-compilation alone do not establish GUI parity.
Marked `~` (partial) where code is platform-specific and present, or `❌` where only headless
crates exist without desktop integration. See the [mobile device matrix](MOBILE.md).

See [development verification](VERIFICATION.md) for the current test results and limitations.
See [status-history.md](status-history.md) for the chronological build log and phase notes.

---

## Core editing

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Buffer load/save (atomic + backup) | ✅ | ❌ | ❌ | `crates/lux-core` tests; `lux-core-cli` harness |
| EOL / indent / encoding detection | ✅ | ❌ | ❌ | `lux-core::encoding` tests |
| Positions & selections (byte/char/col, grapheme-aware) | ✅ | ❌ | ❌ | `lux-core` position/selection tests |
| Multicursor + multiselection | ✅ | ❌ | ❌ | `lux-core::multicursor` tests; Sublime-style selection suite |
| Transactional undo/redo | ✅ | ❌ | ❌ | `lux-core::history` tests + proptest |
| Edit operations (indent, comment, dup, sort, case) | ✅ | ❌ | ❌ | `lux-core::edit_ops` tests |
| Movement (word/line/paragraph/bracket-match) | ✅ | ❌ | ❌ | `lux-core` movement tests |
| Sublime-style selections (expand, next occurrence, box) | ✅ | ❌ | ❌ | `phase-01-selecciones-sublime` receipt |
| Find/replace in buffer | ✅ | ❌ | ❌ | `phase-01-buscar-reemplazar-buffer` receipt |
| Snippets with navigable placeholders | ✅ | ❌ | ❌ | `phase-01-snippets-placeholders` receipt |
| `lux-core-cli` headless test harness | ✅ | ❌ | ❌ | `crates/lux-core` binary |

## Rendering & UI

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Window / input / IME platform trait | ✅ | ~ | ~ | `phase-02-luxplatform-trait-impl-winit` receipt |
| GPU text rendering (glyph atlas, subpixel AA) | ✅ | ~ | ~ | `phase-02-atlas-glifos`, `phase-02-loop-render` receipts |
| Font fallback (box drawing, CJK, color emoji, dynamic CoreText) at 1×/2× | ✅ | ~ | ~ | `scripts/font-fallback.sh` + `scripts/font_fallback_pixels.py` (1×/2× dark & light); `font::fallback::tests` |
| Desktop IME (preedit, cursor area) | ✅ | ~ | ~ | `phase-02-ime-escritorio-preedit`; macOS dead-key verified; CJK positioning unverified |
| Accessibility tree (`accesskit`) | ✅ | ❌ | ❌ | `phase-02-accesskit-conectado`; VoiceOver verified on macOS |
| Theme picker (Lux Dark default, Lux Light, HC + 17 more) | ✅ | ❌ | ❌ | ADR 0025; 7 built-in + 14 bundled schemes (20 themes), WCAG AA verified |
| macOS chrome: flat full-height sidebar, capsule tabs, grouped settings, UI-face labels, polarity-aware elevation | ✅ | ❌ | ❌ | ADR 0024, ADR 0025; `chrome_text_tests`; `scripts/theme_pixels.py` on 20 themes |
| Virtualized editor view | ✅ | ~ | ~ | `phase-02-luxui-vista-editor-scroll-virtualizado` receipt |

## Syntax & highlighting

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Tree-sitter incremental highlighting | ✅ | ~ | ~ | 51 language IDs with golden token fixtures; error-anchored incremental diff + 250 ms parse timeout keeping last-good colors (ADR 0027); 20k-line Rust error-keystroke < 2 ms (`phase3_budgets`); 5-language fuzz parity (`incremental_tests`) |
| Token-based themes (scopes → colors) | ✅ | ❌ | ❌ | `phase-03-temas-basados-tokens`; WCAG contrast verified |
| Bracket pair colorization | ✅ | ❌ | ❌ | `phase-03-bracket-pair-colorization-folding` receipt |
| Syntax-based code folding | ✅ | ❌ | ❌ | Same receipt as bracket colorization |
| Auto-indent by language | ✅ | ❌ | ❌ | `phase-03-autoindent-lenguaje` receipt |
| Tree-sitter golden token tests | ✅ | ~ | ~ | 27/54 languages passing golden tests |

## Navigation

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Goto Anything (file/symbol/line/term) | ✅ | ❌ | ❌ | `phase-03-goto-anything` receipt; off-UI-thread worker search (`goto::worker` tests); `Cmd+Shift+R` project symbols index unsaved/dirty buffers at lowered thread priority with 50k-line timing test (`lux-workspace::symbol_worker`) |
| Command palette (fuzzy, all commands) | ✅ | ❌ | ❌ | `phase-03-paleta-comandos` receipt |
| Modal isolation: one overlay at a time, field editing (Space/Delete/←/→/⌘←/⌘→) and clicks never reach the editor underneath, context menus stay inside the window | ✅ | ❌ | ❌ | `crates/lux/src/modal/ui_regression_tests.rs` |
| Search/replace bar (docked, live matches) | ✅ | ❌ | ❌ | `phase-03-barra-busqueda-reemplazo` receipt |
| Tabs + interactive status bar (transient preview tabs for Goto Anything, sidebar, Find Results, LSP references) | ✅ | ❌ | ❌ | `phase-03-pestanas-barra-estado`; `v01_preview_tests` |
| Minimap (word-stroke, viewport, click-to-scroll) | ✅ | ❌ | ❌ | `phase-03-minimapa` receipt |
| Full keyboard navigation (F6 ring) | ✅ | ❌ | ❌ | Chrome F6/Escape wired |

## Projects & files

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Multi-root workspaces (`.lux-project`) | ✅ | ❌ | ❌ | Workspace tests in `lux` crate |
| File tree explorer (lazy load, inline ops) | ✅ | ❌ | ❌ | `lux-ui::file_tree` tests |
| Native FS watchers (FSEvents / inotify / RDCW) | ✅ | ~ | ~ | FSEvents by default. Optional macOS kqueue for small projects, including burst creation and follow-up writes. See [ADR 0029](adr/0029-macos-watcher.md). |
| CLI session delivery and `--wait` | ~ | ~ | ❌ | Connected Unix socket tests cover immediate close. Named listener validation remains blocked on the isolated Mac. |
| Find in files (ripgrep, frame-budgeted streaming; match columns, whole word, context lines, result cap, unsaved buffers, non-UTF-8 reporting; Find Results header with root/flags; sidebar follows active tab into extra folders) | ✅ | ❌ | ❌ | `lux-search` tests; `find_in_files_tests`; `find_in_files_v06_tests`; `sidebar::follow`; `render/text/find_decor` |
| Replace in project (preview, diff, confirm) | ✅ | ❌ | ❌ | Project-wide replace UI flow |
| Sessions & crash recovery | ✅ | ❌ | ❌ | `phase-01` session restore; off-UI-thread async |
| Huge/binary file handling | ✅ | ❌ | ❌ | Bounded reads, read-only large files and refusal above 128 MiB. See lux-core buffer/open.rs |

## Configuration

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| JSONC config with layered precedence (5 layers) | ✅ | ❌ | ❌ | `lux-config::layering` tests |
| Keymap presets (Sublime / VS Code / JetBrains) | ✅ | ❌ | ❌ | `crates/lux-config/tests/keymap_presets.rs` |
| `.editorconfig` / `.gitattributes` | ✅ | ❌ | ❌ | `lux-config` editorconfig/gitattributes modules |
| Settings importers (VS Code / Sublime) | ✅ | ❌ | ❌ | VSCode / Sublime import flows |
| Font settings + overrides | ✅ | ❌ | ❌ | Font family selection in UI |
| Bundled developer fonts (8 families) | ✅ | ~ | ~ | ADR 0020, ADR 0026 (`JetBrains Mono`, `Fira Code`, `Geist Mono`, `Monaspace Neon`, `IBM Plex Mono`, `Source Code Pro`, `Cascadia Code`, `Intel One Mono`); Windows falls back to Consolas |
| Schema-aware settings-file completion | ✅ | ❌ | ❌ | `lux-config::completion` tests |

## Git integration

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Gutter diff indicators (green/orange/red) | ✅ | ❌ | ❌ | `lux-git` gutter markers wired into UI; off-UI-thread undo-safe hunk revert (`git::tests`) & event-driven live worker |
| Status summary (branch / dirty / count) | ✅ | ❌ | ❌ | Git status UI panel |
| Diff panel (side-by-side) | ✅ | ❌ | ❌ | Side-by-side diff view |
| Stage / unstage / commit / amend | ✅ | ❌ | ❌ | Git commands with UI integration |
| History & blame | ✅ | ❌ | ❌ | Git log / blame views |
| Branches & stash | ✅ | ❌ | ❌ | Branch/stack UI |
| Merge conflict resolution (content) | ✅ | ❌ | ❌ | Conflict bar with inline resolution |

**Limitation:** rename and delete/modify conflicts only detected (not resolvable via editor commands).
`lux-git` is headless — gutter markers and UI are wired in the `lux` desktop binary.

## LSP client

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Server lifecycle management | ✅ | ❌ | ❌ | `crates/lux-lsp` session/runtime tests |
| Negotiated incremental / full text sync | ✅ | ❌ | ❌ | `lux-lsp/tests/document_sync.rs` exercises UTF-16, CRLF, stale diagnostics, reconnect and real clangd |
| Diagnostics panel (squiggles, problems dock) | ✅ | ❌ | ❌ | Verified with rust-analyzer, clangd, gopls |
| Autocomplete (LSP + offline buffer-word fallback, live fuzzy filter, lazy doc resolve, Replace/Insert modes, undo-safe prefix replace) | ✅ | ❌ | ❌ | `crates/lux/src/lsp/completion_tests.rs`; `lux-lsp::completion` tests |
| Definitions and references | ✅ | ❌ | ❌ | Filterable picker, preview and return history. Real clangd desktop tests |
| Hover / signature / inlay hints | ~ | ❌ | ❌ | Hover in the editor. Signature help and inlays available through separate experimental flags |
| Code actions + `WorkspaceEdit` | ~ | ❌ | ❌ | Experimental text edits only. Versions and ranges checked before mutation. |
| Cross-file rename | ~ | ❌ | ❌ | Experimental text edits only. Versions and ranges checked before mutation. |
| Formatting | ✅ | ❌ | ❌ | One undo step, stale replies discarded. Desktop tests with real clangd |

**Verified against:** rust-analyzer, clangd, gopls (all pass). pyright and
typescript-language-server untested. lux-lsp is headless — `lux-ui` wiring
moves all rows above to `~` or `✅`.

## Terminal

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Real PTY terminal (`portable-pty`) | ✅ | ❌ | ~ | `lux-term` PTY tests; vim end-to-end |
| ConPTY (Windows native) | n/a | n/a | ✅ | `lux-term` ConPTY tests on GitHub Actions `windows-latest` |
| Scrollback, search, selection | ✅ | ❌ | ❌ | `lux-term::scrollback` tests |
| Multiple named terminals / shell profiles | ✅ | ❌ | ❌ | `lux-term` sessions tests |
| Build-error link detection | ✅ | ❌ | ❌ | `lux-term::links` tests (rustc/gcc/Python shapes) |
| Task panel with cancellation | ✅ | ❌ | ❌ | `lux-term::tasks` tests |

## Build systems

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| `.sublime-build` file loading | ✅ | ❌ | ❌ | `lux-config::build_system` tests |
| Build variables, variants, selectors | ✅ | ❌ | ❌ | `phase-01-build` receipt; `lux-build` crate |
| Build-error link detection in terminal | ✅ | ❌ | ❌ | Wired into terminal link parser |
| Interactive Cmd+B → F4 / Shift+F4 error jump | ✅ | ❌ | ❌ | Real macOS window E2E (`scripts/build-f4-e2e.sh`); `build::tests::menu_f4_*` |
| Task panel with cancel | ✅ | ❌ | ❌ | Wired into terminal task system |

## Accessibility

| Capability | macOS | Linux | Windows | Evidence |
|---|---|---|---|---|
| Screen reader support (AccessKit) | ✅ (VoiceOver) | ❌ (Orca) | ❌ (NVDA) | `phase-02-accesskit`; VoiceOver verified |
| High contrast / UI scaling / reduced motion | ✅ | ❌ | ❌ | WCAG AA unit tests; chrome theme system |
| i18n (es/en catalog) | ~ | ❌ | ❌ | Partial command and accessible labels behind experimental.spanishUI |
| RTL layout | ~ | ❌ | ❌ | Mixed-direction selection tests. Full layout verification pending. |

## Experimental

| Flag | Gates | Why experimental |
|---|---|---|
| `experimental.editableExcerpts` | F2 in Find in Files | One-line drafts in a single pane. Enter reviews, then edits unsaved tabs. |
| `experimental.workspaceEdits` | Rename and first text-only quick fix | Single pane, clean files, local paths and manual save. Real gopls and clangd tests. |
| `experimental.spanishUI` | Spanish command and accessibility labels | Partial catalog coverage |
| `experimental.bidirectional` | Bidirectional selection geometry | Native assistive technology checks pending |
| `experimental.signatureHelp` | Signature with active parameter | Active editor pane |
| `experimental.inlayHints` | End-of-line annotations | Anchors use UTF-16 columns |
| `experimental.semanticTokens` | Server token colors | Full requests limited to 2 MiB |
| `experimental.plugins` | every `plugin.*` command | [Document line count](EXPERIMENTAL-PLUGINS.md) is the only editor import. Local sample management only. |

---

## Desktop Integration Summary

The running `lux` desktop binary (`crates/lux`) integrates: configurable keymap
dispatch, snippet expansion, tree-sitter syntax highlighting, multi-document
tab strip, interactive status bar, unified command palette, Goto Anything,
in-buffer find/replace, workspace file tree, minimap, Sublime multi-cursor
suite, code folding, auto-pairing, bookmarks, soft undo/redo, splits (single,
2-col, 3-col, 4-col, 2-rows, 3-rows, grid), build system runner, project files,
iconic color themes, distraction-free mode, clean whitespace on save, keyboard
macros (record/play/save), cloned views across splits, native menu bar (macOS),
font family selection with ligatures, session restore on launch, recent-file
list, soft word wrap, gutter fold markers, and bracket pair highlights.

Distraction-free mode preserves split ratios for unchanged layouts and restores panel visibility and focus (desktop input tests).
