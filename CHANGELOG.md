# Changelog

## 1.10.0 — Unreleased

### Reliability

- Register the CLI waiter before opening a file so an immediate close
  cannot leave the calling process blocked.
- Support an opt-in macOS kqueue build for small workspaces where FSEvents
  is unavailable. Reconcile siblings created in the same event burst.

### Editing and navigation

- Undo a completed format in one step. Lux drops late formatter replies
  when the document changes and keeps the original line endings.
- Filter definition and reference results by path. Return to the previous
  location with Option+F12 on macOS.
- Restore panel focus and split proportions after distraction-free mode.
  Cancelling incremental search restores the original selection.

### File safety

- Open files from 10 MiB through 128 MiB read-only. Lux rejects larger
  files, detected binaries and decoded lines over 1 MiB.
- Preview project replacements before writing. If a write fails, Lux
  attempts to restore earlier files and reports conflicting external edits.
- Preserve selected text when a clipboard write fails during Cut.

### Experimental features

- Review text-only renames and quick fixes with `experimental.workspaceEdits`.
  Lux checks the files again on acceptance and leaves changes in unsaved
  tabs. Keep all participating tabs open for linked undo.
- Draft single-line project search results with `experimental.editableExcerpts`.
  These workflows currently require one pane and clean target files.

See [verification notes](docs/VERIFICATION.md) for platform coverage.

## 1.9.0 — 2026-12-14

### Added

- **Native LSP completion (`L-02`):** live fuzzy-filtered completion popup with
  match highlights, viewport clamping/flipping, lazy off-UI-thread
  `completionItem/resolve` documentation side-card, server `triggerCharacters`,
  Replace vs Insert modes (`editor.completionMode`, `Shift+Tab`/`Shift+Enter`,
  `InsertReplaceEdit`), atomic undo-safe acceptance, and offline buffer-word
  fallback (#207).
- **Transient preview tabs everywhere (`V-01`):** single-click sidebar rows,
  Find Results (`F4`/`Shift+F4` and modal clicks), and LSP references now open
  in a transient preview tab; `Escape` restores the previous tab, carets, and
  scroll position, while editing or double-clicking promotes it to permanent
  (#211).
- **Find in Files completeness (`V-06`):** 1-based match columns, whole-word
  matching (`Alt+W`), context lines (`Alt+K`), `10,000`-result cap, in-memory
  search across unsaved/dirty buffers, explicit non-UTF-8/binary file reporting,
  and frame-budgeted off-UI-thread streaming (#211).
- **Project symbol search for unsaved buffers (`V-05`):** `Cmd+Shift+R` indexes
  dirty and untitled buffers off the UI thread with lowered OS indexer priority
  and verified `< 50 ms` search timing on 50k-line projects (#209).

### Changed

- **Bounded incremental syntax error recovery (`B-01`):** error-anchored
  `tree_diff` + scoped `error_spans` and a 250 ms parse/query timeout keep
  shifted last-good tokens and folds during transient syntax errors and keep
  20k-line keystroke highlighting under 2 ms (`1.64 ms` normal / `1.78 ms`
  transient error), documented in ADR 0027 (#210).
- **Off-UI-thread I/O and event-driven Git updates (`Q-02`):** workerized Goto
  Anything candidate walks and off-tab searches, undo-safe `revert_gutter_hunk`,
  and recent-files loading; replaced `thread::sleep` in `git/live.rs` with a
  `Condvar` gate and added a debug/test UI-thread FS panic guard (#209).

### Fixed

- **Build systems `Cmd+B` → `F4` routing (`C-04`):** unified `F4`/`Shift+F4`
  menu, palette, and keymap routing to build errors, restored editor focus on
  jump, normalized `./`/`..` paths to reuse open tabs, and added real macOS
  CGEvent E2E coverage (`scripts/build-f4-e2e.sh`) (#208).
- **Font fallback verification at 1× and 2× (`P-03`):** pixel-verified box
  drawing, CJK, color emoji, and dynamic CoreText fallback across dark and light
  themes with automated `scripts/font-fallback.sh` coverage (#208).

## 1.8.6 — 2026-12-11

### Changed

- Chrome labels (sidebar, status bar, panel tabs, settings) use the system UI
  face; the sidebar is a flat full-height column with selection follow into
  extra folders; Settings rows use theme selection fill with a title-row close
  control (#204).
- Find Results records the search root and case-sensitivity in the tab header,
  and project find without an open folder stores an absolute search root (#204).

### Documentation

- Added `AGENTS.md` agent contract and UI review evidence captures under
  `docs/evidence/ui-review/` (#204).

## 1.8.5 — 2026-12-10

### Documentation

- Bilingual (EN+ES) STATUS-backed user guides under `docs/guide/{en,es}`,
  Spanish README (`README.es.md`), and a Spanish website at `/es/` with
  language switching (#202).
- CONTRIBUTING and the docs index spell out the English-only living-doc
  policy, with EN+ES product guides as the allowed locale exception.

## 1.8.4 — 2026-12-09

### Fixed

- Only one modal (command palette, Goto Anything, pickers, project find, About)
  is open at a time; opening another closes the first and rolls back a
  transient theme preview.
- Space, Delete, Left/Right and Cmd+Left/Right now edit the focused query field
  instead of reaching the buffer underneath; overlay inputs paint the caret and
  selection, and edits re-run the active search or picker.
- Clicks, hover, wheel and cursor shape no longer reach the editor, tab strip or
  sidebar sash while a modal or the settings panel is open.
- Tab and sidebar context menus stay inside the window, paint above the
  sidebar, gutter and editor, and dismiss when the window loses focus.
- The status bar drops right-aligned items that no longer fit instead of
  overlapping the left ones (#200).

## 1.8.3 — 2026-12-09

### Fixed

- Fixed the minimap hiding the first line of the file: the viewport box now
  paints behind the minimap strokes with crisp 1 px translucent hairlines
  instead of an opaque `strip.stroke`-tall border, and each row's strokes are
  vertically inset inside their cell so line 0 sits clear of the top border on
  both 1x and 2x displays (#198).
- Guaranteed fail-closed macOS Developer ID signing, Apple notarization,
  stapling, and Gatekeeper verification on every release (#197).

## 1.8.2 — 2026-12-08

### Fixed

- Overhauled the code minimap to use a cached 1:1 sliding-window renderer
  (`lux-ui/src/minimap/window.rs`) and unified layout/drag math
  (`lux/src/minimap/layout.rs`, `drag.rs`), eliminating the 50% height collapse
  at `available_rows + 1` lines and keeping the viewport box readable,
  pixel-locked during drag, and aligned 1:1 with the editor across short, long,
  and huge files (#195).
- Fixed minimap drag and viewport box height in horizontal split layouts
  (`Rows2` / `Grid4`) to use the active pane's height instead of the full window
  height, and synced split pane `scroll_y` while dragging (#195).
- Consumed right- and middle-clicks inside the minimap rail so they never fall
  through to the editor, expanded tabs to 4-column stops in minimap strokes,
  clipped strokes vertically during sub-row scrolling, added hover/drag
  feedback and a subtle left divider rule, mapped git/bookmark/search marks
  proportionally across the full document, and synced the macOS View menu
  checkmark when toggling `editor.minimap` in Settings (#195).

## 1.8.1 — 2026-12-07

### Fixed

- Notarize, staple, and Gatekeeper-validate (`xcrun stapler validate` and
  `syspolicy_check distribution`) `Lux.app` directly before DMG assembly in
  `scripts/package-macos.sh`, and verify the mounted `Lux.app` inside the
  final DMG (#193). Eliminates the macOS Gatekeeper warning when installed
  via Homebrew Cask or dragged out of the DMG.
- Skip `$schema` during JSONC settings validation and register
  `workbench.colorTheme`, `workbench.keymap`, `editor.minimap`, and
  `git.*` keys in `lux_config::schema` so `DEFAULT_SETTINGS_JSON` passes
  validation with zero diagnostics (#193).

### Added

- Complete, real Settings controls and interactive push-button actions across
  every category (#193):
  - **Git**: live toggles for `git.gutterIndicators`, `git.fileTreeBadges`,
    and `git.statusBarBranch`, plus real action buttons for Refresh Repository
    Status, Switch Branch, Commit Staged Changes, View Current File Diff, Git
    Blame, and File History.
  - **CLI**: Install and Remove `'lux'` command in PATH actions running on a
    background worker with inline Settings header feedback.
  - **Files**: Open `settings.json`, Import from VS Code, and Import from
    Sublime Text actions alongside save-whitespace toggles.
  - **Appearance**: persistent `editor.minimap` toggle (also persisted by
    `View: Toggle Minimap`) and Color Theme Picker launcher.
  - **Keys**: Command Palette & Shortcuts browser alongside Keymap Preset.
  - `--settings --query <category|text>` opens Settings directly to a
    category or search filter.

## 1.8.0 — 2026-12-07

### Added

- Complete macOS-award × IDE theme system (ADR 0025, #188):
  - Promoted redesigned **Lux Dark** (`#14161D` obsidian slate, `#E4E7F0` ink,
    `#E8AF48` warm amber-gold accent) as the flagship default theme, paired
    with **Lux Light** (`#F7F6F2` alabaster paper) and **Lux High Contrast**.
  - Re-authored all 7 built-in presets and all 14 bundled
    `.sublime-color-scheme` files (20 themes total) under strict
    OKLCH/APCA/WCAG perceptual contrast gates.
  - Added polarity-aware macOS elevation in `lux_ui::theme::derived_chrome`
    with luminous elevated paper pills for light-mode tabs and grouped inputs.
- Expanded bundled OFL 1.1 developer fonts from 5 to 8 families (ADR 0026,
  #189): added **Geist Mono 1.9.2**, **Monaspace Neon 1.400** (`calt` texture
  healing), and **Intel One Mono 1.5.0** alongside JetBrains Mono, Fira Code,
  IBM Plex Mono, Source Code Pro, and Cascadia Code.

### Changed

- Top-to-bottom UI layout, margin, padding, clipping, and hit-test polish
  (#188):
  - Settings dropdown menus now render as rounded elevated menus with subtle
    shadows; header titles align with category icons; row labels and
    descriptions clip cleanly; Search capsule gains a hairline border.
  - Spotlight pickers (`overlay_list`) use symmetric 4 pt top/bottom padding
    and 24 pt right detail inset so color swatches and shortcut keycaps sit
    cleanly inside selection pills.
  - Integrated Terminal header uses theme-aware UI sans-serif typography,
    Codicons, and capsule tabs matching `term/input.rs` hit-test geometry.
  - Project Search modal aligns hit-testing with rendered geometry, unifies
    12 pt Spotlight radius, and clips input text inside fields.
  - Theme-adapted LSP diagnostic squiggles and bracket underlines,
    viewport-clamped hover popups, symmetric Git hunk popups, clipped
    Conflict/Problems/Plugin text, and balanced Markdown/HTML previews.

### Fixed

- Accumulated `pen_x += glyph.advance` across multi-glyph OpenType clusters
  in `lux-render`, fixing glyph stacking in fonts with contextual multi-glyph
  substitutions such as Monaspace Neon (`///`, `//!`, `!=`) (#191).

### Security

- Updated `serde_json` from `1.0.151` to `1.0.157` in `Cargo.lock` to resolve
  `RUSTSEC-2026-0649` (#189).

## 1.7.0 — 2026-12-06

### Changed

- The chrome is redrawn the way macOS draws a window (ADR 0024, #185):
  - The file tree is a rounded panel that floats on the window, with the
    window controls in its corner.
  - The shown tab is a capsule. There is no accent line and no separator
    between tabs.
  - The selected row of the focused file tree and the selected settings
    category are filled with the theme's accent.
  - Settings are one grouped card, label on the left and control on the
    right, with capsule controls and a focus ring on the current row.
  - Picker cards are rounder and the query is typed on the card.
  - The tab row is 36 pt, a file-tree row 24 pt, the status bar 24 pt.
- Every theme gets its chrome from one rule over its background and text
  colors. The bundled color schemes no longer name each surface; a user
  scheme still can.

### Fixed

- A git change bar on a partly visible line ran over the tab row and the
  status bar.
- In Goto Anything, the path of a two-line row was drawn under its icon.

## 1.6.1 — 2026-12-06

### Changed

- `Lux.app` is signed with a Developer ID and the hardened runtime, and
  `lux-macos-universal.dmg` is notarized by Apple. macOS opens the app
  without clearing the quarantine attribute (#182).

## 1.6.0 — 2026-12-05

### Added

- Bundled Microsoft Codicons (`@vscode/codicons` 0.0.36, MIT) vector icon font
  for all UI chrome, file-type icons, folder disclosures, search toggles,
  gutter fold chevrons, Settings categories, and overlays (ADR 0023).
- Shared UI typography and primitives (`UiPainter`, rounded bordered controls,
  elevated drop-shadow menus, keyboard shortcut keycap pills, and
  theme-adapted semantic colors).

### Changed

- Redesigned every UI surface (tab bar, sidebar file tree, status bar, editor
  gutter, command palette, Goto Anything, pickers, Settings panel, find &
  replace bar, LSP hover/completions/problems, Git hunk popup and merge
  conflicts, conflict bar, project search, context menus, plugin modal, and
  About dialog) with unified UI sans-serif typography and Codicon icons.
- Overhauled all 20 themes (7 built-in themes and 14 `.sublime-color-scheme`
  files): handcrafted distinct chrome surface hierarchies, luminance-aware
  `derived_chrome` for light and dark themes, and complete 40-scope syntax
  highlighting across all bundled schemes.

## 1.5.17 — 2026-12-05

### UI redesign (professional chrome)

- Denser, more professional chrome across the entire UI (#176):
  - Tab bar reduced from 32→28px, status bar from 24→22px, sidebar header
    from 28→22px, row height from 22→20px.
  - Reduced border-radius on panels (6→4), overlays (10→8), and buttons
    (4→3) for a sharper, more mature look.
  - Refined shadow alpha caps (0.08→0.06 base) with blur 6→8 for softer
    drop shadows without extra visual weight.
  - Tab bar padding tightened (6→4px), row padding 8→6px, minimap width
    90→80px, minimap radius 6→4px.
  - Editor text padding reduced (top 40→32px, right 24→16px) for denser
    vertical layout while maintaining readability.
  - Search bar radius 6→4px, input border 2→1px, overlay list row radius
    8→4px.
  - Selection rows now use the theme's native selection color, pushed to
    at least 1.4:1 contrast (Sublime-like), while text on selections is
    held to 4.5:1 by contrast tests.
- Lux Dark also kept as a distinct dark theme alongside the new Monokai
  default (#176).

## 1.5.16 — 2026-12-05

### Security

- The plugin host moves to wasmtime 48.0.11, which fixes fourteen advisories
  (RUSTSEC-2026-0633 to 0648): memory corruption on component instantiation,
  host panics and segfaults reachable from a guest, Cranelift code generation
  errors, and fuel and Spectre accounting gaps. Only plugins loaded through
  `experimental.plugins` run in this host (#178).
- tokio moves to 1.54.1, which fixes RUSTSEC-2026-0386 in the language server
  client (#178).

### Changed

- The macOS disk image is listed in `SHA256SUMS` again. The Linux publish job
  could not see the release, so the file held only the Linux packages (#177).
- Homebrew is updated by the tap's own scheduled workflow, so a release no
  longer needs a cross-repository token (#177).

## 1.5.15 — 2026-12-04

### Added

- Language server completion popups: auto-trigger on identifier characters,
  prefix replacement on accept, snippet expansion (`InsertTextFormat::SNIPPET`),
  `completionItem/resolve` for long documentation, and a buffer-word fallback
  when no server is present (#174).
- Incremental syntax highlighting re-computes folds from changed tree ranges
  and keeps tokens per line in a shift-friendly structure for fast re-entry
  (#174).
- Internal capture names (no `String` per token) reduce highlight memory and
  improve incremental re-highlight speed (#174).

### Changed

- The LSP client uses `completionItem/resolve` to fetch long documentation
  on demand instead of sending it in every completion request, reducing
  bandwidth and startup latency (#170).

## 1.5.14 — 2026-11-30

Test build. Not a closed release.

### Added

- `experimental.*` settings flags. Plugin commands are hidden unless `experimental.plugins` is on (#173).
- Git: Commit Staged Changes asks for a message and commits as the identity in git config, and refuses when none is set (#173).

### Changed

- Syntax highlighting re-colors only the lines an edit can change: about 1.4 ms after a keystroke in a 20,000-line file, where the whole document took about 23 ms. Fold markers update after the colors (#173).
- Typing no longer copies the document: the language server receives each edit as a range, undo and redo send their edits, and the highlighter sends only the tokens that changed (#173).
- Find All, the find bar's matches, Cmd+D, and Expand Selection to Tag search the text in place instead of copying it (#173).
- The language server session stays connected to open documents, waits for the server to start, and clears diagnostics once they are fixed. Go to Definition into an unopened file opens it in the background (#173).
- Terminal output repaints as it arrives (#173).

### Removed

- The JetBrains settings importer, which never read the user's files; the two language switches, which changed nothing; and Terminal: Run Project Task, which always ran `cargo check` (#173).

### Fixed

- Typing with several carets gave the highlighter wrong positions for all but one of the edits (#173).
- An edit between the `\r` and `\n` of a Windows line ending reached the language server at the wrong place (#173).
- Expand Selection to Tag picked the wrong range after non-ASCII text, and was very slow on large files (#173).
- A syntax error near the top of a long file could crash the highlighter thread or stall it for minutes (#173).

## 1.5.13 — 2026-11-27

Test build. Not a closed release.

### Added

- Five free developer fonts ship with Lux: JetBrains Mono, Fira Code, IBM Plex Mono, Source Code Pro, and Cascadia Code. `editor.fontFamily` selects one; the system face stays the default (#161).
- On macOS the tab row is the title bar, and fullscreen uses native Spaces (#162).
- On macOS, Open, Save, and alert dialogs are sheets on the editor window (#159).
- On macOS, characters missing from the editor font are drawn with a CoreText fallback face, including Thai, Arabic, Hebrew, and Devanagari (#160).
- Each split group has its own tabs and tab strip, and tabs drag between groups (#170). Each group has its own minimap (#169).
- Quitting asks nothing: the next launch restores every tab, unsaved text, undo history, selections, and the split layout (#146).
- Build systems: `.sublime-build` files with variables, variants, and selectors (#151). The build output dock shows a finish or cancel line and links errors to their files (#153).
- Goto Anything opens a preview tab that becomes a regular tab once edited or kept (#150).
- The minimap draws syntax-colored words, a draggable viewport box, and git and bookmark marks (#155).
- Find in Files streams its results into a Find Results tab (#132). The find bar has Preserve Case and In Selection (#140).
- Paste puts one copied piece at each caret (#131). Ctrl+T transposes (#135). Cmd+U undoes the last selection change (#138).
- Typing a closing bracket or a Python clause dedents the line, and Reindent fixes a selection (#144).
- Up and Down move by visual row when word wrap is on (#143).
- Saved macros have names and play from the command palette (#149).
- The tab strip scrolls to the active tab, lists hidden tabs, and shows where a dragged tab lands (#141).
- Git status in the file tree and the gutter updates without a refresh (#145).
- The sidebar watches every open folder, and file operations run in the background (#137).

### Changed

- Fuzzy matches highlight the characters that actually matched, and results are ranked in tiers of match quality (#142).
- Every list popup uses the same card. Goto Anything rows are easier to read, and highlights use the theme's colors (#65, #163).
- Indent guides, the minimap band, the selection, and the gutter follow the theme more closely (#165).
- The tab strip clips long titles and marks unsaved tabs with a dot (#169).
- Settings apply in place (#152).

### Fixed

- The selected row in the Lux Dark palette is readable (#168).
- The bottom dock, the find bar, and match highlights share one layout, so they no longer overlap (#164).
- Opening a project, reading sidebar folders, the conflict bar, language-server jumps, and the session restore no longer read files on the UI thread (#156, #157, #158). Dialogs, settings writes, and other small file reads moved off it too (#134, #152).
- The project symbol index is built in the background (#133).
- The minimap no longer copies the whole buffer every frame (#70).
- A file created while a folder is first scanned shows up as new, and switching projects saves the session first (#154).

## 1.5.12 — 2026-11-25

Test build. Not a closed release.

### Added

- A trackpad pinch zooms the editor font, in whole points from 8 to 48, like Command+= and Command+- (#139).
- A user color scheme may contain comments, and a rule's `scope` may be a string or a list (#128).

### Changed

- The window presents a frame without waiting for the next display refresh: mailbox, then immediate, when the GPU offers them (#109).

### Fixed

- Closing the only project header no longer panics (#129).
- Git status survives a tracked file becoming a directory (#127).
- The Markdown preview keeps the space before a link and shows image alt text (#126).
- The pointer shape follows the zone under it (#116).

### Security

- `url` 2.5.9 for RUSTSEC-2026-0592 (#136).
- wasmtime 48.0.8 for its published advisories (#130).

## 1.5.11 — 2026-11-18

Test build. Not a closed release.

### Added

- Dragging a sidebar row onto a folder moves it (#90).
- The file tree refreshes when a file is created or removed (#93).
- The Markdown and HTML previews open beside the source (#96, #97).
- The app icon is the corner mark (#119).
- Three flat icon drawings are in the design folder. The shipped icon is unchanged (#117).
- Accept Current, Accept Incoming, and Accept Both resolve the conflict under the caret (#75).
- The Settings color menu shows each theme's background, foreground, accent, and keyword colors (#76).

### Fixed

- Sidebar rows are clipped under the project header (#94).
- Closing a folder closes its clean tabs (#104).
- A 10 MB file opens without indexing every line (#105).
- Syntax, diagnostics, and paint stay with their own buffer (#112).
- A macOS audit checks syntax, diagnostics, and paint on the active buffer (#113).
- Coverage fonts load after the first frame (#102).
- Recovery snapshots are written off the key path (#103).
- The GPU adapter is requested while the window is created (#108).

## 1.5.10 — 2026-11-13

Test build. Not a closed release.

### Added

- The File menu has Open Recent, New Window (Shift+Command+N), Save All, and Reopen Closed Tab (#86).
- Dragging a selection moves it. Option-drag copies it (#88).
- Dropping files on the window opens them (#89).

### Fixed

- The Markdown preview keeps the indentation inside a fenced code block (#77).
- Selection contrast is higher on the bundled themes, including Monokai (#87).

## 1.5.9 — 2026-11-11

Test build. v1.5.8 was published with a binary that reports 1.5.7; use 1.5.9.

### Fixed

- Editor text is a grayscale mask at every scale (#73).

## 1.5.7 — 2026-11-10

Test build for Mac. Not a closed release.

### Added

- `lux path` from a terminal opens that path in the editor that is already running. The macOS bundle ships the command at `Lux.app/Contents/SharedSupport/bin/lux` (#57).
- Bundled color themes: Monokai, One Dark, Dracula, Solarized Dark, Solarized Light, Nord, Gruvbox, Tokyo Night, Catppuccin, Catppuccin Latte, GitHub Dark, GitHub Light, Ayu, and Rose Pine. The palette has one Color Theme command. Settings uses the same list (#58).
- Git gutter markers, branch, status, diff, stage, commit, blame, and file history run off the UI thread (#60).
- Quit stores the window frame and the hot-exit session. The next launch restores position, size, fullscreen or maximized state, and moves the window onto a visible display when that monitor is gone. Tabs, cursors, and unsaved buffers stay in the session (#61).

### Fixed

- `editor.lineHeight` below 8 is a multiplier of the font size, then both the size and the line height take the display scale. Changing the color theme no longer collapses the buffer. Cmd+N opens a clean Plain Text buffer and Cmd+, opens Settings (#58).
- Buffer glyphs are clipped to the text viewport. The line-number margin is a later pass in the gutter color, so a sideways wheel leaves that strip unchanged. Word wrap stays off until the user turns it on (#62).
- A wheel that arrives before the pointer has entered the view scrolls the editor (#61).

## 1.5.6 — 2026-11-10

Test build for Mac. Not a closed release.

### Added

- P0 checks run on the free macos-15 runner: the shortcut matrix, autopair and undo, the parity checklist, the language-server runtime, and release timings (#52).

### Fixed

- The language server client starts on a Tokio runtime. Opening a Rust file keeps the process alive (#52).
- Command-P opens Goto Anything and Command-Shift-P opens the command palette, once. Command-K Command-D finishes when the menu owns Command-D (#52).
- Command-P, Escape, then Command-Shift-P in the same window leaves the command palette open (#53).

## 1.5.5 — 2026-11-06

Test build for Mac. Not a closed release.

### Changed

- Settings is an opaque page between the tab bar and the status bar. The border is the neutral chrome color, not a magenta debug frame. The selection stays inside the page. Booleans are toggles, numbers are steppers, and theme and keymap are menus. The wheel scrolls the page and leaves the editor scroll where it was. Escape closes an open menu before it closes the page. `docs/compare/settings.png` is that page from the renderer at scale factor 2. Visual tests cover the border, the selection, the row layout, the controls, the wheel, and Escape (#47).

## 1.5.4 — 2026-11-05

Test build for Mac. Not a closed release.

### Fixed

- A dead key commits into the open panel (`´` + `a` is `á`) and is not typed again as the base letter. Search inserts `ç`. Regex, case, and word toggles are Option+Command on the physical key, once per press. Command+C/V/X/A/Z edit the panel field. Command+S/W/P stay global. Option chords use the physical key, including while a panel is open. Keyboard-path tests cover press versus release, a dead key, `ç`, an Option glyph, and a command shortcut with the editor focused and with a panel open (#44).
- One physical key types one character in every text field. Arrows and Enter in a selector move or confirm once per press. The language picker ranks with the palette fuzzy matcher, uses that card, scrolls its own list, and applies the language on Enter or a row click. Monokai colors a real token in each shipped language. `()[]{}""''` close, skip the closer, and delete an empty pair. Typing undo groups a word, a one-second gap starts the next step, and undo restores the selections from before the group (#45).

## 1.5.3 — 2026-11-05

Test build for Mac. Not a closed release.

### Fixed

- Syntax colors update while typing and deleting, without selecting text (#42).
- Tab follows a file's detected indentation, and otherwise `editor.indentStyle` / `editor.tabWidth`. Undo and redo restore the inserted tab or spaces. A project `tab_size` no longer turns a tab-indented file into spaces (#42).

## 1.5.2 — 2026-11-05

Test build for Mac. Not a closed release.

### Fixed

- Keep the painted caret on the buffer after Tab (#34).
- Sublime macOS chords: Command+T opens Goto Anything, Control+Shift+Up/Down adds a cursor, Command+] / Command+[ indent from the keymap, and Command+Option+/ toggles a block comment. Command+/ comments HTML, CSS, and Markdown with a block comment, and JSON with `//`. Command+Left stops on the first non-space character. Control+A / Control+E move to the ends of the line on macOS. Enter indents from the language tree when that language has a checked body, so a brace inside a string does not add a level (#36).
- Command+Shift+P opens the command palette and runs the chosen command. Command+R, Command+Shift+R, and Control+G open symbol, project symbol, and line jump. Goto Anything previews `:line`, `@symbol`, and `#word` from the keyboard. Command+click adds a cursor and Option+drag selects a column. Command+Enter and Shift+Command+Enter insert a line. Command+Y redoes. Command+E uses the word under the cursor as the find query. Typing groups undo by word (#37).
- Command+F and Option+Command+F open find and replace from the physical key. Shift+Command+F opens find in files. The find bar shows "n of m". Option+Command+S saves every named dirty file. The snippet picker moves to Option+Command+J. Shift+Command+T reopens a closed tab. Shift+Command+[ and Shift+Command+] switch tabs. The terminal toggle stays on the physical Backquote, so a grave glyph from the bracket does not open it. Command+K Command+B toggles the sidebar. Command+=, Command+-, and Command+0 zoom the font. Command+, opens settings. A key repeat inserts one character and a key release inserts nothing. The command palette shows shortcuts and lists the last command first (#38).
- Escape and a click outside a floating panel return focus to the editor and clear the sidebar highlight. The sidebar creates a file with N, renames with F2, and moves the selection to the Trash with Delete. View: Reveal Active File selects the open file. Tabs scroll when they overflow and drag to reorder. The status bar shows the selection count and the git branch. The language picker uses the same card as the other selectors. Monokai gutter and split borders come from the theme (#39).
- An external edit reloads a clean file and asks when the buffer is dirty. Reopening after close restores a dirty named tab next to another tab. Command+/ comments every language that has a comment, including an OCaml block. A native menu chord and the matching keymap command run once. Trackpad pixel deltas, including a short tail, scroll both axes (#40).

### Added

- Tree-sitter highlighting for PHP, Ruby, SQL, XML, Dockerfile, Makefile, Lua, C#, Diff, Zig, GraphQL, INI, Protocol Buffers, HCL, Nix, CMake, Gitignore, SCSS, Prisma, Fish, Scheme, Clojure, Regex, Erlang, Gleam, R, Elixir, Scala, Dart, Julia, Haskell, OCaml, and Common Lisp. File name, extension, and shebang select the grammar. Command+/ comments a line where the language has a line comment (#35).
- Markdown inline highlighting (emphasis, strong, code spans, links) and a preview of the parsed note on Command+Shift+V (Control+Shift+V elsewhere) (#35).

Already highlighted on 1.5.1: Rust, TypeScript, TSX, JavaScript, Python, Go, C, C++, Java, Kotlin, Swift, HTML, CSS, JSON, YAML, Markdown, Bash, and TOML.

Left out: Perl, PowerShell, and LaTeX (no committed parser), Vue/Svelte/Astro (embedded host injections), JSONC and Solidity (no usable grammar repo), reStructuredText (scanner does not compile on this clang), Vim (brittle query), Sass/Less (SCSS only), OCaml interfaces (separate grammars), and Zsh (a zsh shebang still uses Bash). See `crates/lux-syntax/vendor/SOURCES.md`.

## 1.5.1 — 2026-11-05

### Fixed

- Route modal input and open a new tab with Command+N (#29).
- Keep overlay typing, the wheel, and IME off the document, and resolve shortcuts from the physical key (#31).
- Drop the Spanish dead grave that a command chord commits, so Option+Command+F leaves the document unchanged (#32).
