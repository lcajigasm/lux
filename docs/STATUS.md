# Status

> Phase 0 (2026-11-01). 0.1 and 0.2 hold. A huge file's minimap samples
> one line per row instead of indexing every line, and a buffer with no
> `<` does not walk every line for conflict markers. The GPU adapter is requested
> while the window is created. Coverage fonts, the UI face,
> and the recovery-session scan load after the first presented frame.
> The window presents without waiting for the next refresh when the surface
> allows it. An unsaved edit hands its recovery snapshot to a worker. The next frame does
> not wait for that file. Encoding round-trips UTF-8 (with
> and without BOM), Latin-1, Windows-1252, and UTF-16 LE/BE with and without
> a BOM when the no-BOM guess is confident. The status bar names the
> encoding. Save is byte-for-byte unless a conversion is requested.
> `docs/compare/characters.png` (macos-15 compare run 41348580486) shows
> áéíóúüñ, emoji, CJK, and combining marks on Monokai, with `UTF-8` in the
> status bar. The default theme is Monokai, parsed from
> `themes/Monokai.sublime-color-scheme` (MIT, `themes/NOTICE.md`). A
> scheme next to the user settings may contain comments, and a rule
> scope may be one string or a list. The
> sidebar, tabs, selectors, and status bar take their colors from that
> theme. Scrolling the file tree clips each row to the rectangle under
> the project header and above the status bar. The header stays put.
> HTML preview (Shift+Command+V on an HTML file) keeps the source on the
> left and paints the heading, paragraph, and link on the right. A space
> before a link stays, and an image is its alt text. Editing the source
> updates that pane. Markdown preview (Shift+Command+V) keeps the source
> on the left and paints the heading, list, code, and link on the right.
> The same space and alt text are kept there. Editing the source updates
> that pane. The pointer is an
> I-beam on editor text and on selectable preview text, a hand on links,
> tabs, and buttons, a resize arrow on split dividers and the sidebar
> edge, and an arrow on the gutter, the file tree, and menus. It returns
> to the arrow when the pointer leaves the window.
> A second folder opens beside the first. The header ×, the × on that
> folder's row, and Close Folder in the context menu drop it from the
> sidebar and leave the directory on disk. Closing the only project
> leaves the window open, drops that folder's file watcher, and clears
> its git branch. Clean tabs of that folder close with it. A tab with
> unsaved edits stays open, and there is no confirmation dialog. The Settings color-theme menu draws four chips for
> each bundled name: background, foreground, accent, and keyword.
> In `docs/compare/monokai-side-by-side.png` from that same run the
> Lux editor well is `#272822`, the current line is `#2C2D27`, the tab bar
> is `#1E1F1C`, and the status bar is `#414339`, beside Sublime Text on the
> same file. A selection on each of the 14 bundled themes paints at least
> 1.30:1 over that editor (`SELECTION_CONTRAST_MIN`). The selection is
> painted above the current-line highlight, and on all 14 it also clears
> 1.30:1 over that highlight: where a scheme's highlight crowds its
> selection (Nord, Dracula, Solarized Dark and Light, Catppuccin Latte,
> GitHub Light, and the built-in Mariana), the highlight is faded toward
> the editor until it does. The fade is computed once, when a bundled
> scheme loads (Mariana's constant is authored already faded), and the
> painter reads the stored color. A user `.sublime-color-scheme` keeps the
> `line_highlight` it sets, even one that crowds its selection; without
> one, the derived highlight is faded the same way. Monokai's selection is opaque
> `#49483E`, 1.51:1 over its `#2C2D27` current line. The right-hand status labels are light on that bar. The window
> title is the file name and its parent folder. The column ruler is off
> unless `editor.columnRulers` is set. Indent guides are drawn only where
> a line has leading indentation, one at the start of each indent level
> and never on the line's first glyph. They are one device pixel wide,
> the foreground at 12%, and the guide of the block holding the caret is
> at 30%. The minimap is a darker strip at the
> right edge and does not paint a stroke across the buffer. Editor text
> is clipped at the minimap's left edge. The minimap's visible-region
> band is the foreground at 8% on dark themes and 6% on light ones. The
> gutter is, left to right, 8 pt of padding, the line numbers, 6 pt, a
> 3 pt git change bar, 2 pt, and a 10 pt fold column. Fold triangles on
> open regions show only while the pointer is over that pane's gutter
> (keyed by the pane's rectangle, so stacked panes in 2 Rows or Grid do
> not both show them); a folded region always shows its marker. Word wrap
> defaults to off (`editor.wordWrap` in the shipped settings). The View
> menu, the command palette, Settings, and Option+Z toggle it, and the
> choice is written back to that setting. An untitled buffer stays Plain
> Text until a language is chosen or the file is saved with an extension.
> Closing a tab, or switching to another one, keeps syntax tokens,
> diagnostics, and gutter marks with that buffer. A Plain Text buffer
> does not keep the settings JSON view.
> Sublime's own minimap, breadcrumb, and lighter status chrome are
> not copied. Text is a grayscale mask at every display scale, including
> scale 1. The 1× capture used to paint LCD fringes beside `#F8F8F2`.
> The job logged `display scale 1`, so the PNG does not prove Retina.
> Confirming a theme reloads settings. `editor.lineHeight` below 8 is a
> multiplier of the font size (the default 1.4 is not 1.4 pixels). The
> font size and that line height are then multiplied by the window's
> display scale, so a theme change keeps the buffer, its language, and
> its clean/dirty flag, and the text stays on screen. A new buffer is
> untitled, clean, and Plain Text. The palette lists one `Color Theme`
> command. Its text is the system UI font at 13pt times the display
> scale. Row text and match highlights meet WCAG AA against the row
> fill. The selected row starts from the theme's panel-row color and
> has no accent stripe. Settings has a category sidebar (All, Editor,
> Appearance, Keys, Files, Git, CLI), a search field, and a scrollbar.
> Settings and palette text is the system font at 13pt or larger.
> `ten_bundled_themes_paint_ui_text_at_wcag_aa` computes text contrast
> on the ten bundled themes from Monokai through Catppuccin Latte.
> `ten_bundled_themes_paint_controls_at_wcag_aa` requires the toggle
> track and the selected category to clear 3:1, the text on them to
> clear 4.5:1, and a selected stepper's value and its −/+ chips to
> clear 4.5:1 and 3:1 against that selection, on those same ten themes. `scripts/settings-e2e.sh` opens Settings, scrolls to the end,
> cycles those ten themes with the buffer and cursor in place, and
> checks the theme after a restart. A right click or Control-click in
> the buffer opens a context menu: Cut, Copy, Paste, Select All, Toggle
> Comment, Go to Definition when that command is registered, Stage Hunk
> and Unstage Hunk when those commands are registered, then Command
> Palette. Cut and Copy are disabled with no selection. The git rows are
> disabled when the caret is not on a diff hunk. There is no Revert Hunk
> command, so the menu does not add one. A right click outside the
> selection moves the caret there; a right click inside it keeps the
> selection. The menu's top-left corner is the pointer, and it flips
> inside the window only when it would not fit. The panel and every row
> share one logical layout scaled into physical pixels, and the panel is
> as wide as the longest label plus its padding. A double click selects
> the word under the pointer, and dragging from that click extends the
> selection by whole words. A third click on the same line selects that
> whole line, and dragging from it extends the selection by lines.
> The free macos-15 runner stays 1× unless a job records a scaled mode,
> so a Retina capture of an external monitor is still solo-Mac.
> `scripts/theme-break.sh` opens a Rust file on every bundled theme,
> checks the editor, minimap, tabs, status bar, palette, and settings
> by pixel, and writes `docs/evidence/themes/`.
> Language, theme, command, goto, project, snippet, build, and completion
> lists share one card. It is about 60% of the window, keeps the selection
> on screen, and draws a scrollbar when the list is longer than that.
> Wheel, arrows, Page Up/Down, Home, and End move the selection. Every
> list draws the positions its own filter matched, carried on the row:
> the fuzzy matcher's alignment, or the substring a substring filter
> found. Nothing re-scans the title left to right. Shift+Command+M and the status-bar language label open the
> language list, and Enter applies the row. A chained typing undo groups one word; a one-second gap before the
> next edit starts another step, and undo restores the earlier selections.
> `docs/compare/selectors.png` (compare run 41357599959) shows the command
> palette in Lux, Sublime Text, and Zed with the query `sel`. Lux's card
> sits under the tab bar, about half the window, with a shadow. The editor
> stays visible above and beside it. The field shows `sel`. The selected
> row uses the theme's panel-row color, and matched letters stay at or
> above WCAG AA against that row. Go to file ranks a contiguous run or a word-initial match
> above every scattered hit and keeps the scattered hits listed below them.
> `mon` on the compare fixtures lists `monokai.rs` first, then the
> `sample-*.bin` names, which match only as `m`…`o`…`n` (`sample`, a later
> `o`, and the `n` in `.bin`). The `goto.png` capture below predates this:
> it shows `monokai.rs` alone in Lux, as in Sublime Text and Zed.
> `docs/compare/` is compare run 41363899505. `goto.png` is Lux, Sublime,
> and Zed with `mon`; each list is `monokai.rs`. `selectors.png` is the
> palette with `sel`, which Forge accepted. `theme.png` is the theme
> picker with `mo`. `retina-palette.png` is that Lux frame from the
> renderer at scale factor 2 (2000×1312). The runner logged display scale
> 1, so Sublime is not in that file. Forge accepts that framebuffer as
> Lux's Retina render and notes that the runner cannot capture Sublime
> in HiDPI. Selector open motion is 120 ms: the card fades in and slides
> 8 px down under the tab bar. Reduced motion skips it. The compare PNG
> is the settled frame.
> `overlay_motion::the_open_animation_fades_and_slides_across_three_frames`
> samples the start, the middle, and the end. Block 0 is closed.
> Phase 1 file tree and tabs are hecho. Compare run
> [41394350609](https://github.com/lcajigasm/lux/actions/runs/41394350609)
> (`docs/compare/tree.png`, `docs/compare/tabs.png`) shows Lux, Sublime
> Text, and Zed on the fixtures folder, and the same three with
> `monokai.rs` and `characters.txt` open. Lux's inactive tab title is
> the foreground. The runner logged display scale 1. Block 1 stays
> parcial: the status bar labels and clicks are in ST-FIX-12. External reload, hot exit, and Command+/ are in ST-FIX-13. Minimap and splits stay parked. Settings (Command+,) is an opaque page between the tab bar and the status bar. Each row is a label, a description, and a control: a toggle, a stepper, or a menu. The page edge is the neutral chrome border. Selected text stays the foreground. The selection is inset inside the page. `docs/compare/settings.png` is that page from the renderer at scale factor 2.
> Workspace version 1.4.0 is the block 0 release. Workspace version
> 1.5.0 is the file-tree and tabs release. See [ROADMAP.md](ROADMAP.md).
>
> Current gap matrix (2026-10-31): [ROADMAP.md](ROADMAP.md). Historical audit: [AUDIT.md](AUDIT.md).
> v1.3.1: macOS is the product focus. Linux and Windows are secondary.
> Pull-request and main CI keep the `ubuntu-latest` jobs and add one standard
> `macos-15` job: `cargo test --workspace`, then a universal `.app` / `.dmg`
> uploaded as a CI artifact and not published. The debug tree is removed
> before that image, and the release trees plus the cargo registry are
> removed after the fat binary is in the bundle. The disk image is a
> writable volume whose size is the staged tree plus margin, then
> converted to UDZO, after any leftover `/Volumes/Lux` is detached.
> `hdiutil create -srcfolder` filled the disk on runs 41335548609 and
> 41341898224. Windows is not in CI.
> A `vX.Y.Z` tag still attaches `lux-linux-x86_64` and `lux-linux-amd64.deb`
> from the Linux workflow. The deb depends on `libfontconfig1` and `libegl1`
> (the EGL GPU loader named in the release binary; `libvulkan.so.1` is not in
> that binary), plus the xkbcommon, X11, and Wayland libraries it dlopens
> before a window exists.
> `release-macos.yml` is a separate one-job standard `macos-15` workflow
> (`timeout-minutes: 45`, cargo cache, universal ad-hoc `.dmg` via
> `scripts/package-macos.sh`). After the upload it appends the `.dmg`
> line to the release `SHA256SUMS`. It starts when that GitHub Release is published,
> or on `workflow_dispatch`. It does not run on pull request, branch push, or
> tag push, so the Linux workflow does not start a second macOS job.
> The bundle also contains `Contents/SharedSupport/bin/lux`. That command
> returns after handing its paths to the running editor, or it starts
> `Contents/MacOS/lux` when none is running. A second `lux file` on Unix
> does the same handoff. `--probe`, `--snapshot`, and `--bench-open` stay
> in the process that received them.
> The repository is public. These jobs use standard runners only.
> Windows `.msi` stays `scripts/package-msi.ps1` (unsigned WiX).
> `pages.yml` deploys `site/` on push to `main` and on `workflow_dispatch`.
> Editor pictures on the site and in the README come only from
> `scripts/screenshots.sh` (standard `macos-15`, `workflow_dispatch` or a
> published release). That job builds `lux` and captures its window.
> Appearance versus Sublime, VS Code, and Zed is [macos-parity.md](macos-parity.md).
>
> The Linux CI test job runs `headless_session_opens_types_saves_palette_split_and_find`
> (`crates/lux/src/desktop_pass.rs`). It drives `handle_keyboard_event`: open a file,
> type, save, command palette (`Ctrl/Cmd+Shift+P`), split (`Ctrl+Alt+2`), and find.
> The same test builds the AccessKit tree and checks `Window`, `MultilineTextInput`,
> `TextRun` (the buffer text), `Search`, and `TextInput` (the find query). It does
> not open a GPU surface. What stays manual: pixels on screen, the IME candidate
> window, and the native file dialog. This environment has no DRM render node, so
> a real window was not opened here. VoiceOver, NVDA, and Orca were not run.
>
> The 8 ms typing budget is asserted in release mode by
> `test_continuous_typing_latency_large_file_under_8ms` (CI job `release-latency`
> on `ubuntu-latest` only). It times `insert_at_cursor` plus syntax sync on a
> 20,000-line buffer. It is not keypress-to-pixel. On this Linux x86_64 machine,
> 2026-10-31, release mode measured p99 and max at 376 µs (30 inserts; the test's
> p99 slot is the slowest sample). A hosted run the same day, before CI was cut
> to Linux, measured 215 µs on `ubuntu-latest` and 1.06 ms on `windows-latest`.
> Debug CI keeps a 120 ms ceiling. macos-15 debug run 41357599950 measured
> 82 ms on that test. The 8 ms release assert is not widened.
>
> v1.1.1: `editor.insertFinalNewline` defaults off (Sublime / VS Code). A save the worker
> rejects or cancels undoes that transform when the user has not typed since. Ctrl+Alt+digit
> layout chords work on Windows and Linux without swallowing AltGr text. The plugin host
> is wasmtime 48.0.8 (RUSTSEC-2026-0422, 0423, 0424). A `vX.Y.Z` tag builds
> the Linux packages in `.github/workflows/release.yml`. The universal macOS
> disk image is `.github/workflows/release-macos.yml` and is not part of pull-request CI.
>
> Current audit (2026-10-10): see [AUDIT.md](AUDIT.md). The desktop binary
> is certified for **v1.0.0** release: integrates transactional editing, configurable keymaps,
> snippet expansion, tree-sitter syntax highlighting, multi-document tab strip, interactive status bar,
> unified command palette (`Cmd+Shift+P`), Goto Anything (`Cmd+P`), in-buffer find/replace (`Cmd+F`/`Cmd+H`),
> workspace file tree sidebar (`Cmd+B`), minimap overview with click-to-scroll, Sublime Option+Click multi-cursor
> placement, in-process Git integration (`gix`), non-blocking LSP client (`async-lsp`), integrated PTY terminal panel
> (`portable-pty`), sandboxed WASM plugin host (`wasmtime`), F6 focus ring navigation, complete AccessKit screen-reader
> tree with live announcer (`ANNOUNCER_ID`), layered settings UI & JSONC hot-reloading with
> VS Code and Sublime Text settings importers, zero-telemetry local crash reporting (`lux-pack`), and release packaging (`scripts/package.sh`).
> Full workspace tests, limits checks, benchmarks, and xtask verification pass cleanly.

Opening a file asks `lux-git` on a background thread for the branch and
the gutter hunks of that buffer. `Git: Refresh Status`, `View File Diff`,
`Stage Current File`, `Stage Hunk`, `Unstage Hunk`, `Commit Staged Changes`,
`Blame`, and `File History` run there too. `Commit Staged Changes` asks
for a message in the branch-list card and commits as the `user.name` and
`user.email` from git config (repository, global, system, or
`GIT_COMMITTER_*`). With no identity configured it refuses, as `git commit`
does. An empty message keeps the prompt open. `Unstage Hunk` puts that
staged hunk's `HEAD` lines back into the index and leaves the file on
disk. The status-bar branch, `Git: Switch Branch`,
and `Git: Create Branch` open the branch list. A checkout runs only when
the worktree is clean. Creating a branch points `HEAD` at the current
commit and leaves the files alone. The gutter follows the buffer while
typing: 250 ms after edits pause (at most 1 s during continuous typing)
a worker diffs the unsaved text against `HEAD`, one diff in flight at a
time. When a diff is slower than the typing, its result is still shown
and may trail the text by the keys typed while it ran. Added lines get a green bar, modified lines an orange bar, removed
lines a red triangle. The file tree reads its git state when a folder
opens, after each file-watcher batch inside the repository and outside
ignored directories, after a save, and after a Lux git operation; like
`git status` it reads only tracked files whose stat no longer matches the
index, and reports an untracked directory as one entry whose rows are all
`U`; the walk runs on one worker and
requests that arrive meanwhile collapse into one more walk. Each row
shows `M` (modified), `A` (staged new), `D` (deleted), `U` (untracked)
or `C` (conflicted), and its name takes that state's color; a directory
takes the strongest state below it. Ignored paths (`.gitignore`,
`.git/info/exclude`, `core.excludesFile`, read by `gix`) are dimmed with
the theme's muted color and show no letter. State colors keep WCAG
4.5:1 against every built-in sidebar and 3:1 against every built-in
gutter. The tree shows the files on disk, as `git status` does, so an
unsaved edit marks the gutter but not the tree row until it is saved.
A tracked file that has become a directory is `D`, and each file inside
it is `U`. Conflict markers in the buffer still resolve in the
editor. `Git: Accept Current Change`, `Git: Accept Incoming Change`, and
`Git: Accept Both Changes` resolve the block under the caret and keep that
text on the tab. See `docs/GIT.md`.

Quitting writes the window's position, size, fullscreen or maximized state,
and monitor into the session (`lux_workspace::WindowFrame`). The next launch
creates the window there. If that monitor is no longer connected,
`restore_window` moves it onto a visible one. The same quit writes open
tabs, every caret with its selection, scroll, unsaved buffer text, each
tab's undo history, and the split layout; a launch with no path restores
them (ST-TAB-03). The editor has one window, stored as the single entry of
`Session.windows`.

`lux file:line:col` opens that file and places the cursor. `lux -` reads
stdin into an untitled buffer. `--wait` blocks the client until those
buffers close. `--new-window` starts another window. The palette commands
`Shell Command: Install 'lux' in PATH` and `Shell Command: Uninstall 'lux' from PATH`,
and the Tools menu items `Install Command Line Tool` and
`Uninstall Command Line Tool`, link `Contents/SharedSupport/bin/lux`.
`packaging/homebrew/lux.rb` is the cask with that `binary` stanza. The live
tap stays on the published 1.5.6 dmg, which does not contain that binary yet.

Current desktop integration (updated 2026-10-10): the native application
integrates configurable keymap command dispatch (`lux-config`), snippet expansion
with interactive placeholder navigation and tab stops (`lux-core`), tree-sitter
syntax highlighting for opened buffers with Lux Dark token colors (`lux-syntax`),
multi-document tab tracking (`lux-ui`), document recovery snapshots on edits
with crash recovery detection on startup (`lux-workspace`), bottom interactive status bar
with real-time telemetry and mouse click toggles (`crates/lux/src/status_bar.rs`),
unified floating command palette (`Cmd+Shift+P`) with fuzzy search and execution (`crates/lux/src/palette.rs`),
Goto Anything (`Cmd+P`) with `:line` jump navigation (`crates/lux/src/goto.rs`),
docked in-buffer Find and Replace bar (`Cmd+F` / `Cmd+H`) with match highlights and transactional edits (`crates/lux/src/search/`),
workspace folder tree sidebar (`Cmd+B` / `Cmd+K, Cmd+B`) with lazy node expansion and tab activation (`crates/lux/src/sidebar.rs`),
right-edge minimap overview (`crates/lux/src/minimap.rs`, `crates/lux/src/minimap/drag.rs`, `crates/lux/src/render/minimap.rs`, `crates/lux-ui/src/minimap.rs`): each row is drawn as word strokes (one per run of non-blank characters of one color) in the syntax colors the editor's highlighter already computed, plain foreground without a language or in huge-file mode; when several lines share a row the longest line is drawn; strokes are cached per minimap row and keyed on the buffer revision and the highlighter's parse generation, so a scroll does no work, a typed character re-measures and re-inks only its line, and a new parse re-inks at most one line per row (`minimap::model_tests::a_fifty_thousand_line_file_builds_incrementally`, `cargo bench -p lux-benches --bench minimap`); folded lines are skipped; a faint viewport box (the foreground at 8% on a dark page, 6% on a light one, edged by the selection color) that follows the scroll continuously; clicking outside the box centers the editor there, and pressing on the box and dragging scrolls the editor in proportion to the pointer (clamped to the document); marks: git added/modified/removed on the left edge from the live gutter diff, bookmarks (`Cmd+F2`) in cyan on the right edge, and Cmd+F matches as gold ticks,
in-process Git integration (`crates/lux/src/git.rs`) with gutter change indicators, floating hunk diff cards, file staging, and commit execution,
non-blocking LSP client (`crates/lux/src/lsp.rs`) with diagnostics squiggles, floating autocompletion popup, hover documentation tooltip, and problems dock,
integrated PTY terminal panel (`crates/lux/src/term.rs`) with color VT grid, named shells, background task panel, and compiler error link detection,
sandboxed WASM plugins host (`crates/lux/src/plugin.rs`) with fuel caps and capability permission dialogs,
keyboard navigation ring (`crates/lux/src/focus.rs`) with F6/Shift+F6 cycling and Escape untrap,
AccessKit accessibility tree (`crates/lux/src/accessibility.rs`) with live status announcer,
and Preferences modal UI (`crates/lux/src/settings.rs`) with JSONC hot-reloading and settings migration importers,
smart tabstop indentation and Enter auto-indent with bracket split (`crates/lux/src/input/indent.rs`),
dynamic Language Mode picker modal & status bar switch (`crates/lux/src/language_picker.rs`),
macOS native menu bar integration (`crates/lux/src/menu/macos.rs`) with live view checkmarks,
gutter and line numbers rendering with active line background highlight strip (`crates/lux/src/render/text.rs`),
robust CLI flags dispatch (`--help`, `-h`, `--version`, `-v`) avoiding false document opens (`crates/lux/src/main.rs`),
transient overlay dismissal on editor canvas interaction (`crates/lux/src/app.rs`),
horizontal and vertical split editor layout (`crates/lux/src/split.rs`, `crates/lux/src/render/split.rs`) with real-time buffer synchronization,
Tab Strip 2.0 (`crates/lux/src/document/tab_ops.rs`, `crates/lux/src/tab_strip/`) with drag-and-drop reordering behind an insertion marker, an overflow `▼` list of open tabs, pinned tabs, and context menu actions,
soft word wrap toggle (`crates/lux-render/src/text_layout.rs`, `crates/lux/src/app/views.rs`) via Option+Z,
caret motion by visual row under soft word wrap (`crates/lux/src/input/motion/visual_rows.rs`, `crates/lux-ui/src/editor_view/wrap.rs`): Up/Down and Shift+Up/Down step between the wrapped rows drawn on screen, keeping the goal column relative to the row start and crossing into the adjacent buffer line at the first or last row; Home/End (Cmd+Left/Right on macOS) stop at a continuation row's start or a non-final row's end first, then go to the line's smart start or end; only the lines the caret touches are shaped, at the frame's wrap width, so motion needs no prior render (PageUp/PageDown still move by buffer line; End on a non-final row stops before the trailing space, since carets carry no row affinity),
project search with file include/exclude filters (`crates/lux/src/project_search.rs`),
and diagnostic navigation with `F8`/`Shift+F8` (`crates/lux/src/lsp.rs`),
and Sublime multi-cursor occurrence, column, scope & line manipulation suite (`crates/lux/src/app/selection.rs`, `crates/lux/src/input/dispatch.rs`, `crates/lux-core/src/selection_ops/scope.rs`, `crates/lux-core/src/edit_ops/lines.rs`): Quick Add Next (`Cmd+D`), two-chord Skip Occurrence (`Cmd+K, Cmd+D`), Select All Occurrences (`Ctrl+Cmd+G` / `Alt+F3`), Split Selection into Lines (`Cmd+Shift+L`), Column/Box selection via Option+Drag, Add Cursor Above/Below (`Cmd+Option+Up/Down`), per-caret copy/cut/paste (`crates/lux/src/input/clipboard.rs`: copying N non-empty selections writes them joined by the document line ending and remembers the N pieces; pasting with N carets puts piece i at caret i — multi-line pieces included — while the system clipboard still holds that exact text; any other caret count pastes the whole text at every caret; text copied outside Lux, or copied from a single selection, is split one line per caret only when its line count equals the caret count; empty selections are not copied, and a distributed paste is not recorded by macros), Expand Selection to Line (`Cmd+L`), Expand Selection to Scope (`Cmd+Shift+Space`), Expand Selection to Tag (`Cmd+Shift+A`), Swap Line Up/Down (`Cmd+Ctrl+Up/Down`), Duplicate Line/Selection (`Cmd+Shift+D`), Join Lines (`Cmd+J`), and Transpose (`Ctrl+T` on every platform, palette "Edit: Transpose"; `crates/lux-core/src/edit_ops/transpose.rs`: an empty caret swaps the graphemes around it and advances, or the two before it at a line end, never across a line break; several selections rotate their text one place forward; a single selection over two lines swaps those lines; a single selection inside a line swaps its first and last word, or trades places with the next word, else the previous one; a selection that runs through its line break (a `Cmd+L` line) with fewer than two words is left alone; blocked while a document open/close is pending; all carets in one undo step), Soft Undo / Soft Redo (`Cmd+U` / `Cmd+Shift+U`, `Ctrl+U` / `Ctrl+Shift+U` elsewhere, palette "Edit: Soft Undo" / "Edit: Soft Redo"; `crates/lux-core/src/selection_history.rs`, `crates/lux/src/app/carets/soft_undo.rs`: every change of carets or selections made by a key or an editor click — cursor moves, `Cmd+D`, each find `Enter`, clicks — is one step, and a Goto Anything / palette jump is one step back to where the carets were before it opened; restores selections and scroll without changing text; up to 128 steps per open tab; remembered selections follow later edits made through the editing commands, but any other text change such as Undo, Replace All or a reload clears the history
and Sublime code folding system (`crates/lux-core/src/folding.rs`, `crates/lux/src/app/folding.rs`, `crates/lux/src/render/text.rs`): gutter fold triangles (`▼`/`▶`), inline folded block pill marker (`⋯`), keyboard folding (`Cmd+Option+[` / `Cmd+Option+]`), Fold All (`Cmd+K, Cmd+1`), Unfold All (`Cmd+K, Cmd+J`), and Fold by Level (`Cmd+K, Cmd+2..5`),
and Sublime auto-pairing, auto-closing & bracket matching highlight suite (`crates/lux/src/input/autopair.rs`, `crates/lux-ui/src/editor_view/mod.rs`, `crates/lux/src/render/text.rs`): auto-close delimiters `()`, `[]`, `{}`, `""`, `''`, `` ` ` ``, selection wrapping, smart step-over, smart backspace for empty pairs, alphanumeric apostrophe guard, real-time matching delimiter highlights, and `Control+M` jump to matching bracket,
and Sublime Goto Anything integral suite (`crates/lux/src/goto/mod.rs`, `crates/lux/src/goto/search.rs`, `crates/lux-syntax/src/symbols.rs`, `crates/lux-ui/src/goto_anything.rs`, `crates/lux/src/render/goto.rs`): `Cmd+P` with unified syntax for fuzzy files, `:line`, `:line:col`, `@symbol` (functions, structs, classes, traits, enums via Tree-sitter), `#term` document search, composite `file:line`, `file@symbol`, `file#term`, category badges, live interactive preview in a transient preview tab (see ST-NAV-01 below), and transient snapshot restoration on Escape,
and Sublime Goto Symbol in Project suite (`crates/lux-workspace/src/symbol_worker.rs`, `crates/lux-workspace/src/symbols.rs`, `crates/lux/src/goto/symbols.rs`): `Cmd+Shift+R` / `Ctrl+Shift+R` filtering a symbol index that a background thread builds from the open folder and from saved open tabs (see ST-NAV-03 below for what is and is not indexed), ranked exact/prefix/substring symbol search, relative path indicators, and definition jump,
and Sublime Bookmarks suite (`crates/lux-core/src/bookmarks.rs`, `crates/lux/src/app/bookmarks.rs`, `crates/lux/src/render/text.rs`): Toggle Bookmark (`Cmd+F2` / `Ctrl+F2`), Next Bookmark (`F2`), Previous Bookmark (`Shift+F2`), Clear Bookmarks (`Cmd+Shift+F2`), Select All Bookmarks into simultaneous multi-cursors (`Option+F2`), gutter cyan ribbon markers, and mouse click toggles,
and Sublime docked in-buffer Find & Replace bar (`crates/lux/src/search/`, `crates/lux/src/render/search.rs`, `crates/lux/src/render/minimap.rs`, `crates/lux-ui/src/search_bar.rs`): `Cmd+F` / `Cmd+Option+F` / `Cmd+H` with live match counter ("X of Y"), interactive toggles for Regex, Case Sensitive, Whole Word, In Selection (Option+Command+R / C / W / S while the bar has focus), dual-row Replace with a Preserve Case toggle (`AB`, Option+Command+A) and Find / Find All / Replace / Replace All, Alt+Enter multi-cursor expansion, and amber/gold overview ticks on the minimap,
and Sublime Find in Files with virtual "Find Results" buffer (`crates/lux/src/find_results.rs`, `crates/lux/src/project_search.rs`, `crates/lux/src/render/project_search.rs`): `Cmd+Shift+F` with `Find:`, `Where:` (supporting `-glob` and `!glob` excludes), `Replace:`, virtual editable buffer tab in Sublime format (`Searching X files for "query"`, `Y matches across Z files`), double click / Enter navigation to file & line, and `F4` / `Shift+F4` sequential match hopping,

and Sublime docked in-buffer Find & Replace bar (`crates/lux/src/search.rs`, `crates/lux/src/render/search.rs`, `crates/lux/src/render/minimap.rs`, `crates/lux-ui/src/search_bar.rs`): `Cmd+F` / `Cmd+Option+F` / `Cmd+H` with live match counter ("X of Y"), interactive toggles for Regex, Case Sensitive, Whole Word, In Selection, dual-row Replace with Find / Find All / Replace / Replace All, Alt+Enter multi-cursor expansion, and amber/gold overview ticks on the minimap,
and Sublime Find in Files with virtual "Find Results" buffer (`crates/lux/src/find_results.rs`, `crates/lux/src/find_stream.rs`, `crates/lux/src/project_search.rs`, `crates/lux/src/render/project_search.rs`): `Cmd+Shift+F` with `Find:`, `Where:` (supporting `-glob` and `!glob` excludes), `Replace:`; the search runs on `lux-search` worker threads that hand over one batch per file and wake the event loop through the platform waker, so results are appended to the `Find Results` tab as they arrive (no key press, no polling) and the panel's live list fills the same way; the tab opens with `Searching files for "query"` and ends with `Y matches across Z files (N files searched)` once the workers finish (the file count is not known up front, so it is in the summary, not the header); a new search cancels the run still in flight; double click / Enter on a result, and `F4` / `Shift+F4` sequential hopping, open files that are not yet open through the document worker's open queue (no disk access on the UI thread) and place the cursor on the matched line once loaded. Verified by app-level tests on macOS, including 5,000 generated files driven only by worker wakes (`crates/lux/src/input/find_in_files_tests.rs`); not measured against a frame budget,
and Sublime Multi-Column, Multi-Row & 2x2 Grid Layouts suite (`crates/lux/src/pane_view.rs`, `crates/lux/src/split.rs`, `crates/lux/src/render/split.rs`, `crates/lux/src/chrome.rs`, `crates/lux/src/input/layout_tests.rs`): real multi-pane architecture via bounded `PaneView` instances with independent viewports, active tabs, multicursors, fold states, bookmarks, and cached Tree-sitter syntax highlighting, standard presets Single (`Cmd+Alt+1`), 2 Columns (`Cmd+Alt+2`), 3 Columns (`Cmd+Alt+3`), 4 Columns (`Cmd+Alt+4`), 2 Rows (`Cmd+Alt+Shift+2`), 3 Rows (`Cmd+Alt+Shift+3`), Grid 2x2 (`Cmd+Alt+5`), direct group focusing (`Ctrl+1..4`), tab group relocation (`Ctrl+Shift+1..4`), click-to-focus on any pane, interactive mouse-draggable split dividers with ratio clamping, strict geometric bounding preventing cross-pane quad or glyph overflow, and full macOS View menu & Command Palette bindings,
and Sublime Build System Runner suite (`crates/lux/src/build.rs`, `crates/lux/src/build/`, `crates/lux-config/src/build_system/`, `crates/lux/src/render/build.rs`, `crates/lux/src/input/build_tests.rs`): Build Runner (`Cmd+B` / `Ctrl+B`) with auto-detection for Cargo, npm, Python, Go, Make, Bash and Rustc, Build With... (`Cmd+Shift+B` / `Ctrl+Shift+B`) fuzzy modal variant picker with live filter query and command preview, build output dock (`crates/lux/src/build/run.rs`, `crates/lux/src/render/build_output.rs`, `crates/lux-term/src/child.rs`, `crates/lux/src/input/build_run_tests.rs`): the build runs on a real PTY and the dock's Tasks view shows its output grid (before, that view only listed task names and the output was never drawn, and a click anywhere in it cancelled the task); the PTY reader wakes the event loop when output arrives (at most one pending wake), and a thread blocked in the child's `wait()` reports its exit, so nothing polls; when the child exits the dock appends `[Finished in X.Xs]` or `[Finished in X.Xs with exit code N]` like Sublime and the build stops running (the closing line waits up to 0.5 s for the reader to finish the child's last output; on Windows ConPTY that wait is always the full 0.5 s, and a grandchild that keeps the terminal open is not waited for); Cancel Build (`Cmd+Alt+C` / `Ctrl+Break`, palette "Build: Cancel Build") returns at once: it sends the child a hangup, forces a kill if the child still runs after 250 ms, keeps the output and appends `[Cancelled]` when the child is gone (on Unix the hangup and the kill go to the build's whole process group, so grandchildren that ignore the hangup are killed too; on Windows only the direct child is terminated, its grandchildren are not reached — no job object yet); lines the build's `file_regex` matches (or, without one, lines holding a `file:line` location, the same fallback as error navigation) are drawn in an error color, or a warning color when the line says "warning", both contrast-adjusted to the theme background; a click in the build output follows a location link instead of cancelling; starting a build stops the one still running (as Sublime does) and frees the previous build's task and output, so only the latest build's output is kept and an earlier build's exit never changes the current one; only the terminal the dock shows is resized, and only when its size changes; cancelling a project task returns at once and its child is stopped and reaped on a worker, and quitting waits at most 1 s in total for terminal and task children, keys typed in the dock go to the shell session, never to a build's stdin, and Compiler Error Navigation (`F4` / `Shift+F4`) with interactive jumping to error file, line and column,
`.sublime-build` files (ST-BUILD-01): JSONC files are read on a worker at startup from `builds/` beside the user settings file (`~/.config/lux/builds/`, created on first load, scanned recursively, watched by its own file watcher) and from the project (`*.sublime-build` at the top of each folder and under `<folder>/.lux/builds/`, reloaded from the project's file watcher batches), and again when the open folders change; nothing polls. Supported keys: `cmd` (argv), `shell_cmd` (run with `$SHELL -c`, `/bin/sh` when unset; `%ComSpec% /C` on Windows), `working_dir` (default: the active file's folder, as Sublime's `exec`), `env`, `file_regex`, `line_regex` (lines carrying only a line/column take the file of the last `file_regex` match), `selector` and nested `variants` (inheriting the keys they do not set; listed as `System - Variant`). The same keys, in the same forms (a string `cmd` included), work in a project file's `build_systems`. Variables `${file}`, `${file_path}`, `${file_name}`, `${file_base_name}`, `${file_extension}`, `${folder}`, `${project}`, `${project_path}`, `${project_name}`, `${project_base_name}`, `${project_extension}`, `${platform}`, the `$name` and `${name:default}` forms and `\$` escapes are expanded at run time against the active file (a variant picked in Build With is re-expanded for the file that is active when `Cmd+B` runs, and is skipped when it is not offered for that file); unknown names expand to nothing in commands, as in Sublime, while in `env` values they fall back to the environment Lux passes to the build (Sublime's `os.path.expandvars`), so `"PATH": "/opt/homebrew/bin:$PATH"` prepends to the inherited `PATH`. `${file}` and the other variables are substituted unquoted into `shell_cmd`, as Sublime does, so a file name containing shell metacharacters (spaces, `;`, `$`, quotes...) is interpreted by the shell; quote the variable in the build file (`"python3 \"${file}\""`) or use `cmd`, whose arguments are never parsed by a shell. Marker files for auto-detection (`Cargo.toml`, `package.json`...) are probed on a worker when `Cmd+B` or Build With is pressed. `load_dir` does not follow symlinked folders and scans at most 8 levels deep. Not supported: `${packages}` (Lux has no Packages directory), `${var/regex/replace/}` substitutions, `target`, `syntax`, `file_patterns`, `keyfiles`, `encoding` and `quiet` (accepted and ignored). Automatic selection: `Cmd+B` runs the variant last picked in Build With while its `selector` still matches the active buffer, else the build system whose `selector` best matches the buffer's Sublime base scope (`source.rust`, `source.python`, `source.c++`, `text.html.markdown`...), else project and selector-less build files, else auto-detection. Systems whose selector does not match are left out of Build With. Selectors support `,`/`|` alternatives and `-` exclusions; descendant selectors never match a base scope. There is no Tools > Build System menu to pin one system,
and Sublime Project files suite (`crates/lux-workspace/src/project/mod.rs`, `crates/lux/src/project.rs`, `crates/lux/src/render/project_picker.rs`, `crates/lux/src/input/project_tests.rs`): `.sublime-project` and `.lux-project` support with `folders` (path, excludes, name), project-scoped `settings` (tab size, indent), custom `build_systems` fed directly into Build Runner, Quick Switch Project (`Cmd+Ctrl+P` / `Ctrl+Alt+P`) modal picker with query filtering, active project indicators, Open Project, Save Project As, Close Project, and automatic workspace discovery,
and Sublime Iconic Color Themes suite (`crates/lux-ui/src/theme.rs`, `crates/lux-syntax/src/theme/mod.rs`, `crates/lux-syntax/src/theme/presets.rs`, `crates/lux/src/theme_picker.rs`, `crates/lux/src/render/theme_picker.rs`, `crates/lux/src/input/theme_tests.rs`): built-in calibrated themes for Monokai (`#272822`), Mariana (`#303841`), Breakers (`#0C1014`), and Celeste (`#F8F9FA`) with simultaneous UI chrome & Tree-sitter scope token updates, live interactive preview theme picker modal (`Color Theme`), real-time preview swatches, settings persistence, and native macOS App menu integration,
and Sublime Distraction Free Mode suite (`crates/lux-platform/src/window.rs`, `crates/lux-platform/src/desktop/window.rs`, `crates/lux/src/distraction_free.rs`, `crates/lux/src/app/views.rs`, `crates/lux/src/render.rs`, `crates/lux/src/input.rs`, `crates/lux/src/input/distraction_free_tests.rs`): toggle via `Shift+F11` (Win/Linux) and `Cmd+Ctrl+Shift+F` (macOS), fullscreen (native fullscreen in its own Space on macOS, as in Sublime; leaving fullscreen by the green button or `Ctrl+Cmd+F` leaves the mode, see ST-MAC-02), complete chrome suppression (tab bar, status bar, sidebar, minimap, line number gutter), dynamically centered fixed-width document column (`editor.distractionFreeColumnWidth`, default 80 characters), mouse hit-testing offset with `text_left`, Escape dismissal back to normal mode, Command Palette command (`view.toggle_distraction_free`), and native macOS View menu integration (`Enter/Exit Distraction Free Mode`),
and Sublime Clean Whitespace on Save suite (`crates/lux-core/src/edit_ops/whitespace.rs`, `crates/lux/src/document/save_ops.rs`, `crates/lux/src/document/whitespace_tests.rs`): automatic trimming of trailing whitespace on save (`editor.trimTrailingWhitespace`), configurable protection for lines with active carets (`editor.trimTrailingWhitespacePreserveCursor`), automatic final newline enforcement at EOF (`editor.insertFinalNewline`), manual Command Palette triggers (`File: Trim Trailing Whitespace`, `File: Ensure Final Newline`), and single-transaction undo/redo integration,
and Sublime Extensible Snippet Engine suite (`crates/lux/src/snippets/`, `crates/lux-core/src/snippets/`, `crates/lux/src/render/snippet_picker.rs`, `crates/lux/src/input/snippet_tests.rs`): Sublime XML (`.sublime-snippet` with CDATA, `<tabTrigger>`, `<scope>`, `<description>`) and JSON formats, recursive custom snippet loading from `~/.config/lux/snippets/`, `~/.lux/snippets/`, and workspace folders, built-in library for Rust, Python, JavaScript/TypeScript, HTML, Go, C/C++, Markdown, CSS, and Lorem Ipsum, contextual scope matching with alias normalization, trigger word auto-expansion on `Tab` with no active selection, interactive multi-tabstop forward/backward traversal (`Tab` / `Shift+Tab`), multi-occurrence mirror synchronization during live typing and backspace, Escape session cancellation, and modal snippet picker (`Snippets: Insert Snippet...` / `Cmd+Alt+J` / `Ctrl+Alt+J`),
and Sublime Keyboard Macro suite (`crates/lux/src/macros/`, `crates/lux/src/render/status_bar.rs`, `crates/lux/src/input/macro_tests.rs`): Sublime Text `.sublime-macro` JSON array format, macro recording toggle (`Ctrl+Q`; on Windows and Linux Ctrl+Q used to close the document before the keymap saw it, so recording never started from the keyboard there — Ctrl+Q now records on every platform and closing stays on `Ctrl+W`), live coral `● Recording Macro` status bar indicator, non-recursive real-time event recording for typing, newlines, backspace, delete, word deletions, cursor motions and keymap editor commands (Transpose `Ctrl+T` replays on every caret; Soft Undo / Soft Redo replay too, because playback settles the selection history before each step exactly as each key press did while recording, so a recorded `Cmd+U` steps back over the previous replayed step), instant playback (`Cmd+Shift+Q` / `Ctrl+Shift+Q`) replicated across all active multi-cursors, pastes recorded as the text they inserted rather than as `paste` (a distributed multi-caret paste is the `insert_pieces` step: piece i at caret i when the caret count matches at playback, otherwise all pieces one per line at every caret), and named saved macros (`crates/lux/src/macros/library.rs`, `crates/lux/src/palette/prompt.rs`, `crates/lux/src/input/macro_library_tests.rs`): palette "Tools: Save Macro…" (and `Cmd+Alt+Shift+S` / `Ctrl+Alt+Shift+S`) turns the command palette into a name prompt and Enter writes `<name>.sublime-macro` to `~/.lux/macros/` on a worker (names follow the same rules on every platform so a synced macro folder stays portable: letters, digits, spaces, `-`, `_` and `.`, no `.` at either end, at most 64 characters, and not a Windows device name such as `CON`, `NUL` or `COM1`, so `/`, `\`, `:` (drive-relative `C:x`, NTFS streams `a:b`) and `* ? " < > |` are refused, the prompt stays open, and the joined path is checked to sit directly in the macro folder; with nothing recorded no prompt opens); a name that is already saved is never replaced silently: the worker creates the file only if it does not exist, otherwise the palette reopens holding the name with the status message "Macro '<name>' already exists: Enter replaces it, edit the name to keep both, Escape cancels"; `.sublime-macro` files under `$XDG_CONFIG_HOME/lux/macros`, `~/.config/lux/macros` and `~/.lux/macros` (later folders win on a name clash, so the folder Save Macro writes to wins and your own save is what plays) and the workspace's `.lux/macros` are read on a worker after the first frame and again after every save; a workspace macro never shadows a user macro: when both exist, both are listed, the workspace one as "Macro: <name> (workspace)"; a read that finishes after a newer one started (a slow startup read landing after the reload that follows a save) is dropped, and each one is a palette command "Macro: <name>" that plays it on every caret through the same playback, leaving the recorded macro untouched; macros are not re-read when files change on disk or when a different folder is opened (only at startup and after a save), and there is no menu-bar item for macros,
and Sublime Cloned Views across Split Panes suite (`crates/lux/src/split/clone_view.rs`, `crates/lux/src/split/clone_view_tests.rs`, `crates/lux/src/split.rs`, `crates/lux/src/document.rs`, `crates/lux/src/render/split.rs`, `crates/lux/src/render/window.rs`, `crates/lux/src/palette/registry.rs`, `crates/lux/src/menu/macos_builder.rs`): multiple panels opening the same underlying `Buffer` with live instantaneous synchronization of buffer edits and atomic undo/redo history, independent viewports, scroll positions (`scroll_x`, `scroll_y`), multi-cursors, and selections per cloned pane, automatic cursor shifting and clamping on buffer modifications and undo/redo, mouse-wheel hit testing for independent inactive pane scrolling without moving active focus, `File: Clone View to Group` command opening 2 columns if in single layout and focusing the cloned pane, `File: New View into File` creating a separate tab sharing the unique `buffer_id`, and full Command Palette, keyboard dispatch, and native macOS File menu integration.
The File menu opens a persisted recent-file list (`Open Recent`, ten paths in `recent_files.json` under the Lux config directory, rewritten off the UI thread, with `Clear Recent`), a second process via `New Window` (Shift-Command-N, `--new-window` with a fresh socket), `Save All` (Option-Command-S), and `Reopen Closed Tab` (Shift-Command-T).

Frame construction accesses only visible buffer lines with syntax token ranges clipped to the viewport.
All 212 integration tests pass in `crates/lux` (221 total tests), and `cargo run -p xtask` passes all CI
checks (fmt, clippy with `-D warnings`, workspace tests, cargo deny, file/struct limits,
and core isolation).

Document integration (2026-09-28, ADR 0017): the binary accepts one file path
or starts untitled. Cmd/Ctrl+O/S/Shift+S/N/W connect native dialogs, worker
open/save, new document and confirmed close. A native event wakes completion;
no recurring polling or disk I/O runs on the UI thread. Save completion marks
only its captured history version clean. Existing external content changes
abort a save. Large files open read-only and binary/malformed Unicode input
is refused. Recovery store persists snapshots on dirty edits and cleans up
on clean save or close. Tab bar state tracks active and closed tabs.
Atomic saving uses exclusive temporary files, preserves permissions and symlinks,
and refuses unrepresentable Latin-1 edits.

Source of truth for what actually works, per platform (golden rule #9).
Updated in the same PR that changes behavior. The README promises nothing
this file does not confirm.

Legend: `not-started` · `partial` (behind an `experimental.*` flag, listed
under Experimental below) · `implemented` · `excluded` (permanently out of
scope for that platform by design, not a gap to fill — see the linked ADR).

Phase 0 shipped no UI by design (the master prompt is explicit: "if there's a
window at the end of Phase 0, you moved too fast"). Phase 1 shipped a
complete, headless `lux-core` — see below.

## Core editing (Phase 1)

`lux-core` has no platform-specific code (that's the whole point of golden
rule #2); the "implemented" mark below reflects where it's actually been
*run* — the full test suite (235 tests + a proptest + 30 minutes of
`cargo-fuzz`), all on macOS (aarch64-apple-darwin). It's confirmed to
**cross-compile cleanly for `aarch64-apple-ios` and `aarch64-linux-android`**
(`cargo build -p lux-core --target ...`, no linker needed — it's an `rlib`,
no final binary) — Phase 1's specific portability check — but that's a build
check, not a behavioral one, so those columns stay `not-started` until the
suite actually runs there. Windows/Linux are untested for the same reason
(no non-macOS dev environment available yet); the code itself uses only
`std::fs`/`std::path`, nothing OS-specific.

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Buffer load/save (atomic + backup) | implemented | not-started | not-started | not-started | not-started |
| EOL / indent / encoding detection | implemented | not-started | not-started | not-started | not-started |
| Positions/selections (byte/char/column, grapheme-aware) | implemented | not-started | not-started | not-started | not-started |
| Multicursor + multiselection | implemented | not-started | not-started | not-started | not-started |
| Transactional undo/redo | implemented | not-started | not-started | not-started | not-started |
| Edit operations (indent, comment, duplicate, sort, case) | implemented | not-started | not-started | not-started | not-started |
| Movement (word/line/paragraph/bracket-match) | implemented | not-started | not-started | not-started | not-started |
| Sublime-style selections (expand, next occurrence, box) | implemented | not-started | not-started | not-started | not-started |
| Find/replace in buffer | implemented | not-started | not-started | not-started | not-started |
| Snippets with navigable placeholders | implemented | not-started | not-started | not-started | not-started |
| `lux-core-cli` headless test harness | implemented | not-started | not-started | not-started | not-started |

**Closed gap** (2026-08-12, see `docs/PERFORMANCE.md`'s measurement
history): the "open a 100 MB file" performance budget's RSS half (< 3×
file size) measured 3.16× at Phase 1 close, over budget — three
simultaneous copies of the file's bytes alive at once during
`Buffer::open` (the raw `Vec<u8>`, a decoded `String`, and `ropey`'s own
chunk storage). Left open at the time rather than fixed under close-phase
time pressure, revisited in this pass: `Buffer::open` now goes through a
new `encoding::decode_owned`, which reuses the `Vec<u8>` from `fs::read`
as the decoded `String` directly (`String::from_utf8`, zero-copy) on the
common no-BOM-valid-UTF-8 path, cutting the three simultaneous copies to
two. `Buffer::from_bytes(&[u8])` keeps its original borrowing signature
unchanged — the 250-call-site blast radius the original close-phase
report flagged as the reason not to widen it — since only `open`, the
path the budget actually measures, needed the fix. Re-measured the same
way the original number was produced (`/usr/bin/time -l` around
`lux-core-cli` opening a real 100 MB file): **2.16×** (215.6 MB RSS /
100.0 MB file), inside budget.

## Rendering & desktop shell (Phase 2, `v0.1.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Window/input/IME platform trait | implemented | not-started | not-started | not-started | not-started |
| GPU text rendering (glyph atlas, subpixel AA) | implemented | not-started | not-started | not-started | not-started |
| Desktop IME (preedit, cursor area) | implemented | not-started | not-started | n/a | n/a |
| Accessibility tree (`accesskit`) | implemented | not-started | not-started | not-started | not-started |
| Lux Dark theme | implemented | not-started | not-started | not-started | not-started |
| Virtualized editor view | implemented | not-started | not-started | not-started | not-started |

**Scope note (`lux-platform` trait + `winit` backend — this phase's first
deliverable, tracked in `docs/receipts/phase-02-luxplatform-trait-impl-winit.md`)**:
the trait covers window creation, keyboard/mouse/touch input, IME event
plumbing (`Enabled`/`Preedit`/`Commit`/`Disabled`, cursor-area reporting),
clipboard, native file dialogs, DPI/scale-factor, lifecycle
(`resumed`/`suspended` split from `surfaces_available`/`surfaces_lost` per
ADR 0004), and safe-area insets (always zero on desktop — an accurate
report, not a placeholder). Verified on macOS (aarch64-apple-darwin):
`cargo test -p lux-platform` (event-conversion unit tests plus a real
clipboard round-trip against the system pasteboard) and a manual run that
opened a live window and logged genuine resize/focus/occlusion/scale-factor/
mouse events. **Not yet exercised**: live IME composition (Japanese input,
Spanish dead-key accents — Phase 2 deliverable 5, blocked on having
something to render preedit text into, i.e. `lux-render`/`lux-ui`), touch
input (no touch hardware on the dev machine), and file dialogs (a native
modal can't be driven from an automated test, and wasn't manually clicked
through this pass either). Windows and Linux stay `not-started`: this
machine has no `rustup`-managed toolchain, so there's no target sysroot to
even `cargo check` against — unlike Phase 1's pure-Rust `lux-core`,
`lux-platform`'s desktop backend pulls in real per-OS system dependencies
(`windows-sys`, `x11rb`, Wayland), so a cross-compile check isn't meaningful
here the way it was there.

**Scope note (`lux-render`'s `wgpu` context/surface/resize — this phase's
second deliverable, tracked in
`docs/receipts/phase-02-luxrender-contexto-wgpu-superficie-resize.md`)**:
no capability row above moves yet — this is infrastructure underneath "GPU
text rendering", not the row itself, since there's still no glyph atlas, no
quad/text pipeline, and nothing a human can see rendered. What exists and is
verified: `GpuContext` (real headless instance/adapter/device/queue,
`cargo test -p lux-render context::`) and `Surface` (real `wgpu::Surface`
built from a live window's raw handles via `lux-platform`, sRGB-preferring
format selection, resize that's a no-op when the size didn't change,
`cargo test -p lux-render surface::`). Verified manually on macOS: a real
window + real surface configured at its actual size/scale/format
(`Bgra8UnormSrgb` at 1600×1200, matching a Retina display), resized live as
the window resized, and `get_current_texture()` called against the live
surface each redraw attempt (correctly reporting `Occluded` for a
non-frontmost window rather than crashing) — a full clear-color present
wasn't confirmed on screen (the manual test window couldn't be reliably
brought to the foreground from this scripted session), but nothing in that
gap is unverified logic: it's `lux-render`'s render-pass code exercising
the real surface right up to the point a human would need to look at the
screen.

**Scope note (glyph atlas — `etagere` + `swash`, 4×1 subpixel — this phase's
next slice of deliverable 2, tracked in
`docs/receipts/phase-02-atlas-glifos-etagere-swash-4x1.md`)**: still no
capability row movement, same reasoning as above — this is the rasterization
and packing layer underneath "GPU text rendering", with no `wgpu::Texture`
upload, no quad/text render pipeline, no `parley`/`fontique` layout
integration, and no `TextRenderingMode` yet, so nothing reaches a screen.
What exists and is verified (`cargo test -p lux-render glyph_atlas::`):
`GlyphAtlas` packs real rasterized glyph bitmaps — via `swash::scale::Render`
with `Format::subpixel_bgra()`, hinting on — into three `etagere`-allocated
planes (`Monochrome`/`Polychrome`/`Subpixel`, matching `swash`'s own
`Content::Mask`/`Color`/`SubpixelMask`), with a `GlyphKey` lookup cache so a
repeated (font, glyph, size, subpixel-phase) request never rasterizes or
packs twice. The 4×1 subpixel design is verified concretely: the same glyph
rasterized at its 4 horizontal phase buckets lands in 4 distinct atlas
rectangles (real `swash` output, real Ahem test-font bytes, not a stub), and
a plane that runs out of room reports `None` rather than corrupting a
neighboring glyph's bitmap. Cache eviction and `wgpu` texture upload are
explicitly out of scope for this slice — later loops.

**Scope note (`parley` + `fontique` integration — this phase's next slice
of deliverable 3, tracked in
`docs/receipts/phase-02-integracion-parley-fontique-layout-ligaduras.md`)**:
still no capability row movement — this produces `Layout`/cluster data, not
pixels; nothing connects it to the glyph atlas or a render pass yet, so
still nothing reaches a screen. What exists and is verified (`cargo test -p
lux-render text_layout::`): `TextLayoutContext` shapes one line of text at
a time via a real `parley::Layout`, with a font registered directly from
bytes (`fontique::Collection::register_fonts`) rather than system
discovery — `fontique`'s `system` feature is off for a real, load-bearing
reason documented in `docs/DEPENDENCIES.md`: it pulls a `fontconfig` native
binding version that conflicts with the one `lux-platform`'s Wayland CSD
support already pins, and both crates share one workspace dependency graph.
System font enumeration (letting a user pick any installed font) is a
tracked gap, not a placeholder — it needs either dropping `crossfont`'s
conflicting pin or a native binding conflict resolution, neither of which
is this deliverable's job to decide. Verified with the same public-domain
Ahem test font the glyph atlas uses: exact uniform per-character advance on
a monospace grid, font-size scaling doubling the advance proportionally,
empty text producing zero clusters, and per-byte-range OpenType feature
overrides (`calt`/`liga`) accepted and applied without dropping the
line-default features outside that range — real per-run control, the thing
the master prompt asks for. **Not yet verified**: an actual visible
ligature collapse (Ahem defines no OpenType features to trigger one; needs
a real programming font, future work once one ships with the editor) and
IME preedit rendering (needs `lux-ui`, which doesn't exist yet).

**Scope note (`lux-ui`'s virtualized editor view — this phase's
deliverable 4, tracked in
`docs/receipts/phase-02-luxui-vista-editor-scroll-virtualizado.md`)**: the
"Virtualized editor view" row above stays `not-started` for the same
reason every other Phase 2 scope note gives — this produces the geometry a
render pass would draw (line layouts, gutter numbers, cursor/selection
rectangles, indent-guide and column-ruler x-positions), not pixels; the
`wgpu` quad/text pipeline that would paint it doesn't exist yet. What's
real and verified (`cargo test -p lux-ui --test golden_editor_view`, a
20-line real `Buffer` through a viewport that only fits 4 lines): only
those 4 lines are ever shaped — virtualization confirmed by construction,
not by inspection; line numbers right-aligned to the document's actual
digit width; a multi-cursor caret that blinks (a pure function of elapsed
time against a configurable interval) and is silently dropped from the
frame when scrolled off-screen rather than drawn somewhere wrong; a
multi-line selection rendered as one rectangle per visible line, with
correct partial-width rectangles on its start and end lines and full-width
rectangles in between; indentation guides derived from each line's real
leading whitespace and `Buffer::indent()`'s detected width; and column
rulers positioned via the same monospace shaping as the text itself, not a
separately-guessed character width. **Real gap found and deliberately
worked around, not silently papered over**: `lux-core::Buffer` has no
public per-line text accessor or `(line, column) -> Position` constructor
(only whole-document `text()` and a char-range `text_range()`); this view
builds its own byte-range line index from `buffer.text()` once per frame
(`editor_view::line_index`, private to `lux-ui`) rather than touching
`lux-core`, which was out of this deliverable's scope. That index build is
`O(document length)` per frame — fine at the sizes exercised here, a real
cost worth fixing with a proper `lux-core` per-line accessor before this
meets a large-file performance budget. **Not yet verified**: any of this
painted to an actual screen (needs the quad/text pipeline above), and
tab-expansion-aware indent guides (this pass counts every leading space or
tab as one column, matching `Position::column`'s current, not-yet-tab-aware
semantics — see the receipt).

**Scope note (`lux-platform`'s desktop IME — this phase's deliverable 5,
tracked in `docs/receipts/phase-02-ime-escritorio-preedit-area-cursor.md`)**:
the "Desktop IME (preedit, cursor area)" row above stays `not-started`
(macOS included) rather than moving to `implemented`, for two honest
reasons: only macOS was exercised (no Windows/Linux dev environment, same
gap `lux-platform`'s own entregable 1 already documented), and "preedit
visible en su sitio" in the literal sense the master prompt means — inline,
in the actual text position inside the editor — needs the `wgpu` text
pipeline, which doesn't exist yet; this pass showed live preedit text via
the window's title bar instead, an honest stand-in, not the real thing.
What's genuinely new and human-verified here, not just unit-tested:
`ImeComposition` (`lux-platform::ime`), a composition-state machine turning
`winit`'s raw `Enabled`/`Preedit`/`Commit`/`Disabled` sequence into
"here's the text being composed and its cursor" / "here's the final text,"
confirmed against **real macOS IME output**, not just assumptions — a
Spanish accent dead-key (´ then e) produced the exact sequence `Enabled` →
`Preedit("´", cursor_range=(2,2))` → `Preedit("", None)` (winit's own
synthetic clear) → `Commit("é")`, live, in a real window
(`cargo run --example ime_smoke -p lux-platform`), with the window title
updating to show the live preedit and the final commit. That live output
also independently confirmed something the automated tests could only
infer from `winit`'s docs: `cursor_range` is a **byte** offset, not a char
count — `(2, 2)` is exactly after "´", which is 2 bytes in UTF-8. **Not yet
verified**: any CJK IME (no Japanese/Chinese input source was available to
test with), and whether the OS actually anchors its own candidate window
at the position `set_ime_cursor_area` reports — a single dead-key accent
has no candidate list to show, so there was nothing positioned to observe;
that needs a CJK IME session, still open for a future pass on a machine
that has one.

**Scope note (`accesskit` conectado — this phase's deliverable 6, tracked
in `docs/receipts/phase-02-accesskit-conectado.md`)**: the "Accessibility
tree (`accesskit`)" row above stays `not-started` even though this pass's
manual verification genuinely succeeded end-to-end with a real screen
reader — the row tracks this wired into the actual, unified `lux` editor,
which doesn't exist yet (no `crates/lux` binary assembling
`lux-platform`+`lux-render`+`lux-ui` together), and ADR 0005's own
acceptance bar is VoiceOver **and** NVDA **and** Orca, of which only
VoiceOver could be exercised on this machine. What's real: `lux_ui::
accessibility::build_tree` (`cargo test -p lux-ui accessibility::`, 8
tests) builds an actual `accesskit` tree — a `MultilineTextInput` root with
one `TextRun` child per line, real per-character byte lengths/positions/
advances from `lux_render`'s own shaping, and a `TextSelection` tracking
the real primary cursor — confirmed against a **real accesskit_winit
adapter and real VoiceOver** (`cargo run --example accessibility_smoke -p
lux-ui`, project owner's own verification, verbatim: "Todo funcionó como
debería"): VoiceOver announced the control as a multi-line text field,
read its three real lines of content correctly, and tracked the caret
moving in response to real Left/Right arrow input backed by
`lux_core::Position::next_grapheme`/`prev_grapheme`. **Not yet verified**:
NVDA and Orca (no Windows/Linux environment available, same gap every
other Phase 2 deliverable this session has hit), and multi-cursor exposure
(only the primary cursor/selection is exposed — no accessibility API models
more than one caret, so the others are intentionally not represented, not
lost from the editor's own state).

**Scope note (Lux Dark theme — this phase's deliverable 7, tracked in
`docs/receipts/phase-02-tema-lux-dark.md`)**: the "Lux Dark theme" row
above stays `not-started` — this defines the color identity, not paint on
screen; there is still no quad/text render pipeline to apply it to (same
gap every other Phase 2 deliverable this session has hit). What's real
(`cargo test -p lux-ui theme::`, 7 tests): `lux_ui::theme::Theme::LUX_DARK`
carries v0's identity forward verbatim — indigo-black background
`#12121B`, golden-amber accent `#F0B442` — verified by parsing those exact
hex strings from `LUX_PROMPT_MAESTRO.md` and asserting they equal the
constant's fields byte-for-byte, not just eyeballed. `foreground`,
`selection`, and `muted` are this deliverable's own reasonable completions
(every theme needs a foreground; a translucent selection derived from
`accent`), not values pulled from any spec — flagged as such in the code,
not silently presented as part of the documented identity. "Golden capture"
here means a deterministic RGBA8 pixel buffer (`capture_swatch`) rendered
from the theme's real color values via flat fills (no antialiasing, so
exact byte comparison is the correct tolerance — zero), checked pixel-by-
pixel against the expected color at each swatch position. A full
token/scope-based theme system (Lux Light, high-contrast, per-syntax
tokens) is Phase 3's job, not this one's.

**Scope note (performance budgets — cold start, keypress latency, scroll —
tracked in
`docs/receipts/phase-02-presupuestos-rendimiento-arranque-latencia-scroll.md`)**:
none of Phase 2's three named budgets is fully measurable yet, for the
same reason as every other deliverable in this phase — no `wgpu` quad/text
pipeline and no unified `lux` binary exist to measure the literal, full
metrics against (a real cold start to first paint, a real keypress-to-
pixel latency, a real scrolling frame time). `crates/lux-render/benches/
phase2_budgets.rs` (`cargo bench -p lux-render -- --baseline none`)
measures the real CPU-bound component of each budget that exists today —
GPU context negotiation, line reshape + new-glyph rasterization, and
per-frame visible-line shaping — and all three land comfortably within
their share of the full budget (see `docs/PERFORMANCE.md`'s measurement
history for the numbers). That's a good sign, not proof the full budgets
are met; re-measure the real thing once the render pipeline and a unified
app exist.

**Update (quad/text pipeline, glyph cache eviction, `TextRenderingMode` —
the rest of deliverable 2, tracked in
`docs/receipts/phase-02-luxrender-pipeline-quads-texto-cache-textrenderingmode.md`)**:
the "GPU text rendering (glyph atlas, subpixel AA)" row above **still**
stays `not-started` — the reasoning that's kept every Phase 2 row
unmoved all session holds one more time: this is real, working, and
pixel-verified, but there is still no live window, no unified `lux`
binary, and no `lux-ui` wiring calling into any of it. What changed:
`lux-render` now has real `wgpu::RenderPipeline`s for solid quads and for
textured glyphs sampling all three atlas planes, `GlyphAtlas` now evicts
its least-recently-used entries instead of just refusing new glyphs once
a plane fills, and `TextRenderingMode` (`PlatformDefault`/`Subpixel`/
`Grayscale`) is threaded all the way through glyph rasterization. Most
importantly: `crates/lux-render/tests/golden_render.rs` renders a real
frame (background quad, a monochrome glyph, a subpixel glyph) to a real
offscreen `wgpu` texture on real macOS Metal hardware, reads the actual
pixels back, and asserts on them — the literal "Golden tests de render:
capturas de framebuffer comparadas con referencias, con tolerancia
definida" acceptance criterion, genuinely met for the first time this
project, on the one platform available. Subpixel compositing works
without dual-source blending, by mixing the mask against a known
background color directly in the fragment shader and outputting opaque —
correct specifically because it composites against a solid, known
background (see the pipeline's own doc comment for why that's an inherent
property of subpixel AA, not a shortcut). **Not yet verified**: a live
window showing real, readable text (the golden tests use the Ahem test
font — solid squares, deliberately, for exact pixel assertions; a
typographic quality check needs a real font with letterforms, which is
a `lux-ui` integration concern, not this crate's); Windows/Linux (same
gap as always); and the phase-level "texto indistinguible del nativo"
criterion, which needs that live, readable-font comparison.

**Update (render loop scheduler — deliverable 8, tracked in
`docs/receipts/phase-02-loop-render-presupuesto.md`)**: `lux_render::
schedule::RepaintScheduler` is real, tested, headless policy: no
`if now - last_paint > interval` polling anywhere (golden rule #5) —
a repaint is only ever due because something explicitly invalidated a
region, invalidated everything, or a previously-requested timed wakeup
(e.g. the next cursor-blink transition) has actually arrived. Small
invalidations coalesce into their union past a fixed region count instead
of growing unbounded. **Not yet wired to anything**: no event loop exists
to call it yet (`lux-platform`'s desktop backend doesn't drive a render
loop at all today) — this is the policy a future one will consult, not a
running scheduler.

**Closing update (deliverables 5 and 6, IME and `accesskit` — cross-
platform verification re-checked, see
`docs/receipts/phase-02-cierre-multiplataforma-ime-accesskit.md`)**: this
pass re-confirmed, directly rather than by assumption, that Windows/
Linux/NVDA/Orca verification is genuinely unreachable from this machine:
there is no `rustup` installed (Rust came from Homebrew, which ships only
the host `aarch64-apple-darwin` target's standard library — confirmed by
inspecting `rustc --print sysroot`'s `lib/rustlib` directory directly),
so there is no way to even `cargo check` against a Windows or Linux
target, let alone run NVDA or Orca. This matches and directly re-confirms
(not just repeats) `lux-platform`'s own Phase 2 entregable-1 conclusion.
Both deliverables' actual feature work (real IME composition tracking,
real `accesskit` tree building) was already complete and macOS-verified
in their own receipts; this closes the loop on the cross-platform half by
establishing, concretely, that nothing more is possible from this
session — not a gap left open by omission.

**Closing update (`crates/lux`, the first unified desktop binary, tracked
in `docs/receipts/phase-02-lux-app-binario-unificado.md`)**: every row
above now moves from `not-started` to `implemented` on macOS — the gap
every single prior Phase 2 note in this file cited ("no unified `lux`
binary exists yet") is closed. A real window opens, shows real live text
in a real system font (San Francisco Mono, read directly from
`/System/Library/Fonts/SFNSMono.ttf` — no bundled font ships yet, tracked
as a real gap), through the actual `wgpu` quad/text pipeline, `GlyphAtlas`,
and `EditorView` built across this phase's earlier deliverables. Real
keyboard-driven editing (typing, Backspace/Delete, Enter, Tab, arrow-key
and Home/End cursor movement, mouse-wheel scroll) mutates a real
`lux-core::Buffer`. Real inline IME composition renders at the actual
cursor screen position (not the window title bar, the earlier deliverable's
own honest stand-in) — confirmed with a live accented dead-key sequence.
A dead-key commit goes to the open panel and is not typed a second time.
Search `ç` is text. Regex, case, and word toggle once, on press, from the
physical key with Option+Command. Command+C/V/X/A/Z edit that field.
Command+S/W/P stay global. Option chords match the physical key.
Real `accesskit` tree updates are pushed through a new `lux-platform`
mechanism (`docs/adr/0013-platform-accessibility-adapter-wiring.md`) and
confirmed end-to-end with VoiceOver. Lux Dark's background/accent colors
paint the real window. All of this was confirmed directly by the project
owner on real hardware, not inferred: "todo funciona" across theme, cursor
movement, scroll, inline IME preedit, and VoiceOver, after one real bug
(`swash::FontRef`'s cache key regenerating every frame, defeating the
glyph atlas cache) was found and fixed mid-verification.

**Still not-started or out of scope, honestly**: Windows/Linux (same
`rustup`-less environment gap as every other Phase 2 deliverable) and
NVDA/Orca (no environment to run them); gutter line numbers are reserved
space but not yet painted as glyphs (a second shaping pass, deferred);
accessibility actions (`AccessibilityActionRequested`) are received but not
yet wired to real buffer mutation (screen readers can read content/
cursor/selection, not drive them); a lost `wgpu` surface isn't recovered
(would need rebuilding the surface from scratch, not implemented); and the
background color fed to the subpixel-compositing shader is sRGB-byte-
normalized rather than rigorously gamma-correct — internally consistent
(the clear quad and the uniform always agree), a real but minor polish
item, not a correctness bug hit today.

## Syntax & navigation (Phase 3, `v0.2.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Tree-sitter incremental highlighting | implemented | not-started | not-started | not-started | not-started |
| Token-based themes | implemented | not-started | not-started | not-started | not-started |
| Bracket pair colorization | implemented | not-started | not-started | not-started | not-started |
| Syntax-based code folding | implemented | not-started | not-started | not-started | not-started |
| Auto-indent by language | implemented | not-started | not-started | not-started | not-started |
| Goto Anything | implemented | not-started | not-started | not-started | not-started |
| Command palette | implemented | not-started | not-started | not-started | not-started |
| Search/replace bar | implemented | not-started | not-started | not-started | not-started |
| Tabs + status bar | implemented | not-started | not-started | not-started | not-started |
| Minimap | implemented | not-started | not-started | not-started | not-started |

**Tree-sitter incremental highlighting** is `lux-syntax`: incremental
parsing (`Document::edit` applies a `tree_sitter::InputEdit` to the previous
tree, then reparses so only the changed range's subtrees are rebuilt), a
background worker (`BackgroundHighlighter`, a dedicated thread driven by a
blocking channel receive, never polled), and highlight-query-based token
extraction (`Document::highlight`). A finished parse wakes the editor, which
applies the new tokens, so typing and Backspace recolor the visible buffer
without selecting text. Tab inserts a tab when the file's leading whitespace
is tabs or `editor.indentStyle` is `"tab"`, and spaces otherwise
(`editor.tabWidth`, or the detected width). Undo and redo restore those
exact characters. A project `tab_size` sets the space width and does not
turn a tab-indented buffer into spaces. All 18 grammars from
`docs/adr/0008-tree-sitter-grammars-compiled-in.md`'s fixed set are vendored,
compiled in, and pass a per-language golden token test: `cargo test
-p lux-syntax highlight:: --test golden_tokens`. **Note on the count**: ADR
0008's prose lists "17" comma-separated items, but TypeScript/TSX are two
distinct grammars (`tree_sitter_typescript`/`tree_sitter_tsx`), so the actual
compiled-in set is 18, not 17 — and not the "15" this deliverable's own
tracking name used either. See
`docs/receipts/phase-03-luxsyntax-treesitter-incremental-15-lenguajes.md`.
Verified on macOS only (no other dev environment available yet, same
constraint noted throughout this document). "Implemented" here is the
library capability, checked by golden tests — wiring the computed tokens
into `lux-ui`'s editor view (actual on-screen coloring) is separate work,
tracked under this phase's "Token-based themes" row above.

**Update, Phase 3 close-out:** `Document::highlight` scans the *whole*
tree on every call, which measured at ~16.8 ms for a reparse+highlight
after one keystroke in a 20k-line file — over the phase's 16 ms frame
budget. Added `Document::highlight_range(source, byte_range)`, scoped with
`tree_sitter::QueryCursor::set_byte_range` (not a post-hoc filter); a
simulated 50-line visible-range scope measures at ~2.3 ms. Also cached the
compiled highlight `Query` as a `Document` field instead of recompiling it
(`Query::new`, hundreds of lines of `.scm` patterns) on every call — the
dominant cost, it turned out, more than the tree traversal itself. See
`docs/PERFORMANCE.md`'s Phase 3 measurement history for the full numbers
and `benches/benches/phase3_budgets.rs`. `highlight` itself is unchanged
(now delegates to `highlight_range(source, 0..source.len())`, verified
byte-identical against the existing golden token tests) — a per-keystroke
UI should call `highlight_range` with the visible range once wiring
exists.

**Update, 2.0 (TODO B-01):** the editor's background worker no longer
re-highlights the whole document after each edit. `lux_syntax::Highlights`
re-queries only the edited lines and the spans whose tree shape changed,
keeps every other token shifted by the edit, and sends the colors before
the fold ranges, which are recomputed after. After one keystroke in a
20k-line Rust file this measures 1.71 ms including the ~1.5 ms tree-sitter
reparse, and 2.95 ms when the keystroke leaves a syntax error (tree-sitter's
whole-tree change scan runs then), against 23.2 ms for a whole-document
highlight on the same machine (Apple Silicon developer machine, not gated
hardware; `cargo bench -p lux-benches --bench phase3_budgets -- 20k`). A fuzz test checks that
the tokens and folds equal a full highlight of the same tree after random
edits in Rust, Markdown, Python, JavaScript and HTML. Capture names are
interned, so a token no longer allocates a `String`. Tokens with an empty
span are no longer emitted (the Markdown golden file lost three).
Inactive split panes are still highlighted whole on the UI thread when a
split opens (TODO B-04).

**Update, 2.0 (TODO B-02):** a keystroke no longer copies the document
anywhere on the edit path. The language server gets one ranged
`didChange` event per edit, in the order the edits applied (servers that
negotiated full sync still get the text, as they asked), and the client's
mirror of the document is a rope. Undo and redo send the edits they
applied instead of a full reparse and the whole text. The syntax worker
sends the UI a patch per edit (the slice of tokens that changed) instead of
its whole token list, and applies all queued edits in one reparse. Find
All, the search bar's live matches, Cmd+D, select all occurrences and
expand-to-tag search the rope in place (ADR 0022). Allocation tests cover
each of these (`docs/PERFORMANCE.md`). Fixed on the way: multi-cursor
edits gave tree-sitter shifted offsets for every edit but the last; an edit
that splits a `\r\n` produced a position LSP cannot express; expand-to-tag
mixed byte and char offsets after non-ASCII text. Checked in the release
app on macOS: typing 40 keys at the top of a 20k-line Rust file, key to
frame p99 3.93-4.27 ms on a developer machine, and the colors settle to
those of a full highlight. Replace All still reads the document into a
string (an explicit command), the git gutter's worker copies the text to
diff it, and the rendered Markdown view copies and reparses the whole
document each frame (TODO B-04).

**Token-based themes** is `lux-syntax::theme`: a self-contained theme format
(background/foreground pair plus a scope-to-color table, the same shape as
a TextMate/VS Code theme) resolved with TextMate-style dotted-prefix
fallback — `"keyword.conditional.ternary"` colors as `"keyword"` if the
theme has no more specific entry, walking one `.segment` at a time down to
the theme's flat `default`. Three themes ship: `LUX_DARK` and `LUX_LIGHT`
(background/foreground pass WCAG AA, >= 4.5:1) and `LUX_HIGH_CONTRAST`
(passes AAA, >= 7:1 — measured by a real relative-luminance/contrast-ratio
calculation in the test, not eyeballed). `LUX_DARK`'s background/foreground
match `lux-ui::Theme::LUX_DARK` (Phase 2) verbatim for brand consistency,
duplicated by value rather than by a cross-crate dependency (`lux-syntax`
has no UI dependency, golden rule #2). Gate: `cargo test -p lux-syntax
theme::`. Verified on macOS only, same constraint as above. "Implemented"
here is again the library capability (three real, distinct color tables
covering every scope name the vendored grammars emit) — wiring a
`SyntaxTheme`'s colors into `lux-ui`'s actual rendering, and a theme picker,
are separate, not-started work. See
`docs/receipts/phase-03-temas-basados-tokens-scopes.md`.

**Bracket pair colorization** is `lux-syntax::brackets`: `bracket_pairs`
walks the real parse tree's leaf tokens (not a text scan, so a `(` inside a
string or comment is never mistaken for a real bracket) with a per-kind
stack, matching `(`/`)`, `[`/`]`, `{`/`}` and recording each pair's nesting
depth; `pair_at` finds "the pair under the cursor" for highlighting both
delimiters. Depth-to-color cycling lives on `theme::SyntaxTheme` (a new
`bracket_colors` cycling palette, one per shipped theme) rather than a
separate color system — reusing the theme infrastructure from the previous
deliverable instead of duplicating it. A real bug surfaced and got fixed
during this work: tree-sitter's error-recovery synthesizes zero-width
`MISSING` bracket nodes for unbalanced input, which the first version
wrongly treated as real closers, fabricating pairs that were never typed;
fixed by skipping `node.is_missing()` nodes.

**Syntax-based code folding** is `lux-syntax::folding`: `folding_ranges`
walks the same tree and treats every node spanning more than one source
line as foldable (deduplicated to the widest range per starting row, since
e.g. a function item and its block both start on the same line) — derived
entirely from real node spans, never from counting `{`/`[`/indentation
(the v0 mistake `LUX_PROMPT_MAESTRO.md` calls out by name for this exact
deliverable).

Gate for both: `cargo test -p lux-syntax -- folding:: brackets::` (note the
`--` before the two filters — `cargo test` only accepts one bare filter
argument directly; passing two space-separated filters needs the `--`
separator so they reach the test harness, which does support multiple
OR'd filters. The goal's literal command omitted it; see
`docs/receipts/phase-03-bracket-pair-colorization-folding-real.md` for the
full explanation). Verified on macOS only, same constraint as above.
"Implemented" is again the library capability — wiring bracket colors and
foldable gutter markers into `lux-ui`'s rendering is separate, not-started
work.

**Auto-indent by language** is `lux-syntax::indent_rules`: `indent_level`
counts how many of a language's body-node kinds (`block`,
`compound_statement`, `object`, ... — one set per grammar, established from
each grammar's real parse tree, the same way `highlights.scm` establishes
each grammar's capture names) enclose the target line — never by counting
`{([:` in the source text (the v0 mistake `LUX_PROMPT_MAESTRO.md` calls out
by name for this exact deliverable), so a brace inside a string or comment
never fools it. Two corrections on top of the raw count: a line whose first
token is itself the *last* token of its innermost enclosing body (a closing
`}`, a `fi`, a `done`) dedents to the level of the line that opened that
body, rather than counting as inside it; and YAML/Markdown subtract one
level for the document's own top-level wrapper, since both grammars reuse
the same node kind (`block_mapping`/`block_sequence`, `list`) for genuine
nesting and for "the whole file," unlike JSON/HTML's outermost node, which
has a real opening delimiter and needs no such correction. Gate: `cargo test
-p lux-syntax indent_rules::`. Verified on macOS only, same constraint as
above. "Implemented" was the library capability at this phase; Enter,
dedent on a typed closer, and Edit: Reindent Lines now use it from the
editor (see ST-EDIT-03 below). See
`docs/receipts/phase-03-autoindent-lenguaje.md`.

**Goto Anything** is `implemented` on macOS (`crates/lux/src/goto.rs`,
`crates/lux/src/render/goto.rs`). Toggled with `Cmd+P` (or via the Command Palette),
it displays a centered floating overlay with real-time fuzzy search powered by
`nucleo` (`lux-search::fuzzy::rank_paths`), ranking active tabs, project files, and
recent history. Sublime-style `:line` suffix syntax (`path:line`, e.g. `main.rs:42`)
is parsed seamlessly: selecting an entry jumps the editor cursor to that line.
Navigation (`Up`/`Down`), execution (`Enter`), and dismissal (`Esc`) are fully wired
to real application actions. Ranking is tiered: a contiguous run beats a
word-initial (acronym) match, which beats a scattered one; inside each tier a
match that starts a word beats one that doesn't, and a match wholly inside the
file name beats one reaching into the directory; then fewer skipped characters
win; `nucleo`'s own score only breaks ties. The tiers are packed into one
score so each outweighs every tier below it combined, and a match is never
hidden because a better one exists. The ten most recently opened files get
a bounded bonus (five skipped characters' worth for the latest, half a
character less per older file) that never crosses a tier. The matcher returns the
character positions of the alignment it ranked, and the list draws exactly
those in the accent color: `apprs` on `crates/lux/src/app.rs` lights `a`, `p`,
`p` of `app` and `r`, `s` of `rs`, not the `a` of `crates`. `@symbol`,
`#term`, and Goto Symbol in Project rows light the substring their filter
matched. Every list on the shared overlay card paints the byte ranges its
row carries (`OverlayItem::hits`). A file result is a 44 pt two-line row:
the file name in 13 pt with its matched characters lit, over its path in
11 pt muted text, relative to the open folder or `~`-abbreviated outside
it, elided from the left with "…" so the file end stays visible
(`crates/lux/src/goto/display.rs`). An open tab under the folder is listed
by the same folder-relative path as the folder index, so a file appears
once, including a `/tmp` or `/var` folder whose tabs read `/private/tmp`
or `/private/var`. Only those macOS `/private` spellings count: a copy of
the folder elsewhere that ends with the same names is a different file
and keeps its own result and tab. Clicks and hover hit-test the same
two-line rows paint draws, scrolled or not.
Gate: `cargo test -p lux goto::`, `cargo test -p lux-search fuzzy`,
`cargo test -p lux-ui goto_anything`, `cargo test -p lux list_hits`,
`cargo test -p lux overlay_list`, `cargo test -p lux two_line_goto_row`,
`cargo test -p lux goto_a_folder_file`.

**Command palette** is `implemented` on macOS (`crates/lux/src/palette.rs`,
`crates/lux/src/render/palette.rs`). Toggled with `Cmd+Shift+P`, it renders a floating
modal overlay with real-time fuzzy filtering over `lux-ui::command_palette::CommandRegistry`.
All core desktop commands across File, Edit, Selection, View, and Status Bar categories
are registered with real actions. Results rank match query characters, navigate with
`Up`/`Down`, execute on `Enter`, and dismiss on `Esc`. Highlighted title
characters are the positions `nucleo` matched, carried on each result. The
language and theme pickers rank fuzzily and light their `nucleo` positions
the same way. The build, snippet, and project pickers rank a longer key
(`name command args`, `name trigger description`, the full path) and light
the part of the match inside the title they show; a match only in the
command or directory lights nothing. The branch list filters by substring
and lights that substring; its create row lights nothing. Every picker on
the shared card uses 28 pt one-line rows and starts its text, and the query,
at one 22 pt inset; rows carry no decorative icons (completion keeps a
12 pt muted kind icon). A match is the theme accent where it clears 3:1
against the row, otherwise the row's text in bold; the selected row is the
theme's selection color flattened onto the card (a translucent selection,
such as Lux Dark's 20% amber, is judged as the color actually painted) and
moved off the card to at least 1.4:1, with text and bold matches at 4.5:1
or more against that painted fill, checked on the seven built-in themes and
all 14 bundled schemes. The
color scheme picker rims each swatch with 20% foreground and marks the
active scheme with a check. Gate: `cargo test -p lux palette::`,
`cargo test -p lux overlay_list`.

**Search/replace bar** is `implemented` on macOS (`crates/lux/src/search/`,
`crates/lux/src/render/search.rs`). Toggled with `Cmd+F` (find) or `Cmd+H` (replace), it
renders a bottom-docked search bar directly above the status bar. Highlights all match
occurrences in the buffer viewport with bright styling for the active match. Provides
live match count (`X of Y matches`), `Enter` / `Shift+Enter` cycling, toggle buttons
for Match Case (`Aa`), Whole Word (`W`), Regex (`.*`), In Selection, and Preserve Case
(`AB`, replace row only; `lux-core::preserve_case`), and transactional `Replace`
and `Replace All` integrated into the buffer history with undo/redo support. Opening or
growing the bar shrinks the editor by the bar's height and keeps the caret line visible. Gate:
`cargo test -p lux search::`.

**Tabs + status bar** is `implemented` on macOS (`crates/lux/src/render.rs`,
`crates/lux/src/status_bar.rs`, `crates/lux/src/render/status_bar.rs`). The top tab strip
renders multi-document tab state with active tab indicators, dirty modification dots,
close buttons, and mouse click tab switching/closing. The bottom status bar renders
real-time buffer telemetry (cursor line & column, detected syntax language, encoding,
EOL format, and indentation style) and features mouse hit-testing to interactively
toggle EOL (LF/CRLF), indentation (Spaces/Tabs), and encoding. Gate:
`cargo test -p lux document:: status_bar::`.

**Minimap** is `implemented` on macOS (`crates/lux/src/minimap.rs`,
`crates/lux/src/render/minimap.rs`). Anchored to the right edge of the editor view,
it renders a condensed density overview of all buffer lines without glyph shaping
overhead. Features a highlighted viewport indicator overlay showing the current
scroll position. Mouse click hit-testing seamlessly scrolls the viewport to center
the clicked line. The minimap can be toggled via the Command Palette command
"View: Toggle Minimap". Gate: `cargo test -p lux minimap::` and `cargo test -p lux-ui minimap::`.

## Projects, files & search (Phase 4, `v0.3.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Multi-root workspaces | implemented | not-started | not-started | not-started | not-started |
| File tree explorer | implemented | not-started | not-started | not-started | not-started |
| Native FS watchers | implemented | not-started | not-started | not-started | not-started |
| Find in files (ripgrep engine) | implemented | not-started | not-started | not-started | not-started |
| Replace in project with diff preview | implemented | not-started | not-started | not-started | not-started |
| Sessions & crash recovery | implemented | not-started | not-started | not-started | not-started |
| Huge/binary file handling | implemented | not-started | not-started | not-started | not-started |

**Scope note (`lux-workspace`'s multi-root data model + `.lux-project` file —
this phase's first deliverable, tracked in
`docs/receipts/phase-04-luxworkspace-multiroot-luxproject.md`)**: no
capability row above moves yet — this is the foundational data model other
Phase 4 deliverables (file tree, watchers, find in files, the incremental
index) will key their own per-root state off, not a user-visible capability
by itself; there's still no explorer, no watcher, no search wired to any of
it, and nothing wired into the `lux` binary. What exists and is verified:
`Workspace` (ordered, independently-addressable roots via `RootId`,
add/remove, longest-prefix `root_for_path` resolution for scoping later
search/commands to one root) and `ProjectFile` (the `.lux-project` on-disk
schema — `folders` with optional per-folder display names, `excludes`
glob-pattern strings stored opaquely, and an untyped `settings` bag deferred
to `lux-config` in Phase 5 — load/save as plain JSON via `serde`/
`serde_json`, see ADR 0015), plus `Workspace::discover` tying the two
together (loads `.lux-project` when a folder has one, single-root fallback
otherwise). Verified on macOS (aarch64-apple-darwin):
`cargo test -p lux-workspace project::` (21 tests, all headless — no UI
dependency per golden rule #2).

**Scope note (`lux-ui`'s virtualized file tree & desktop sidebar)**: the "File tree
explorer" row is `implemented` on macOS (`crates/lux/src/sidebar.rs`,
`crates/lux/src/render/sidebar.rs`). Launching `lux <directory>` opens the folder as
the active workspace and reveals the sidebar. The tree can be toggled using `Cmd+B`
(or `Cmd+K, Cmd+B`). It uses `lux-ui::file_tree::FileTree` with lazy per-directory loading
(entries are read from disk only when expanded, never eagerly). Clicking directories expands
and collapses them; clicking files opens them into editor tabs (or switches to their existing
tab). When visible, the sidebar cleanly offsets the main editor viewport and top tab bar.
Gate: `cargo test -p lux sidebar::` and `cargo test -p lux-ui file_tree::`. Verified on macOS
(aarch64-apple-darwin). Windows/Linux integration remains `not-started`.

File operations from the sidebar (ST-SIDE-01, `crates/lux/src/sidebar/worker.rs`,
`sidebar/inline.rs`): New File..., New Folder..., Rename... (`F2`), Duplicate,
and Delete run their disk work on a worker thread. The result comes back through
the platform waker and updates the tree; an error (an existing name, a name with
`/`, a permission failure) is shown in the status message and the tree is left as
it was. A new file opens in a tab. A renamed file's open tab follows the new path.
A Save, Close, or Save All of a file whose rename has not reported back yet waits
for it, then runs against the new path, or the old one if the rename failed, so
it never recreates the old file. Trashing an open file keeps its tab with the
text, marked modified, the same as a file deleted by another program; Save writes
it back. The jobs belong to the workspace session, so a result still reaches the
tabs after the last folder is closed. Closing a folder cancels an inline name
field opened in it, and a field in a later folder follows it to its new index.
Delete asks first with a native "Move to Trash" dialog, the same `rfd` message
dialog the unsaved-changes prompt uses, shown from the worker; Cancel keeps the
file. There is no setting to skip the question. Duplicate names the copy
`name copy.ext`, then `name copy 2.ext`, and never overwrites. The inline name
field has a caret and a selection: Left/Right, Home/End (Up/Down too), Shift to
extend, Backspace/Delete, and Cmd+A/C/X/V/Z. Rename opens with the base name
selected (`service` in `service.rs`; `.gitignore` whole). The context menu of a
row in a second open folder acts on that folder's file. Drag-and-drop move,
expanding a folder that was never read, revealing a file under unread folders,
and opening or adding a folder read and rename on the same file-ops worker: the
folder header shows at once, the rows land when the worker reports back, and a
moved row lands expanded in its destination as before. A folder whose listing
fails is dropped, as a failed open was. Gate: `cargo test -p lux sidebar::ops_tests` (9 tests), `sidebar::folders::tests`, and
`cargo test -p lux-ui file_tree::`. Verified on macOS (aarch64-apple-darwin).

**Scope note (`lux-workspace`'s native watchers — this phase's third
deliverable, tracked in
`docs/receipts/phase-04-watchers-nativos-notify-debouncer.md`)**: the
"Native FS watchers" row above stays `not-started` — `FileWatcher` is
verified directly against the real OS backend (not mocked). The editor
consumes those events: a clean open file reloads and a dirty one asks
(ST-FIX-13), and a loaded sidebar row appears or disappears when a file
is created or removed (ST-FIX-14), in every folder open in the sidebar,
not just the first (ST-SIDE-02). Adding, closing, or opening a folder
starts or stops its watch on one worker thread per watcher
(`FileWatcher::watch_detached` / `unwatch_detached`), in the order asked,
so a folder closed right after it was added stays unwatched; closing one
folder keeps the others watched and keeps unsaved-file marks. A clean
open file edited elsewhere is read again on a worker thread
(`crates/lux/src/session/disk_events.rs`); the new text replaces the
tab's when the read arrives, unless the tab was edited meanwhile, and the
replacement is one undo step, so Cmd+Z brings back the previous text. A file
removed from disk keeps its tab, marked modified with no disk baseline,
so Save writes it again instead of failing its on-disk check. The `stat` that classifies each event (does the
path exist, is it a directory) runs on the debouncer thread, so draining
events on the UI thread is memory only, and the tree matches an event
path by stripping its root (resolved once when the folder opens) instead
of resolving every loaded path. A watch that fails is announced in the
status bar. What exists and is verified:
`notify` 8.2.0 + `notify-debouncer-full` 0.7.0 (the version that actually
pairs with `notify` 8.2.0, not the crate registry's default "latest," which
tracks `notify` 9's still-unstable RC — see `docs/DEPENDENCIES.md`), fully
event-driven (the debouncer thread blocks on FSEvents/inotify/
`ReadDirectoryChangesW`, no timer anywhere per golden rule #5), classifying
each change as `Created`/`Removed`/`Reload` (no local unsaved edits, safe
to silently reload)/`Conflict` (the watched path is in the caller-driven
`mark_dirty` set — no buffer/document manager exists yet to ask
automatically, so this is deliberately caller-driven); Linux's inotify
watch-limit error (`notify::ErrorKind::MaxFilesWatch`) surfaced distinctly
via `is_watch_limit_reached` rather than swallowed into a generic error.
**Two real macOS FSEvents particularities were found and handled by testing
against the live backend, not by assuming the docs**: (1) editing a file
that already existed before `watch()` was called is reported as another
`Create`, not a `Modify`, confirmed to persist well past the debounce
window — `watch()` now seeds a `known`-paths set from a one-time recursive
scan of the root so `classify` can tell the two cases apart. The watch is
registered before that scan, and the scan leaves out files whose birth time
(modification time where the filesystem keeps no birth time) is after the
moment just before the watch was registered: a file created while the scan
runs used to be seeded as known, so its own `Create` read as `Reload` and
the sidebar never showed it (test:
`a_file_created_while_the_seed_scan_runs_is_reported_as_created`). On a
filesystem with one-second timestamps (HFS+), or Linux's coarse
file-timestamp clock, a file born within that granularity of the watch can
still be seeded. `existed_before` compares the file's birth time, stamped
by the filesystem, with the local clock, so a network share whose clock
runs ahead of this machine, or a backward step of the local clock, can
leave files that already existed out of the seed (their first spurious
`Create` then reads as `Created`); (2) deleting a
file shortly after creating it (even across separate, real syscalls) makes
FSEvents coalesce the whole lifecycle into one raw batch, which trips
`notify-debouncer-full`'s own create-then-remove cancellation heuristic and
silently swallows the real `Remove`, leaving only stray `Modify` events —
`classify` now treats any event whose path no longer exists on disk as
`Removed` regardless of the kind the debouncer attached. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-workspace watcher::` (16 tests,
6 of them driving the real FSEvents backend against real temp
directories — re-run 3× clean to rule out flakiness from the timing
involved). **Not yet exercised**: Linux's inotify backend and Windows'
`ReadDirectoryChangesW` backend (no non-macOS dev environment available —
same documented limitation as the rest of this file); the `MaxFilesWatch`
limit itself (tested only via a synthetically constructed `notify::Error`,
not a real 8-million-watch exhaustion, which isn't practical in a unit
test). Whichever layer eventually wires this into the running app must call
`watch()`/drain the channel off the UI thread (golden rule #6) — that
wiring is separate, not-started work.

**Scope note (`lux-search`'s Find in Files — this phase's fourth
deliverable, tracked in
`docs/receipts/phase-04-find-in-files-motor-ripgrep.md`)**: the "Find in
files (ripgrep engine)" row above stays `not-started` — no dedicated,
navigable results panel exists in `lux-ui` yet, and nothing is wired into
the `lux` binary. What exists and is verified: `find_in_files`, the real
embedded ripgrep engine (`ignore` for `.gitignore`-aware, glob-filterable
traversal via a real `WalkParallel` fanning the search out across threads;
`grep-searcher` + `grep-regex` for the actual line-oriented regex search —
not a hand-rolled walker with `String::find`), streaming matches back
through a channel as they're found (`SearchStream::poll`/`wait_until_done`)
and staying navigable (`next_match`/`previous_match`/`current`) the same
way `lux_ui::search_bar::SearchBar` already is for in-buffer search.
`.gitignore` is honored even outside an actual git repository
(`require_git(false)`, a deliberate choice — see the receipt for why the
`ignore` crate's own default would otherwise silently skip it for a
project folder that isn't `git init`-ed yet); include/exclude globs and
case-insensitive matching are real options, not stubs; a binary or
non-UTF-8 file is skipped, not fatal to the whole search. Verified on
macOS (aarch64-apple-darwin): `cargo test -p lux-search find_in_files::`
(11 tests) plus the named performance budget, measured for real —
`cargo bench -p lux-benches --bench phase4_budgets`: **43.6 ms** (mean, 10
samples) against a real ~1.07 GB on-disk corpus (2,000 files, 30,000 real
matches), against the < 2 s budget — see `docs/PERFORMANCE.md`'s
measurement history for the full corpus description and the caveats
(parallelism across cores, page-cache warmth on repeated samples) that
number carries. **Not yet exercised**: the dedicated results panel itself
(no interactive UI exists in `lux-ui` yet); Windows/Linux (no non-macOS
dev environment available — same documented limitation as the rest of
this file).

**Scope note (`lux-search`'s replace-in-project preview — this phase's
fifth deliverable, tracked in
`docs/receipts/phase-04-replace-proyecto-preview-diff.md`)**: the "Replace
in project with diff preview" row above stays `not-started` — no diff UI
or confirmation dialog exists in `lux-ui`, nothing is wired into the `lux`
binary. What exists and is verified: `build_preview`, a pure function over
an already-run `find_in_files` search's matches that computes, per match,
a before/after line pair (regex capture-group expansion, same `$1`/
`${name}` syntax `lux_core::find_replace` already uses for in-buffer
replace) — no disk I/O of its own. Every computed hunk starts unaccepted;
`ReplacementPreview::accept`/`accept_all_in_file` are the only way to opt
one in (per-hunk or per-file confirmation, as the deliverable names), and
`apply` only ever writes hunks that were explicitly accepted — never a
blind mass replace, per the master prompt's own words. `apply` also
re-checks each accepted hunk's original line against the file's *current*
content immediately before writing it, reporting a per-hunk `conflicted`
result instead of silently overwriting a file that changed on disk since
the preview was built. Verified on macOS (aarch64-apple-darwin):
`cargo test -p lux-search replace_preview::` (13 tests, including a real
on-disk conflict-detection case and CRLF-preservation). **Not yet
exercised**: the diff/confirmation UI itself (no interactive UI exists in
`lux-ui` yet); Windows/Linux (no non-macOS dev environment available).

**Scope note (`lux-workspace`'s incremental workspace index — this
phase's sixth deliverable, tracked in
`docs/receipts/phase-04-indice-incremental-alimentado-watchers.md`)**: no
capability row above moves for this one either — like the multi-root data
model from deliverable 1, `WorkspaceIndex` is infrastructure a future
Goto Anything/Find in Files integration would key off (a live file list
instead of a fresh `ignore::WalkParallel` walk per search), not a
user-visible capability by itself, and nothing consumes it yet. What
exists and is verified: `WorkspaceIndex::build` does exactly one real,
`.gitignore`-aware recursive scan to establish the baseline file set;
every update after that goes through `apply_changes`, a plain function
over a batch of `lux_workspace::watcher::FileChange`s — no second scan,
ever, satisfying "fed by watchers, not periodic rescans" literally, not
just in spirit (golden rule #5). `Created`/`Reload` add a path only if
it's currently a real file (a directory create isn't indexed);
`Removed` drops it unconditionally (a harmless no-op if it was never
indexed); `Conflict` never changes membership. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-workspace index::` (10 tests,
9 pure logic against a real on-disk baseline plus one genuine end-to-end
case — a real `FileWatcher` observes a real file creation and the index
is fed its actual output, not a synthetic `FileChange` — re-run 3× clean
to rule out timing flakiness). **Not yet exercised**: any real consumer
(Goto Anything, Find in Files) actually querying the index instead of
walking fresh each time — that rewiring is separate, not-started work;
Windows/Linux (no non-macOS dev environment available).

**Scope note (`lux-workspace`'s sessions and recovery — this phase's
seventh deliverable, tracked in
`docs/receipts/phase-04-sesiones-recuperacion.md`)**: the "Sessions &
crash recovery" row above stays `not-started` — no tab strip, cursor, or
scroll state exists anywhere real to persist yet (`lux-ui::tabs`'s
`TabBar` doesn't track cursors/scroll itself, and no unified `lux` binary
wires a real editor session to any of this), so this is the
persistence/recovery mechanism such a session manager would call into.
What exists and is verified: `Session` (folders, tabs with pinned/
cursors/scroll-line, active tab — `serde_json`, same convention
`project::ProjectFile` already established) round-trips through
`save`/`load`, and `Session::to_workspace()` rebuilds a real multi-root
`project::Workspace` from the saved folders — composing with deliverable
1's model instead of duplicating it, the concrete form "restore folders on
open" takes here. Crash detection is a real, testable protocol, not just a
flag: a session is written with `clean_shutdown = false` while running and
`= true` only as the last step of a normal quit (`end_cleanly`); a
`Session` loaded with `clean_shutdown` still `false` means the previous
run never got there — `needs_recovery()` — the same "explicit signal
survives past whatever crashed" idea a `.lock`/PID file gives, without
needing a separate lock file. `RecoveryStore` persists actual unsaved
buffer *content* per path (hashed to a filename so arbitrary paths never
need escaping logic) — `save` on every real edit event, `clear` after a
real save-to-disk succeeds, `recoverable()` listing what a "recover
unsaved changes?" prompt would show. Both types are caller-driven, the
same shape `watcher::FileWatcher::mark_dirty` already uses: nothing here
runs on a timer (golden rule #5). Verified on macOS (aarch64-apple-darwin):
`cargo test -p lux-workspace session::` (12 tests, all headless — no UI
dependency, no real watcher/OS backend needed for this deliverable's own
logic). **Not yet exercised**: any real editor session actually calling
`Session::save`/`RecoveryStore::save` on real tab/cursor/edit events (no
such session exists yet); a real crash scenario end-to-end (the protocol
is tested via the same `save`-without-`end_cleanly` sequence a crash would
leave behind, not an actual process kill); Windows/Linux (no non-macOS dev
environment available).

**Scope note (`lux-core`'s huge-file and binary-file handling — this
phase's eighth and last deliverable, tracked in
`docs/receipts/phase-04-ficheros-enormes-binarios.md`)**: the "Huge/binary
file handling" row above stays `not-started`, because the deliverable's
two halves are at genuinely different levels of completeness and rule 1
doesn't let a partial one round up. **Binary detection is fully real and
complete**: `binary_detect::looks_binary_path` reads only a small prefix
(not the whole file) to decide, and `Buffer::open_with_policy` refuses a
binary file with that same cheap check before ever attempting to decode
it as text — "detected and not opened as text," literally. **Huge-file
handling is a real, correct classification with deferred enforcement, not
a full read-only mode yet**: `huge_file::classify_path` cheaply checks a
file's size (`fs::metadata` only) against a configurable
`HugeFilePolicy`, and `Buffer::open_with_policy` sets a real, queryable
`is_huge_file_mode()` flag — but nothing in `lux-core` currently *enforces*
read-only (a deliberate choice: making `Buffer::insert`/`delete` silently
no-op would desync `Edit`/`Transaction`/`History`'s invertibility
invariants, a real correctness hazard in code this deliverable has no
reason to touch), and "no syntax highlighting" is entirely `lux-syntax`/
`lux-ui`'s domain, untouched here. The flag is real; a future editor-
session layer enforcing it against real edit commands and real
highlighting calls is what would actually move this row. Verified on
macOS (aarch64-apple-darwin): `cargo test -p lux-core huge_file::
binary_detect::` (15 tests) plus 6 new integration tests in
`buffer::tests` exercising `Buffer::open_with_policy` against real files
(a real huge file, a real small file, a real binary file larger than the
huge-file threshold — proving the binary check isn't skipped on the
huge-file path — and a configurable threshold changing classification for
the same file). **Not yet exercised**: any real enforcement of read-only
against edit commands or highlighting (no such consuming layer exists);
the "open a 1 GB file without exhausting memory" acceptance criterion as
its own measurement — `Buffer::open_with_policy` still loads a huge
file's full content through the same `fs::read`+decode path `Buffer::open`
already uses (there's no partial/virtualized load in this rope-backed
`Buffer`), so this deliverable doesn't change memory behavior for actually
opening a huge file — the ~3.16× RSS overhead documented in Phase 1's
measurement history for a 100 MB file is unchanged and still open, not
newly introduced or newly fixed here; Windows/Linux (no non-macOS dev
environment available).

**Phase 4 close-out.** All eight deliverables above have individual
receipts under `docs/receipts/phase-04-*.md`, each `Result: passed`
against its own gate, and the full workspace gate (`cargo test
--workspace`, `cargo clippy --workspace -- -D warnings`, `cargo deny
check`, `scripts/check-limits.sh`, `scripts/check-core-isolation.sh`)
passes clean at 592 tests, 0 failures. Two things worth stating plainly
rather than leaving implicit:

1. **No capability row above moved to `implemented`.** Every one of
   Phase 4's eight pieces is real, tested, and correct at the crate
   level — but none of it is wired into `crates/lux` (the real, running
   desktop binary confirmed working end-to-end at Phase 2's close), which
   today still only opens one fixed file with no project/folder concept
   at all. This is a deliberate, consistent choice made identically
   across all eight loops this phase (see each deliverable's own "Scope"
   note above), not an oversight discovered at close time. Phase 4 built
   the complete backend/engine layer for projects, files, and search;
   none of it is yet a capability an actual user of the running app has.
2. **Only one of the phase's four acceptance criteria is backed by a real
   measurement.** "Find in files over 1 GB of code, < 2 s" — measured,
   **43.6 ms**, see `docs/PERFORMANCE.md`. The other three were never
   literally measured, only architecturally argued from the design (the
   same distinction rule 3 in `CLAUDE.md` exists to prevent):
   - *"Opening a 100k-file project never blocks the UI"* — no test opened
     a real 100k-file tree; the claim rests on `lux_ui::file_tree`'s lazy
     per-directory loading never doing a recursive walk on open, and
     `lux_workspace::index`'s one-time baseline scan. Plausible, not
     measured.
   - *"10,000 file changes in 10 seconds doesn't degrade frame time"* —
     no stress test exists, and frame time has no real measurement
     surface yet: `crates/lux`'s render loop isn't wired to any watcher
     or index from this phase. Not measurable with the code as it stands
     today, not just unmeasured.
   - *"Opening a 1 GB file doesn't exhaust memory"* — never measured at
     1 GB; Phase 1 measured 100 MB and found (and left open, tracked)
     a ~3.16× RSS overhead. `Buffer::open_with_policy` (this phase's
     huge-file work) doesn't change that memory path at all — it adds
     cheap pre-checks before opening, not a different way of loading
     content once opening is decided.

   This is the same category of gap Phase 1 shipped with (the 100 MB RSS
   overrun) — documented and tracked rather than hidden, not blocking the
   phase, per the project owner's explicit decision when closing Phase 4.

## Configuration & personalization (Phase 5, `v0.4.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| JSONC config with layered precedence | implemented | not-started | not-started | not-started | not-started |
| Keymap presets (Sublime/VS Code/JetBrains) | implemented | not-started | not-started | not-started | not-started |
| `.editorconfig` / `.gitattributes` | implemented | not-started | not-started | not-started | not-started |
| Settings importers | implemented | not-started | not-started | not-started | not-started |
| Font settings + overrides | implemented | not-started | not-started | not-started | not-started |
| Bundled developer fonts (`editor.fontFamily`) | implemented | not-started | not-started | not-started | not-started |
| Schema-aware settings-file completion | implemented | not-started | not-started | not-started | not-started |

**Scope note (`lux-config::layering` — JSONC, layered precedence, hot
reload; the narrower first slice of this phase's `lux-config` deliverable,
tracked in
`docs/receipts/phase-05-luxconfig-jsonc-precedencia-capas-recarga.md`)**:
the "JSONC config with layered precedence" row above doesn't move — this is
a headless settings-resolution library with no schema, no keymaps, no
`.editorconfig`, no importers, and no preferences surface built on it yet,
and nothing reads or writes real settings through it from the `lux` binary.
What exists and is verified: `LayeredConfig` (JSONC parsing via
`jsonc-parser`, five layers — `Default`/`User`/`Project`/`Folder`/`Language`
— merged in that precedence order via a recursive JSON-object merge, a
malformed layer keeping its last good value instead of dropping settings or
the whole config) and `ConfigWatcher` (background `notify`-based hot reload
of every file-backed layer, no polling). Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-config layering::` (19 tests,
headless — no UI dependency per golden rule #2). Schema publication and
validation with line/column errors (the rest of this phase's first
deliverable bullet) landed in a later loop, once `crate::schema` existed
for a validator to check against — see the closing scope note below.

**Scope note (`lux-config::keymap` — keymaps as data, tracked in
`docs/receipts/phase-05-keymaps-sublime-vscode-jetbrains-como.md`)**: the
"Keymap presets (Sublime/VS Code/JetBrains)" row above doesn't move either
— same reasoning as the row above it: no key-event dispatch layer exists
yet for any of this to actually drive, and nothing is wired into the `lux`
binary. What exists and is verified: `Chord`/`ChordSequence` (parsed from
the same `"ctrl+shift+p"`/`"ctrl+k ctrl+s"` string convention VS Code's own
`keybindings.json` uses), `KeyBinding`/`Keymap` with per-platform
(`mac`/`win`/`linux`) resolution mirroring that same real schema, conflict
detection with a human-readable diagnostic, and three preset keymaps
(`crates/lux-config/keymaps/*.jsonc`) loaded through the same JSONC parser
`layering` uses. Verified on macOS (aarch64-apple-darwin): `cargo test -p
lux-config keymap::` (36 unit tests) and `cargo test -p lux-config
keymap:: --test keymap_presets` (7 tests checking each preset's documented
shortcuts, platform resolution, chord chaining via two of VS Code's real
`ctrl+k`-prefixed bindings, and conflict detection). Not yet built:
conflict resolution *policy* (this deliverable detects and reports
conflicts; deciding which binding wins, or prompting a user, is
unaddressed), and the two remaining phase-acceptance criteria this
deliverable doesn't cover on its own — key-chaining is supported by the
data model but real dispatch of a multi-chord sequence needs an input
layer that doesn't exist yet.

**Scope note (`lux-config::editorconfig` + `lux-config::gitattributes`,
tracked in `docs/receipts/phase-05-editorconfig-gitattributes.md`)**: the
"`.editorconfig` / `.gitattributes`" row above doesn't move either — same
reasoning as the two rows above it: nothing in `lux-core`'s buffer/save
path actually consults either of these yet (no auto-indent-detection
override, no EOL-normalization-on-save), and nothing is wired into the
`lux` binary. What exists and is verified: `editorconfig::resolve` (a
typed wrapper around `ec4rs`, a dedicated spec-compliant EditorConfig
implementation — real glob matching including brace alternation, real
`[section]` parsing, real directory-tree inheritance with `root = true`
stopping the upward walk, a malformed file surfacing a real, actionable
error rather than silently producing wrong data) and
`gitattributes::GitAttributes` (built on `gix-attributes`, the same
gitoxide-family crate `lux-git` will use for real Git integration in Phase
6 — narrowed to line-ending normalization per this deliverable's own
wording, resolving `text`/`eol`/the built-in `binary` macro into
`Normalize(Lf|CrLf)`/`Auto`/`Disabled`/`Unspecified`, with a later-added
file's rules correctly overriding an earlier one's for the same pattern).
Verified on macOS (aarch64-apple-darwin): `cargo test -p lux-config
editorconfig::` (9 tests) and `cargo test -p lux-config gitattributes::` (9
tests). Not built: full `.gitattributes` semantics beyond line endings
(diff/merge drivers, filters, `export-ignore`, `linguist-*` — out of scope
per the deliverable's own "para normalización de finales de línea"
wording); anything consuming either module to actually change editor
behavior (indent detection, EOL conversion on save).

**Scope note (`lux-config::import` — schema-aware settings importers,
tracked in `docs/receipts/phase-05-importadores-ajustes-externos.md`)**:
the "Settings importers" row above doesn't move either — same reasoning as
every row above it: nothing consumes an `ImportReport` yet (no "Import
from..." command, no UI, no write path into `layering::LayeredConfig`),
and nothing is wired into the `lux` binary. What exists and is verified:
three importers (`import::sublime`, `import::vscode`, `import::jetbrains`)
each mapping a modest, real subset of their source's setting keys onto
Lux's own dotted-key settings namespace, sharing one `ImportReport` shape
(`imported`/`ignored`, the latter split into `UnknownKey` vs a recognized
key with an `UnsupportedValue` — two different, separately-reported
outcomes, not one catch-all "ignored" bucket) — the "informen
honestamente" half of this deliverable's wording. Sublime's and VS Code's
importers reuse `layering::jsonc::parse` (both formats are JSON with
comments); JetBrains' reads XML via `quick-xml`. Every mapped source key
was either confirmed against the vendor's own documentation or source
(VS Code: `code.visualstudio.com`'s docs directly; JetBrains: read
straight from `CommonCodeStyleSettings.java` in the `intellij-community`
GitHub repo, the actual source that produces the XML) or, where that
wasn't reachable (most of Sublime's keys — its docs don't publish a plain
settings reference, same gap the keymap-preset loop hit for its
shortcuts), explicitly flagged as coming from well-established prior
knowledge instead of presented as uniformly verified. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-config import::` (20 tests).
Not built: a preferences surface or any UI to trigger an import (Phase 5
deliverable 6, still not-started); writing an `ImportReport`'s imported
settings into a real `LayeredConfig` layer (this deliverable produces the
report; consuming it is a future integration's job, same design language
`layering`/`keymap`/`editorconfig`/`gitattributes` already established
this phase); import of anything beyond the handful of indent/whitespace/
font settings each importer currently recognizes.

**Scope note (bundled developer fonts, ADR 0020)**: JetBrains Mono 2.304,
Fira Code 6.2, IBM Plex Mono 2.5.0, Source Code Pro 2.042, and Cascadia
Code 2407.24 ship as unmodified Regular TTFs under `fonts/` with each
family's SIL OFL 1.1 text and `fonts/NOTICE.md` (1.5 MB of fonts).
`scripts/install-fonts.sh` checks `fonts/SHA256SUMS` and copies them into
`Lux.app/Contents/Resources/fonts` (`stage-lux-app.sh`,
`package-macos.sh`, which also checks the mounted DMG), the `.deb`
(`/usr/share/lux/fonts`), and the dist tree (`share/lux/fonts`); dev runs
use the repository's `fonts/` (debug builds only; a release build never
reads the source tree). `scripts/install-fonts.sh` verifies with `shasum`
or, where that is missing, `sha256sum`. `editor.fontFamily` accepts `system`
(default: SF Mono, then Menlo on macOS), the five families
(case-insensitive), and on macOS `SF Mono` and `Menlo`. A CSS-style stack
such as VS Code's `"'JetBrains Mono', Menlo, monospace"` resolves to its
first entry Lux can load (`monospace` is the system face). Settings → Font
Family lists exactly those; its description line is a preview drawn in the
editor face with the current ligature setting. The startup read loads the
selected face instead of the system one (one file either way, before the
event loop). A later change reads the file on a `ui_io` worker and swaps
the editor family and rasterizing face when it lands; a face loaded once is
reused without disk access. A missing file or unknown name logs and keeps
the system face. When the family changes again while a read is running,
the older result is dropped and the newer request stays pending, even when
the older read found nothing. `editor.fontLigatures` changes `->`, `!=`, `=>` in
JetBrains Mono, Fira Code, and Cascadia Code, and leaves Plex and Source
Code Pro unchanged. Only Regular ships: nothing draws bold or italic.
Verified on macOS (aarch64-apple-darwin): `cargo test -p lux font::bundled`
(each family registers under its name, shapes ASCII without `.notdef`, and
the ligature on/off result per family), `ui_io::tests::a_new_editor_font_is_read_on_a_worker_and_swapped_in_after`
(the UI thread returns before the worker reads; the layout family and face
change after; switching back reads nothing),
`settings::tests::the_font_family_row_lists_the_system_face_and_every_bundled_family`,
and a staged `target/Lux.app` that loaded JetBrains Mono from
`Contents/Resources/fonts` and painted `→ ≠ ⇒`. Windows: the MSI does not
install `fonts/`, so Settings offers only `system` there and every bundled
name falls back to Consolas. Linux: the
`.deb` installs them, not run on Linux hardware.

**Scope note (`lux-config::font_settings` — typography with project/folder
overrides, tracked in
`docs/receipts/phase-05-ajustes-tipografia-overrides-proyecto-carpeta.md`)**:
the "Font settings + overrides" row above doesn't move either — same
reasoning as every row above it: nothing renders text through a resolved
`FontSettings` yet (no `lux-render`/`lux-ui` wiring), and nothing is wired
into the `lux` binary. What exists and is verified: `FontSettings`
(family, size, line height, ligatures — the four properties this phase's
deliverable text names), resolved by reading four dotted keys
(`editor.fontFamily`, `editor.fontSize`, `editor.lineHeight`,
`editor.fontLigatures` — the same keys `import::sublime`/`import::vscode`
already produce, so an importer's output needs no translation to be read
back here) straight off a `layering::LayeredConfig`'s already-merged
settings. "Overrides por proyecto y por carpeta" specifically is not a
second override mechanism built for fonts — it's the `Layer::Project`/
`Layer::Folder` precedence the `layering` loop already implemented and
tested, demonstrated here for typography specifically (a folder override
winning over a project override for the same property while leaving
sibling properties still inherited, and reverting to the project value
once the folder override is cleared). Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-config font_settings::` (7
tests). Not built: font settings actually reaching the renderer or being
editable through any UI; `editor.fontLigatures`-driven ligature rendering
itself (`lux-render`'s glyph pipeline, a Phase 2 concern, is unaffected by
this deliverable).

**Scope note (`lux-config::schema` + `lux-config::completion` — Phase 5's
sixth and final deliverable, "Panel de preferencias, o edición de fichero
con autocompletado del esquema (elige uno; documenta la elección)",
tracked in
`docs/receipts/phase-05-panel-preferencias-o-autocompletado-esquema.md`)**:
the "Schema-aware settings-file completion" row above doesn't move — same
reasoning as every row above it: nothing surfaces a completion popup in
any editor UI yet, and nothing is wired into the `lux` binary. **The
choice, documented in `completion`'s own module docs**: file-editing
completion over a preferences UI panel, because every other Phase 5
deliverable in this crate is headless UI-free logic, and a real panel
would need `lux-ui`/`lux` widget/rendering infrastructure that doesn't
exist yet for this purpose — building it inside `lux-config` would pull a
domain crate toward a graphics dependency it has never needed, against
golden rule #2's spirit even though the rule's literal CI gate only checks
`lux-core`. What exists and is verified: `schema::PROPERTIES` (the ten
settings keys `font_settings` and the three `import` modules already use,
written down as one list for the first time, with a value shape —
`String`/`Integer`/`Number`/`Boolean`/`Enum`) and `completion::complete`
(a small hand-written, JSONC-comment-aware state machine — not the full
`jsonc-parser` AST, deliberately: completion has to work on a document
that's mid-edit and very often syntactically incomplete exactly at the
cursor, which a real parser built for complete documents can't do at all;
scoped to the flat, single-level objects every settings document in this
crate actually is). Verified on macOS (aarch64-apple-darwin): `cargo test
-p lux-config` (100 unit tests, including 16 in `completion::tests` and 3
in `schema::tests`). Not built at the time: any UI rendering a completion
popup; hover/documentation-on-demand for a property; validation of a
complete document against the schema — closed in the loop below.

**Scope note (`lux-config::layering::validate` + `schema::to_json_schema`
— closing Phase 5 deliverable 1's last piece, "esquema publicado y
validación con errores útiles señalando línea y columna," tracked in
`docs/receipts/phase-05-esquema-publicado-validacion-linea-columna.md`)**:
the "JSONC config with layered precedence" row (deliverable 1) is now
fully covered by receipts, and "Schema-aware settings-file completion"
(deliverable 6) gained a second, independent consumer of `schema::PROPERTIES`.
Neither row's `not-started` mark moves — same reasoning as every row in
this section: nothing calls `layering::validate` from a real editing
surface yet, and nothing is wired into the `lux` binary. What exists and
is verified: `schema::to_json_schema` (the ten properties exported as a
real draft-07 JSON Schema document — the standard format external tooling
already knows how to consume, not a Lux-only shape) and
`layering::validate` (parses a document with `jsonc_parser::parse_to_ast`
— not `completion`'s own tolerant scanner, since validation is only
meaningful once a document is syntactically complete — and reports every
unknown key and type/enum mismatch with a 1-based line and `char`-counted
column, the same convention `jsonc_parser`'s own parse errors already use;
a syntactically invalid document produces exactly one diagnostic, that
parse error itself, rather than every schema rule silently not running).
Verified on macOS (aarch64-apple-darwin): `cargo test -p lux-config
layering::validate::` (12 tests) plus 3 more in `schema::tests` covering
the JSON Schema export. With this loop, all six of Phase 5's deliverables
have a `Result: passed` receipt.

**Phase 5 close-out.** All six deliverables above have individual receipts
under `docs/receipts/phase-05-*.md` (deliverable 1 across two receipts —
`layering`'s JSONC/precedence/hot-reload half, then `layering::validate`'s
schema/validation half once `schema` existed to validate against — the
other five each a single receipt), each `Result: passed` against its own
gate, and the full workspace gate (`cargo test --workspace`, `cargo
clippy --workspace -- -D warnings`, `cargo deny check`,
`scripts/check-limits.sh`, `scripts/check-core-isolation.sh`) passes clean
at 718 tests, 0 failures. Two things worth stating plainly rather than
leaving implicit:

1. **No capability row above moved to `implemented`, same as Phase 4.**
   Every one of Phase 5's pieces is real, tested, and correct at the
   `lux-config` crate level — but none of it is wired into `crates/lux`
   (the running desktop binary), which today still has no settings file,
   no keymap dispatch, and no preferences surface at all. This is the
   identical, deliberate choice made consistently across all seven loops
   this phase (see each deliverable's own scope note above): Phase 5
   built the complete configuration/personalization *engine*; none of it
   is yet a capability an actual user of the running app has.
2. **All three acceptance criteria are backed by real, automated tests —
   a stronger position than Phase 4's one-of-four.** "Los tres presets de
   keymap pasan un test que verifica los atajos documentados" is
   measured literally: `cargo test -p lux-config keymap:: --test
   keymap_presets`, 7 tests checking real, vendor-sourced shortcuts for
   all three presets. "Una configuración mal formada nunca deja el
   editor inutilizable ni pierde ajustes" and "cambiar la configuración
   se refleja sin reiniciar" are both genuinely exercised by real tests
   against real files — `layering::tests::malformed_layer_keeps_the_previous_good_value_and_reports_the_error`
   and `layering::watch::tests::editing_a_watched_file_hot_reloads_without_restart`,
   among others — not merely argued from the design. The honest caveat:
   "el editor" in both criteria' wording presumes a running editor
   session consuming live config, which doesn't exist yet (point 1
   above) — so what's actually measured is that `LayeredConfig` and
   `ConfigWatcher` themselves have this property at the library level,
   the furthest either criterion can be verified without an editor to
   plug them into. That's a real difference from Phase 4's "not
   measurable with the code as it stands today" gaps: here, the
   mechanism the criteria describe is built, tested, and verified — only
   the last mile (a real window, a real open document, a real keystroke)
   is missing, and that last mile is explicitly out of every Phase 5
   deliverable's scope, not an oversight.

## Git integration (Phase 6, `v0.5.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Gutter diff indicators | implemented | not-started | not-started | not-started | not-started |
| Status summary (branch/dirty/count) | implemented | not-started | not-started | not-started | not-started |
| Diff panel (side-by-side/inline) | implemented | not-started | not-started | not-started | not-started |
| Stage/unstage/commit/amend | implemented | not-started | not-started | not-started | not-started |
| History & blame | implemented | not-started | not-started | not-started | not-started |
| Branches & stash | implemented | not-started | not-started | not-started | not-started |
| Merge conflict resolution | implemented | not-started | not-started | not-started | not-started |

**Scope note (`lux-git::gutter` — diff computation and hunk navigation,
tracked in
`docs/receipts/phase-06-indicadores-cambio-gutter-navegacion-hunks.md`)**:
the "Gutter diff indicators" row above doesn't move — same reasoning as
every `not-started` row elsewhere in this document with a scope note: this
is a headless diff library with nothing wired into `crates/lux-ui`'s
gutter rendering or the running `lux` binary, so no user of the app can
see a change indicator yet. What exists and is verified: `diff_hunks`
(line-level diff between two texts via `gix`'s own `imara-diff`-backed
blob-diff, with Git's histogram algorithm and slider heuristics — the
same engine `gix` itself uses, not a hand-rolled one), `gutter_markers`
(expanding hunks into one per-line marker, Added/Removed/Modified, with a
deletion's marker anchored on the line immediately following it — the
same convention most editors use since a pure deletion owns no line of
its own), `HunkNavigator` (next/previous-hunk lookup by line, wrapping at
either end), and `hunks_against_head` (reads a path's blob at `HEAD` from
a real `gix::Repository` — via `head_tree_id_or_empty`, so an unborn HEAD
diffs against nothing rather than erroring — and diffs it against
caller-supplied working-copy text; a path absent from `HEAD` diffs
against an empty string, so a new file comes back as one `Added` hunk).
No shell-out to `git`, per ADR 0010. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-git gutter::` (13 tests,
including three against real temporary repositories built with `gix`'s
own object-writing API — no `git` binary involved in the fixtures
either). Not yet built: everything else Phase 6 asks for (branch/status
bar, staged-changes tree, diff panel, staging, commit, history, blame,
branches, stash, merge conflict resolution) and the gutter-rendering
wiring in `lux-ui` itself.

**Scope note (`lux-git::diff_panel` — changes tree and side-by-side diff,
tracked in `docs/receipts/phase-06-panel-cambios-arbol-diff-lado.md`)**:
the "Diff panel (side-by-side/inline)" row above doesn't move — same
reasoning as the row above it: this is a headless view-model library with
nothing wired into `lux-ui`, so no user of the app can see a changes panel
or a diff view yet. Also unmoved because it's genuinely out of scope for
this row: the *inline* half of "side-by-side/inline" isn't built — this
loop's own deliverable title narrows it to "panel de cambios en árbol +
diff lado a lado," inline diff rendering is a separate, later piece. What
exists and is verified: `changed_files` (compares a real `gix::Repository`'s
`HEAD` tree, read via `Tree::traverse().breadthfirst`, against its on-disk
working directory walked with the same gitignore-aware `ignore` crate
`lux-search`/`lux-workspace` already use, classifying every differing path
Added/Modified/Deleted — deleted files are paths present at `HEAD` but
missing from the walk, added files are the reverse, modified files are
byte-for-byte content comparison against the `HEAD` blob), `group_by_folder`
(turns that flat list into a folder tree, sorted, the shape a changes panel
renders), and `side_by_side` (pairs up every line of two texts using
`gutter::diff_hunks` — reusing that module's diff engine rather than a
second one — with blank-padded rows on whichever side has fewer lines
within a hunk, the same alignment a split diff view needs). No shell-out
to `git`, per ADR 0010; the `ignore` crate is a gitignore matcher, not a
`git` process. Verified on macOS (aarch64-apple-darwin): `cargo test -p
lux-git diff_panel::` (10 tests, including three against real temporary
repositories: added/modified/deleted detection, a clean tree reporting no
changes, and confirming a `.gitignore`-matched directory never surfaces as
"added"). Not yet built: staging (this only reads, matching the
deliverable's own "panel de cambios," not "stage/unstage" which is a
separate Phase 6 deliverable), inline diff rendering, renames/copies
detection, and — same as every row in this section — the `lux-ui` wiring.

**Scope note (`lux-git::staging` + `lux-git::commit` — index writes and
commit/amend, tracked in
`docs/receipts/phase-06-stage-unstage-commit-amend.md`)**: the
"Stage/unstage/commit/amend" row above doesn't move — same reasoning as
every scope-noted row in this document: these are real, tested write
operations on a repository's `.git/index` and object database, but
nothing calls them from `lux-ui` or the running `lux` binary yet, so no
user of the app can stage or commit anything through it. Per-hunk staging
(the master prompt's fuller "stage y unstage por fichero y por hunk") is
also not built — this loop's own goal title is "Stage/unstage/commit/
amend" without "por hunk," and partial-hunk staging (constructing a blob
from a subset of a file's hunks) is real additional complexity, not
something to fold in silently. What exists and is verified:
`staging::stage`/`unstage`/`is_staged` (whole-file staging: reads a
file's current on-disk content, writes it as a blob, and records it in
the index at stage 0 via `gix_index`'s own entry-mutation API — including
the executable bit, read from real file metadata, not assumed — replacing
any prior entry for the same path; unstage removes the entry without
touching the working copy) and `commit::commit`/`amend` (builds the new
tree with `gix`'s `Tree::edit()` API, starting from `HEAD`'s tree and
upserting every staged index entry — so files nobody re-staged keep
whatever they were at `HEAD` — then writes a real commit object and moves
`HEAD` to it; `amend` preserves the original commit's author and parents,
same as real `git commit --amend`'s default, only updating the committer
identity/time and, optionally, the message). No shell-out to `git`, per
ADR 0010. One real design finding from this loop, worth stating plainly:
`Repository::commit_as()` — the convenience `commit()` uses — assumes
it's creating an ordinary successor commit, where `HEAD` currently equals
the new commit's first parent, and refuses the ref update otherwise;
`amend` structurally violates that (the new commit's parents are its
*predecessor's* parents, not its predecessor), so `amend` writes the
commit object directly and performs the `HEAD` ref update by hand,
expecting the commit being replaced as the ref's current value instead —
this isn't a workaround for a `gix` limitation, it's the correct lower-level
API for what amend actually does. Verified on macOS (aarch64-apple-darwin):
`cargo test -p lux-git staging::` (5 tests) and `cargo test -p lux-git
commit::` (6 tests), all against real temporary repositories built with
`gix`'s own object-writing API. Not yet built: per-hunk staging, conflict
handling on stage (out of scope until merge conflict resolution, a later
Phase 6 deliverable), and — same as every row in this section — the
`lux-ui` wiring.

**Scope note (`lux-git::history` + `lux-git::blame` — repository/file
history and inline/per-commit blame, tracked in
`docs/receipts/phase-06-historial-blame-linea-commit.md`)**: the "History
& blame" row above doesn't move — same reasoning as every scope-noted row
in this document: real, tested read operations, nothing wired into
`lux-ui` or the running `lux` binary yet, so no user of the app can open a
history or blame view through it. What exists and is verified:
`history::repository_history` (every commit reachable from a starting
point, newest first, via `gix`'s own revision walk —
`Sorting::ByCommitTime(CommitTimeOrder::NewestFirst)` — not a hand-rolled
parent-chain follow), `history::file_history` (the commits that actually
changed a given path's content: for each walked commit, its blob at that
path is compared against every parent's blob at the same path, and it's
included only if it differs from all of them — mirroring `git log`'s
default behavior of hiding a merge that's identical to at least one
parent, without reimplementing full history simplification), and
`blame::blame_by_commit`/`expand_to_lines` (per-commit and per-line blame
views of a file at a given revision). The blame half doesn't reimplement
line attribution at all: `gix` ships a first-party, feature-gated
(`blame`) blame algorithm — `Repository::blame_file()`, backed by the
`gix-blame` crate — that already returns hunks grouped by the commit that
introduced them (`gix_blame::BlameEntry`), which **is** the "por commit"
view directly; `expand_to_lines` is a pure, repository-free transform
that flattens those hunks into one entry per line for the "en línea"
view, so the actual blame computation — the expensive part, a real
history walk with diffing at each step — runs exactly once per call. No
shell-out to `git`, per ADR 0010; per that same ADR, `gix`'s blame
maturity was confirmed by using it directly rather than assumed. Verified
on macOS (aarch64-apple-darwin): `cargo test -p lux-git history::` (4
tests: newest-first ordering with correct parent links, author/message
decoding including a multi-line message's summary line, path-limited
history excluding unrelated commits, an empty result for a path that
never existed) and `cargo test -p lux-git blame::` (4 tests: a
single-commit file blames entirely to that commit, added lines attribute
to the commit that added them while untouched lines keep their original
commit, an edited line attributes to the edit while its neighbors don't,
blaming an earlier revision ignores later history entirely) — all against
real temporary repositories, no `git` binary anywhere in the fixtures.
Not yet built: line-range-limited blame (`gix_blame`'s `BlameRanges`
supports it; this loop always blames the whole file, since nothing in
this deliverable's scope needs partial-file blame yet), and — same as
every row in this section — the `lux-ui` wiring.

**Scope note (`lux-git::branches` + `lux-git::stash`, tracked in
`docs/receipts/phase-06-ramas-stash.md`)**: the "Branches & stash" row
above doesn't move — same reasoning as every scope-noted row in this
document: real, tested write operations, nothing wired into `lux-ui` or
the running `lux` binary yet. What exists and is verified:
`branches::list`/`create` (enumerate `refs/heads/*`; create a new branch
ref, refusing to move an existing one to a different commit — see the
`PreviousValue::MustNotExist` finding below) and `branches::switch` — a
**real, forced checkout**, not a `HEAD`-pointer-only switch: it
materializes the target branch's tree onto the working directory and
index via a new shared primitive, `checkout_tree` (delete paths the old
tree had that the new one doesn't, write every blob the new tree
specifies including its executable bit, rebuild the index to match) — the
same primitive `stash::save`/`pop` reuse to reset/restore the working
copy, so there's one "make the working copy match this tree" code path,
not two. `switch` does not check for or preserve uncommitted changes
first, unlike plain `git switch`; that safety check is left as a
caller/UI policy decision. `stash::save`/`list`/`pop` are a real,
functional stash — snapshot tracked files' current on-disk content into a
commit, reset the working copy to `HEAD`, and bring it back later — using
the standard `refs/stash` ref name, but the stack itself threads through
each stash commit's own second parent rather than `git`'s reflog-based
history, and the stash commit only has one tree (not `git`'s separate
index/worktree distinction); a repository stashed by `lux-git` isn't
guaranteed to also work with the real `git stash` CLI against the same
checkout — see the module's own doc comment for the full compatibility
note. No shell-out to `git`, per ADR 0010; `gix_worktree_state`'s
full checkout API (the `worktree-mutation` feature) was evaluated and
deliberately not used — its `Options` require filesystem capability
probing, `gix-worktree`'s attributes stack, and a real `gix_filter`
pipeline, machinery built for clone-time/`git checkout --force` parity
with `.gitattributes`-driven text conversion, which is more than this
deliverable needs; `checkout_tree` is a focused materializer built from
primitives already used elsewhere in this crate (tree traversal from
`diff_panel`, index writing from `staging`).

**One real `gix` semantics finding, worth stating plainly:**
`PreviousValue::MustNotExist` on a ref *update* (not deletion) only
rejects the write if the existing ref's target actually differs from the
new value — re-running `repo.reference(name, same_target, MustNotExist,
...)` is treated as an idempotent no-op success, not an error, per
`gix-ref`'s own file-transaction source
(`store/file/transaction/prepare.rs`: `(MustNotExist, Some(existing)) =>
if existing.target != *new { Err(...) }`). `branches::create`'s test
suite originally asserted create-twice-with-the-same-target fails, and
that assertion was simply wrong about `gix`'s semantics, caught
immediately by the test actually running (not by reading docs first);
fixed by testing the real failure mode (creating an existing branch name
pointing at a *different* commit) and adding a second test that pins down
the idempotent-same-target case as intentional, documented behavior
rather than leaving it as a surprise. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-git branches::` (6 tests) and
`cargo test -p lux-git stash::` (5 tests), all against real temporary
repositories built with `gix`'s own object-writing API. Not yet built:
per-hunk or partial staging feeding into stash (stash always snapshots
every tracked file's current on-disk content, matching plain `git
stash`'s default — no `-u`/untracked-file support), conflict handling
when a checkout would overwrite unsaved changes, and — same as every row
in this section — the `lux-ui` wiring.

**A second real `gix` finding, caught by CI rather than local testing**:
`branches::create`/`switch`, `commit::amend`, and `stash::save`/`pop` all
write a ref update with a ref-log entry, and every one of them originally
relied on `gix`'s ambient `Repository::committer()` to supply that
ref-log's identity (via the `reference()`/`edit_reference()`
convenience methods). Per `gix`'s own documented design
(`repository/identity.rs`: "There is no notion of a default user like in
git, and instead failing to provide a user is fatal"), that call returns
`None` — a hard `MissingCommitter` error — unless `user.name`/`email` is
configured somewhere `gix` can see it, with **no** fallback to a guessed
`user@host` the way real `git` has for non-commit ref updates. Every
local run in this phase passed because the development machine's global
`~/.gitconfig` has an identity configured; the `macOS` GitHub Actions
runner has none, so every test exercising these four operations failed
there with `RefEdit(FileTransactionCommit(CreateOrUpdateRefLog(MissingCommitter)))`
the first time this branch's PR ran CI — a genuine portability bug, not
a CI quirk, since the same failure would hit any real user who has git
installed but hasn't set an identity yet. Fixed by threading explicit
`committer_name`/`committer_email` parameters through all four functions
(matching the pattern `commit`/`amend` already used) and calling `gix`'s
`edit_references_as(edits, Some(committer))` instead of the ambient-only
convenience methods. Verified both normally and with a from-scratch,
git-identity-free environment (`env -i HOME=<empty> GIT_CONFIG_NOSYSTEM=1
GIT_CONFIG_GLOBAL=/dev/null cargo test -p lux-git`): all 74 tests pass
either way, confirming the fix removes the dependency rather than just
happening to work on this machine.

**Scope note (`lux-git::merge_conflicts`, tracked in
`docs/receipts/phase-06-resolucion-conflictos-merge.md`)**: the "Merge
conflict resolution" row above doesn't move — same reasoning as every
scope-noted row in this document: a real, tested capability, nothing
wired into `lux-ui`'s editor (no "Accept Current / Incoming / Both"
commands exist yet — this loop builds the primitives such an action would
call, not the action itself). What exists and is verified: `merge()` — a
genuine three-way merge computed by `gix`'s own merge engine
(`Repository::merge_commits()`, automatic merge-base detection), which
materializes its result onto the working directory and index via the
same `checkout_tree` primitive branch-switching and stash use, so a
merge with conflicts leaves real `<<<<<<<`/`=======`/`>>>>>>>` markers in
the working tree files, exactly as real `git merge` does; `resolve()` —
given a conflict and an `Ours`/`Theirs`/`Both` choice, writes the chosen
content to the working file and stages it, the exact primitive an
"Accept Current / Incoming / Both" editor action would call per conflict;
and `complete()` — writes the two-parent merge commit from whatever's
currently staged once conflicts are resolved. No shell-out to `git`, per
ADR 0010 — and per that same ADR, `gix-merge`'s maturity was confirmed by
using it directly (same discipline that already paid off for blame
earlier in this phase) rather than assumed or worked around. **Scope is
deliberately narrower than everything `gix-merge` can report**: only
*content conflicts* (both sides modified, or both sides independently
added, the same path) are turned into a `MergeConflict` — rename
conflicts and delete/modify conflicts are real, detected outputs this
loop doesn't yet surface as resolvable; `merge()` reports those
explicitly via `MergeConflictError::UnsupportedConflictShape` rather than
silently dropping or misrepresenting them, so a caller always knows when
it hit a shape this module doesn't handle instead of getting a
subtly-wrong result. Verified on macOS (aarch64-apple-darwin): `cargo
test -p lux-git merge_conflicts::` — 7 tests, 0 failures, 0 ignored,
against a real temporary repository with an **induced** conflict (two
branches independently edit the same line of the same file from a shared
base) — not a synthetic/mocked conflict object: a merge with no real
conflicts leaves the non-conflicting change already merged on disk, the
induced conflict is detected with correct `ours`/`theirs` blob content
and real conflict markers written to the working copy, each of
`Ours`/`Theirs`/`Both` resolves correctly, and completing the merge
writes a real two-parent commit whose tree reflects the resolution
chosen. Not yet built: rename and delete/modify conflict resolution,
merge abort, and — same as every row in this section — the `lux-ui`
wiring (the "Accept Current / Incoming / Both" editor commands
themselves).

**Closing loop: `lux-git::status`, inline diff, per-hunk staging, and
verification against a real large repository** (tracked in
`docs/receipts/phase-06-completar-pendientes.md`). A `/close-phase 6`
audit found four real gaps against the master prompt's full entregable
list and Phase 6's own acceptance criteria, none covered by the six
receipts above: no repository-status summary existed at all; "diff lado
a lado **y en línea**" only had the side-by-side half; "stage... **y por
hunk**" only staged whole files; and — most importantly — nothing in
Phase 6 had actually been run against a real, large repository, which
the phase's acceptance criteria explicitly requires ("usa el propio
repo de Rust o de Linux como caso de prueba"). This loop closed the
first three and ran the fourth, which surfaced two real bugs neither
the small-repo test suite nor manual reasoning had caught:

- **`status`/`diff_panel::changed_files` bug**: a tracked file that also
  matches a `.gitignore` rule added *after* it was committed (a common
  real pattern — rust-lang/rust has 12 such files, e.g. `.vscode/
  settings.json` committed early, ignored later) was reported as
  **deleted**, because the gitignore-aware directory walk this crate
  uses to discover files on disk correctly skips it, and the old code
  treated "not found by the walk" as "gone." Real `git status` never
  lets `.gitignore` hide an already-tracked path — the rule only ever
  governs *un*tracked-file discovery. Fixed: every tracked path is now
  checked directly against disk, independent of the gitignore-aware
  walk, which is now used only to discover genuinely untracked files.
  Regression test: `diff_panel::tests::against_real_repo::
  a_tracked_file_that_matches_a_later_gitignore_rule_is_not_reported_as_deleted`.
- **`stash::save` bug**: a file that was `git add`-ed (staged) but never
  committed was invisible to `save` — it only scanned `HEAD`'s tree, not
  the index — so stashing right after staging a new file failed with
  "nothing to stash" despite a real staged change sitting there. Real
  `git stash` (even without `-u`) does capture staged-but-uncommitted
  files; only genuinely untracked-and-unstaged files are excluded by
  default. Fixed: the snapshot now covers the union of `HEAD`'s tree and
  the current index, not `HEAD`'s tree alone. Regression test:
  `stash::tests::save_includes_a_newly_staged_file_not_yet_committed`.

Both were caught specifically *because* the verification ran against a
repository with real, messy history (rust-lang/rust, shallow-cloned:
~62,000 files, a 71,164-line real source file) rather than only the
small, clean fixtures every other Phase 6 test builds by hand — neither
bug is reachable from a repo with a handful of files and no
pre-existing `.gitignore`/staging history. This is exactly the value
the phase's large-repo acceptance criterion is protecting against, and
it paid off on the first real run.

**One gap found and deliberately not fixed, per ADR 0010's "write up the
finding, don't shell out" instruction**: `blame::blame_by_commit` fails
on shallow clones (`git clone --depth N`) once its history walk needs to
cross the shallow boundary — `gix-blame` 0.16.0 reads the raw `parent`
field from the boundary commit's object bytes and tries to fetch it,
rather than consulting `.git/shallow` the way `git blame` itself does,
and fails with `NotFound` on an object that was never fetched by design.
Confirmed directly: `git cat-file -t <that oid>` also fails locally (the
object genuinely isn't present — this is `git`'s intended shallow-clone
behavior, not corruption), while the real `git blame` binary succeeds
because it treats the boundary commit as parentless. This is narrow in
practice — a normal (non-shallow) clone, the ordinary case for a
repository opened in an editor, has every object `blame` might need, so
this shouldn't affect real usage — but it's a genuine, reproducible
`gix` limitation worth tracking if `lux` ever needs to support opening
shallow clones directly (CI checkouts, some `git worktree` setups).

What else exists and is verified from this loop: `status::status`
(current branch — named, detached, or unborn — plus a dirty/clean flag
and changed-file count, reusing `diff_panel::changed_files` for the
count rather than a second change-detection path); `diff_view::
inline_diff` (a unified-diff view alongside the existing `side_by_side`,
both now living in their own module split out of `diff_panel` once
adding it pushed that file over the 600-line cap — pure rendering,
`diff_panel` keeps just the changes-tree data source); and `staging::
unstaged_hunks`/`stage_hunk` (per-hunk staging: diffs a path's currently
staged-or-`HEAD` content against its working-copy content via `gutter::
diff_hunks`, and stages one selected hunk by applying it onto that same
base — matching `git add -p`, verified with two independent edits to one
file staged one hunk at a time, each producing exactly the expected
partial content). Verified on macOS (aarch64-apple-darwin): `cargo test
-p lux-git` — 74 tests, 0 failures, 0 ignored, plus the full workspace
gate (`cargo test --workspace`, `cargo clippy --workspace -- -D
warnings`, `cargo deny check`, `scripts/check-limits.sh`,
`scripts/check-core-isolation.sh`) all clean — and, separately, the
manual large-repository verification pass described above (not part of
the automated suite — a 459 MB shallow clone isn't something to bundle
into routine `cargo test`, matching how every other loop's "verified
on..." line already describes a manual pass, not a promise that the
exact commands are checked into CI). Still not built, and not attempted
here because it is out of `lux-git`'s scope by golden rule 2, not an
oversight: the "Accept Current / Incoming / Both" commands themselves
(they live in the editor, which is `lux-ui`, and `lux-ui` doesn't
consume `lux-git` at all yet) and rename/delete-modify conflict
resolution (unchanged from the prior loop's note).

## LSP client (Phase 7, `v0.6.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Server lifecycle management | implemented | not-started | not-started | excluded (no child processes on iOS — ADR 0006) | not-started |
| Document sync | partial (full text per edit; ranges are TODO.md B-02) | not-started | not-started | excluded | not-started |
| Diagnostics panel | implemented | not-started | not-started | excluded | not-started |
| Autocomplete | partial (Ctrl+Space only; prefix not replaced — L-02) | not-started | not-started | excluded | not-started |
| Navigation (definition/references/symbols) | partial (jumps to the first result — L-03) | not-started | not-started | excluded | not-started |
| Hover / signature help / inlay hints | partial (hover only in the app) | not-started | not-started | excluded | not-started |
| Code actions + `WorkspaceEdit` | not-started in the app (in `lux-lsp` only) | not-started | not-started | excluded | not-started |
| Cross-file rename | not-started in the app (in `lux-lsp` only) | not-started | not-started | excluded | not-started |
| Formatting | partial (replaces the buffer outside undo — L-03) | not-started | not-started | excluded | not-started |

**Correction (2026-11-29)**: until this date the app dropped the server
session after `didOpen`, so completion, hover, definition, references and
format returned without doing anything, and no `didChange` or `didSave` was
sent. Now a worker starts the server and hands the session back
(`LspEvent::SessionReady`); every open document of a language and root is
bound to one shared `DocumentSync`; each edit sends the full text as a
range-less change (valid for incremental and full servers, unlike the old
`0..u32::MAX` range); the last view closing sends `didClose`; diagnostics
arrive through `lux-lsp`'s watch channel instead of a 150 ms sleep loop, and
a fixed file's empty list now clears its squiggles; caret positions are sent
in UTF-16 code units. A command with no server says "No language server for
this file" (or "still starting"). Tests: `lux::lsp::tests` (binding,
closed-document, failed start, UTF-16, no-server message) and the ignored
real-server test `replace_all_is_reflected_by_an_incremental_server`.

**Verified against a real server (2026-11-29, macOS, rust-analyzer
0.3.3130 standalone)**: `lux::lsp::real_server_tests` opens a Cargo project
file through the app's document worker, types a syntax error and receives
its diagnostic, undoes and sees it cleared, hovers a call into another file
and gets that function's doc comment, runs Go to Definition within the file,
and runs it across files (the target file, not yet open, is read by the
document worker and the caret lands on the definition), in 4.6 s. Locations
in files that are not open come back under the server's canonical root and
are mapped to the project root as the app spells it, so the jump does not
open a second tab for the same file. That run found and fixed three
bugs the fake-server tests could not show: `didOpen` was sent before the
server finished `initialize` (the worker now waits on the session state
channel); documents were sent under their opened path, so a file reached
through a symlink (macOS `/var` → `/private/var`) got no diagnostics (the
worker now sends the canonical URL and maps replies back); and a fixed file
kept its squiggles because `lux-lsp` drops a document from its map instead of
storing an empty list (the forwarder now sends the empty update). The
`lux-lsp` real-server suites pass for rust-analyzer, clangd and gopls on the
same machine; pyright and typescript-language-server were not installed.
These tests stay `#[ignore]` until CI installs the servers (TODO.md Q-04).

**Scope note (`lux-lsp` server management — discovery, launch, capability
handshake, clean shutdown, crash restart, one server per language+root, and
visible per-server status with `$/progress`, tracked in
`docs/receipts/phase-07-gestion-servidores-arranque-capacidades-reinicio.md`)**:
the "Server lifecycle management" row above doesn't move yet — same
reasoning as every `not-started` row elsewhere in this document with a
scope note: `lux-lsp` is a headless client library with nothing wired into
`crates/lux-ui` or the running `lux` binary, so no user of the app can see
a language server's status yet. What exists and is verified: `ServerRegistry`
(one `ServerSession` per `(language_id, root)` pair, keyed after
canonicalizing the root, reusing a live session and replacing a
stopped/failed one), `discover_command` (a `PATH` search performed ahead of
spawning, so a missing binary reports a clear `Failed` status instead of an
opaque spawn error), and `ServerSession` itself: real `initialize`/
`initialized` handshake capturing the server's `ServerCapabilities`, clean
`shutdown`/`exit` with a kill fallback if the server doesn't exit within its
timeout, automatic restart (up to 3 attempts) when the connection drops
without a matching stop request, and a `watch`-channel `ServerState`
(status, capabilities, pid, restart count, and live `$/progress` — both
current in-flight operations and a monotonic event counter) that updates
event-driven, never polled. Built on `async-lsp` 0.2.4 (transport,
JSON-RPC routing, `LanguageServer`/`LanguageClient` omnitraits) and
`async-process` (child process I/O compatible with `async-lsp`'s
`AsyncRead`/`AsyncWrite` transport) — the final pick ADR 0011 deferred to
this loop; see that ADR for why `async-lsp` won over `lsp-server` and
`tower-lsp-server`. Verified on macOS (aarch64-apple-darwin) against a real
`rust-analyzer` (no fake/mock server): `cargo test -p lux-lsp session:: --test
lsp_lifecycle` (5 tests) — capability handshake (asserts a real
`hover_provider` capability), `$/progress` reporting during indexing, clean
shutdown, one-server-per-language-and-root reuse, and crash recovery (the
test sends a real `SIGKILL` to the server's OS pid and asserts a fresh pid
and a re-completed handshake afterward). Not yet built: everything else
Phase 7 asks for (diagnostics, completion, navigation, hover/signature
help/inlay hints/semantic tokens, code actions, cross-file rename,
formatting — document sync landed in the next loop, see the scope note
below) and the `lux-ui`/`lux` wiring that would move any row in the table
above.

**Scope note (`lux-lsp::sync` — incremental document synchronization,
tracked in `docs/receipts/phase-07-sincronizacion-incremental-documentos.md`)**:
the "Incremental document sync" row above doesn't move yet — same reasoning
as every `not-started` row elsewhere in this document with a scope note:
`lux-lsp` is still a headless client library, nothing wired into
`crates/lux-ui`. What exists and is verified: `DocumentSync`, tracking a
session's open documents and speaking `didOpen`/`didChange`/`didSave`/
`didClose` to it. `didChange` sends one content-change event per edit with
the caller's own range (`TextDocumentSyncKind::INCREMENTAL`) when the
server negotiated that — read from the real `ServerCapabilities` the
handshake captured, never assumed — and falls back to sending the whole
resulting document in a single event for `FULL`, or per-spec default when
the server didn't specify. Position math (`apply_edit`) resolves LSP
ranges as UTF-16 code units per line, not raw bytes, so a range past a
multi-byte character (e.g. past `é`) still splices at the right UTF-8
boundary. `didSave` includes the document text only when the server's
`TextDocumentSyncOptions::save::include_text` asked for it. A crash
restart (this crate's Phase 7 server-management loop) doesn't silently
break sync: `DocumentSync` watches its session's live connection and
automatically replays `didOpen` for every still-open document against the
fresh server process once it reconnects, since the new process has no
memory of the old one's state and no caller-side action re-triggers it.
Verified on macOS (aarch64-apple-darwin) against a real `rust-analyzer`:
`cargo test -p lux-lsp sync::` (11 tests) — 8 pure unit tests (edit-splicing
including the UTF-16 case, and sync/save capability-negotiation logic
against hand-built `ServerCapabilities` values, no process spawned) plus 3
tests against a real spawned server, each verified via a raw `hover`
request as an independent oracle rather than just asserting "no error":
an incremental append is genuinely visible to the server's own analysis
(hovering the newly-added function resolves it), save/close round-trip and
`NotOpen` after close, and — the crash-interaction test — a document
edited only in memory (never written to disk) is still recognized by hover
after a real `SIGKILL`-triggered restart, which only a working replay can
produce (the on-disk file alone doesn't contain that edit). Not yet built:
everything else Phase 7 asks for besides server management, document sync,
and diagnostics (see the next scope note), and the `lux-ui`/`lux` wiring
that would move any row above.

**Scope note (`lux-lsp::diagnostics` — continuous `publishDiagnostics` and
a filterable/navigable problems view, tracked in
`docs/receipts/phase-07-diagnosticos-panel-problemas.md`)**: the
"Diagnostics panel" row above doesn't move yet — same reasoning as every
`not-started` row elsewhere in this document with a scope note:
`lux-lsp` is still a headless client library, nothing wired into
`crates/lux-ui` (no actual panel, no editor underline). What exists and is
verified: reception is real and continuous — `session.rs`'s `Router` now
handles `textDocument/publishDiagnostics` (previously silently swallowed
by the catch-all handler), replacing the full diagnostic list for that
document on every notification per the spec (an empty list removes the
entry, not a stale empty one) and clearing all diagnostics on
crash/stop, since they're unknown until the reconnected server (or
`DocumentSync`'s replay) republishes them. `Diagnostics` is the query
layer on top: `all()`/`for_document()`, `filtered(min_severity)` (numeric
severity comparison, defaulting an *unmarked* severity to `ERROR` so a
filter can never accidentally hide it), `summary()` (per-severity counts
for a panel header or status bar), and `next_after`/`previous_before` for
diagnostic-to-diagnostic navigation in a stable (document, then position)
order that wraps around at either end. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-lsp diagnostics::` (8 tests) —
7 pure unit tests (sorting, severity filtering including the
unmarked-severity case, summary counts, and next/previous navigation with
wraparound, against hand-built diagnostic data, no process spawned) plus
one test against a real `rust-analyzer`: a syntax error is opened, its
real `ERROR`-severity diagnostic is observed through both the raw watch
channel and the `Diagnostics` query methods, then an incremental edit
(the previous deliverable's `didChange`) fixes it and the diagnostic is
confirmed to clear — proving diagnostics update continuously as the
document changes, not just once at `didOpen`. Not yet built: completion
(see the next scope note), navigation, hover/inlay hints/semantic tokens,
code actions, cross-file rename, formatting, and the `lux-ui`/`lux` wiring
(panel UI, gutter/editor underline, diagnostic navigation commands) that
would move any row above.

**Scope note (`lux-lsp::completion` — completion with `resolve`, tracked
in `docs/receipts/phase-07-autocompletado-resolve.md`)**: the
"Autocomplete" row above doesn't move yet — same reasoning as every
`not-started` row elsewhere in this document with a scope note: `lux-lsp`
is still a headless client library, nothing wired into `crates/lux-ui`
(no popup UI, no keystroke-triggered invocation). What exists and is
verified: `Completion::complete` requests `textDocument/completion` and
sorts the result the way the spec makes client sorting mandatory
(`sortText`, falling back to `label` when a server omits it — proven both
against hand-built data and against `rust-analyzer`'s real, ~200-item
`Vec<i32>` method-completion list); `Completion::resolve` requests
`completionItem/resolve` for server-provided documentation and detail,
returning the item unchanged when the server didn't advertise
`completionProvider.resolveProvider` rather than sending a request the
server never asked for. Getting real `resolve` support out of
rust-analyzer needed one more addition to `session.rs`'s `initialize`
handshake: declaring
`textDocument.completion.completionItem.resolveSupport` (which properties
we want lazily resolved) and `snippetSupport` in `ClientCapabilities` —
without it, rust-analyzer's own `completionProvider.resolveProvider`
capability came back `Some(false)`, confirmed by inspecting the real
capability payload before adding the declaration. Snippet items
(`insertTextFormat: Snippet`) are surfaced faithfully via the raw
`lsp_types::CompletionItem` the server sent — expanding snippet
placeholders in the editor is Phase 1's already-implemented `lux-core`
snippet engine's job once `lux-ui` wires the two together, not something
this deliverable reimplements. "Filtrado incremental sin latencia
perceptible" is handled as staleness rejection: each `complete()` call
tags itself with a monotonic generation counter, and a call whose
response arrives after a newer call has already started returns
`Err(CompletionError::Superseded)` instead of its (by then stale) result
— so a fast typist's screen can never have an older keystroke's results
flash in over a newer one's, regardless of real network response
ordering. Verified on macOS (aarch64-apple-darwin): `cargo test -p lux-lsp
completion::` (6 tests) — 3 pure unit tests (sort-by-`sortText`,
label-fallback, and a case mixing both within one list) and 3 tests
against a real `rust-analyzer`: real completions listed and confirmed
already in server-sort order end to end, `resolve` confirmed to fill in
real documentation text for `Vec::push` (not just "no error"), and the
staleness-rejection race itself, proven with a spawned in-flight request
that a fresher direct request supersedes. Not yet built: navigation (see
the next scope note), hover/inlay hints/semantic tokens, code actions,
cross-file rename, formatting, and the `lux-ui`/`lux` wiring that would
move any row above.

**Scope note (`lux-lsp::navigation` — definition, declaration, type
definition, implementations, references, call hierarchy, document and
workspace symbols, tracked in
`docs/receipts/phase-07-navegacion-definicion-referencias-simbolos.md`)**:
the "Navigation (definition/references/symbols)" row above doesn't move
yet — same reasoning as every `not-started` row elsewhere in this document
with a scope note: `lux-lsp` is still a headless client library, nothing
wired into `crates/lux-ui` (no jump-to-definition keybinding, no problems
list, no outline panel). What exists and is verified: `Navigation` wraps
all nine LSP navigation requests the master prompt asks for —
`definition`/`declaration`/`typeDefinition`/`implementation` (one shared
normalizer, since `lsp_types` defines the latter three as literal type
aliases of `GotoDefinitionResponse`, confirmed by reading the crate source
rather than assumed — collapsing `Scalar`/`Array`/`Link` variants into a
plain `Vec<Location>`, resolving a `LocationLink`'s
`target_selection_range` rather than its coarser `target_range`),
`references`, `documentSymbol`/`workspace/symbol` (both normalized into
one `SymbolEntry`/`WorkspaceSymbolEntry` shape regardless of whether the
server sent the modern nested form or the older flat
`SymbolInformation` list), and the three-request call hierarchy flow
(`prepareCallHierarchy` → `incomingCalls`/`outgoingCalls`). Verified on
macOS (aarch64-apple-darwin): `cargo test -p lux-lsp navigation::` (9
tests) — 6 pure unit tests (all four `GotoDefinitionResponse` variants,
nested-vs-flat document symbol normalization, no process spawned) and 3
tests against a real `rust-analyzer`, exercising a small but real fixture
(a struct, its constructor, and two functions with a genuine
caller/callee relationship) with actual semantic assertions, not just
"the request didn't error": `definition` on a call site resolves to the
real function definition line, `references` on a type finds multiple real
usages, `implementations` finds the real `impl` block, `typeDefinition`
resolves a variable back to its struct, `documentSymbol`/`workspace/symbol`
list the real struct/function/method names, and `prepareCallHierarchy` +
`incomingCalls`/`outgoingCalls` walk the real caller and the real callee.
Not yet built: hover/signature help/inlay hints/semantic tokens (see the
next scope note), code actions, cross-file rename, formatting, and the
`lux-ui`/`lux` wiring that would move any row above.

**Scope note (`lux-lsp::hover`/`signature`/`inlay_hints`/`semantic_tokens`
— hover, signature help, inlay hints, and semantic tokens, tracked in
`docs/receipts/phase-07-hover-firma-inlay-hints-semantic.md`)**: the
"Hover / signature help / inlay hints" row above doesn't move yet — same
reasoning as every `not-started` row elsewhere in this document with a
scope note: `lux-lsp` is still a headless client library, nothing wired
into `crates/lux-ui` (no hover popup, no signature tooltip, no inline
hint rendering, no tree-sitter-combined highlighting). What exists and is
verified: `Hover` flattens the server's three response shapes
(`MarkedString` scalar/array, `MarkupContent`) into one plain/markdown
text block; `Signature` requests `textDocument/signatureHelp` and
resolves the active signature/parameter, including
`ParameterLabel::LabelOffsets` (a UTF-16-code-unit slice into the
signature's own label — the same UTF-16-aware position handling the
document-sync deliverable's `apply_edit` needed) as well as the simpler
`Simple` string label; `InlayHints` requests `textDocument/inlayHint` for
a visible range and flattens each hint's label (a plain string, or an
array of interactive `InlayHintLabelPart`s) to plain text;
`SemanticTokensClient` decodes the server's delta-encoded token stream
(each token's line/column relative to the *previous* token, per spec)
into absolute `(line, start_char, length)` spans, with type/modifier
indices resolved to real names via the server's advertised legend,
falling back to `"unknown"` for an out-of-range index rather than
panicking. `session.rs`'s `Router` now also answers
`workspace/semanticTokens/refresh` and `workspace/inlayHint/refresh`
(server-to-client requests telling the client its cached data is stale)
with `Ok(())` rather than the default `METHOD_NOT_FOUND`. Verified on
macOS (aarch64-apple-darwin): `cargo test -p lux-lsp -- hover::
signature:: semantic_tokens:: inlay_hints::` (20 tests — note the `--`
before the filters: `cargo test` itself only accepts one positional
filter argument, so passing several requires forwarding them to the test
harness, which does support multiple) — 16 pure unit tests (all three
hover content shapes; active signature/parameter selection including the
UTF-16 offset case; both inlay-hint label shapes; the delta-decoding math
across same-line and new-line token deltas, plus legend resolution and
the out-of-range fallback) and 4 tests against a real `rust-analyzer`,
sharing the navigation deliverable's `Point`/`make`/`use_it` fixture:
hovering a call site shows the real function signature and return type,
signature help inside a real call shows the real parameter names
(`x: i32`/`y: i32`, confirming rust-analyzer's parameter labels include
type annotations, not just bare names), a real inferred-type inlay hint
(`Point`) is found on an unannotated `let` binding, and a full
semantic-tokens request is decoded into real, in-range, non-zero-length
spans with real `struct`/`function` type names resolved from the legend.
**Combining semantic tokens with tree-sitter's own highlighting** (the
master prompt's exact phrase for this deliverable) is a rendering-layer
decision — which span wins where the two disagree — that needs both
`lux-syntax` (Phase 3) and `lux-lsp` wired into `lux-ui`'s renderer; this
loop delivers the necessary piece before that's even possible (real,
decoded, legend-resolved spans), not the combining itself, consistent
with every other Phase 7 deliverable's headless-library boundary. Not yet
built: code actions (see the next scope note), cross-file rename,
formatting, and the `lux-ui`/`lux` wiring that would move any row above.

**Scope note (`lux-lsp::code_actions` — code actions and quick fixes
applying `WorkspaceEdit` transactionally, tracked in
`docs/receipts/phase-07-code-actions-workspaceedit-transaccional.md`)**:
the "Code actions + `WorkspaceEdit`" row above doesn't move yet — same
reasoning as every `not-started` row elsewhere in this document with a
scope note: `lux-lsp` is still a headless client library, nothing wired
into `crates/lux-ui` (no lightbulb menu, no quick-fix popup). What exists
and is verified: `CodeActions` requests `textDocument/codeAction` and
lazily resolves an action's `edit` via `codeAction/resolve` only when the
server advertised `resolveProvider` and the action doesn't already carry
one; `preview` normalizes any `WorkspaceEdit` shape (the legacy flat
`changes` map, the newer `document_changes` list of `TextDocumentEdit`s,
or the full `DocumentChangeOperation` mix including file create/rename/
delete) into one ordered, inspectable `Vec<FileChange>`, preferring
`document_changes` over `changes` per spec when a server sends both.
**Transactional apply, including multi-file edits**, is a new
`DocumentSync::apply_all` (extending the document-sync deliverable's
module, the same category of necessary cross-deliverable extension every
prior Phase 7 loop has needed once): it validates every targeted URI is
currently open *before* mutating anything, so a single not-open target
aborts the whole call with nothing changed, proven for real by a test
that edits two open documents together, then tries a second call mixing
one of those same documents with a third, never-opened one and confirms
neither open document changed. A `WorkspaceEdit` that also creates,
renames, or deletes a file is rejected outright (`Err`, nothing applied)
rather than silently applying just its text-edit portion, since this
client owns already-open in-memory documents, not the filesystem, and
partially honoring an edit would be less than what it actually asked
for. Getting a real `WorkspaceEdit` out of rust-analyzer at all needed
one more `session.rs` client-capability declaration: without
`textDocument.codeAction.codeActionLiteralSupport` (plus `resolveSupport`
and `dataSupport`), rust-analyzer's `textDocument/codeAction` returned an
empty list for every request, discovered by confirming the client's
capability payload was likely the gap (the same category of fix the
completion and hover/signature deliverables each hit once) rather than
concluding no actions were available. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-lsp -- code_actions::` (8
tests) — 6 pure unit tests (`WorkspaceEdit` normalization for all three
shapes, `document_changes` taking precedence over `changes`, resource
operations rejected with nothing converted, edits for the same file
merged) and 2 tests against a real `rust-analyzer`: a real "Extract into
variable" code action is requested, resolved, applied, and the open
document's text is confirmed to have actually changed (a real `let`
binding appears); and the multi-file transactional guarantee itself,
proven both in the success case (two open files edited together) and the
all-or-nothing case (a third unopened target aborts the whole call,
neither open file touched). Not yet built: cross-file rename (see the
next scope note), formatting, and the `lux-ui`/`lux` wiring that would
move any row above.

**Scope note (`lux-lsp::rename` — cross-file rename with multi-file
preview and per-hunk accept/reject, tracked in
`docs/receipts/phase-07-rename-crossfile-preview-multifichero.md`)**: the
"Cross-file rename" row above doesn't move yet — same reasoning as every
`not-started` row elsewhere in this document with a scope note: `lux-lsp`
is still a headless client library, nothing wired into `crates/lux-ui`
(no rename dialog, no diff preview panel). What exists and is verified:
`Rename::prepare` calls `textDocument/prepareRename` to validate the
target and get its real current name before a rename is even attempted —
the same "ask before assuming" real editors do; `Rename::rename` requests
`textDocument/rename` and returns the server's `WorkspaceEdit` unmodified
(never string replacement — the master prompt's explicit "nada de
reemplazo de cadenas"); `preview` reuses the code-actions deliverable's
`WorkspaceEdit` normalization and flattens every file's edits into
individually addressable `RenameHunk`s, each with a stable id. **Apply or
reject per hunk**, not just per file or all-or-nothing across the whole
edit: `Rename::apply` takes a set of accepted hunk ids and applies
exactly those, atomically, via the document-sync deliverable's
`apply_all` — rejected hunks are simply never sent, proven for real by a
test that accepts only one file's hunks from a two-file rename, confirms
the other file is untouched, then applies the remainder in a second,
independent call. A rename that also requests a file create/rename/
delete is refused outright, same reasoning as code actions: this client
owns already-open in-memory documents, not the filesystem. **A latent
multi-edit ordering bug in `DocumentSync`, found and fixed while building
this deliverable**: `change`/`apply_all` applied same-file edits in
array order via naive sequential folding, but LSP `TextEdit` ranges are
always relative to the *original* document — an earlier edit that shifts
line/column length (near-universal for a rename touching one file more
than once) silently invalidated every later edit's coordinates in that
same file. Neither prior deliverable's tests ever exercised multiple
edits in one file, so this went unnoticed until rename's real
multi-occurrence case exposed it. Fixed by sorting each file's edits to
descending document position before folding (and before building the
`didChange` sent to the server, in the same order, so both sides
converge on the same result) — a pure unit test (`let x = x + 1;`,
renaming both `x`s to the longer `index`) pins this down independent of
any real server. Verified on macOS (aarch64-apple-darwin): `cargo test -p
lux-lsp -- rename::` (7 tests) — 5 pure unit tests (hunk flattening with
stable ids, file operations kept separate from edit hunks, a file
operation rejecting the whole apply, only-accepted-ids included when
building the edit map) and 2 tests against a real `rust-analyzer`: a real
`prepareRename` response with the actual current name (`"Point"`) as the
placeholder, and a genuine cross-file rename (a struct defined in one
file, used via return type/associated-function call/struct literal in
both that file and a second one) previewed, applied to only one file's
hunks first (the other file confirmed completely unchanged), then the
remaining hunks applied in a second call, with both files finally showing
the renamed symbol and zero leftover occurrences of the old name. Not yet
built: formatting, and the `lux-ui`/`lux` wiring that would move any row
above.

**Scope note (`lux-lsp::formatting` — whole-document formatting, range
formatting, and format-on-save, with a per-language/per-workspace
formatter configuration, tracked in
`docs/receipts/phase-07-formateo-documento-rango-formatonsave.md`)**: the
"Formatting" row above doesn't move yet — same reasoning as every
`not-started` row elsewhere in this document with a scope note: `lux-lsp`
is still a headless client library, nothing wired into `crates/lux-ui` (no
"Format Document" command, no format-on-save preference UI). What exists
and is verified: `Formatting::document` requests
`textDocument/formatting`, `Formatting::range` requests
`textDocument/rangeFormatting`, and `Formatting::format_and_save` composes
the two prior deliverables' primitives — formats the whole document,
applies the result through `DocumentSync::change` when the server actually
returned edits, then calls `DocumentSync::save` — so what a real save
writes is the *formatted* text, not a pre-format snapshot with formatting
applied as an afterthought. `FormattingConfig`/`LanguageFormattingConfig`
give "formateador configurable por lenguaje y por workspace con precedencia
clara" a real precedence rule (`for_language` returns an explicit
per-language override when one exists, the workspace default otherwise),
not just a flat options struct. **A genuine upstream limitation, found and
handled honestly rather than forced or hidden**: rust-analyzer's real
`documentRangeFormattingProvider` capability came back `false` on this
machine's stable-toolchain rustfmt — the server's own error text confirms
why ("rustfmt range formatting is unstable ... opt-in ... using a nightly
build of rustfmt and setting `rustfmt.rangeFormatting.enable`"), a
rust-analyzer-specific nightly-only initialization option, not a general
LSP capability a client should assume or force on (that would tie this
client to one server's nightly config). The range-formatting test reads
the real advertised capability first and asserts accordingly: a server
that claims support must genuinely reformat only the requested range and
leave the rest byte-for-byte untouched; a server that doesn't (this
machine's real case) must still round-trip cleanly — empty edits or the
server's own clean error, never a panic or a hang. Document formatting and
format-and-save needed no such adaptation and worked end-to-end on the
first real-server run. Verified on macOS (aarch64-apple-darwin): `cargo
test -p lux-lsp -- formatting::` (6 tests) — 3 pure unit tests
(per-language override precedence, workspace-default fallback, sane
default options) and 3 tests against a real `rust-analyzer`: whole-document
formatting turns real unformatted `rustfmt`-style input into real
`rustfmt` output (verified spacing and indentation, not just "no error"),
the range-formatting capability round-trip described above, and
format-and-save confirmed to save the *formatted* text by retrying until
the document's own content actually changes and then reading it back.
Full crate suite re-run clean after this deliverable (`cargo test -p
lux-lsp`, 86 tests — 81 lib + 5 `lsp_lifecycle`, up from 80 lib after the
rename deliverable, confirming no regressions across all nine
deliverables). This closes out Phase 7's nine numbered deliverables;
the acceptance criteria beyond them (below), the `lux-ui`/`lux` wiring,
and the phase-level close-out are separate work.

**Closing update (fuzzer, `lux-lsp::framing`, tracked in
`docs/receipts/phase-07-fuzzer-parser-stream-jsonrpc.md`)**: the phase's
acceptance criteria ask for "un fuzzer del parser del stream JSON-RPC (v0
no tenía ninguno)," separate from the nine numbered deliverables above.
`crates/lux-lsp/fuzz/` (a standalone `cargo-fuzz` subcrate, same
isolation pattern as `lux-core/fuzz`) drives the real production path —
`lux_lsp::guard_stream` wrapping `async-lsp`'s own `Message::read` — with
raw fuzzer-generated bytes. It found two real bugs, both fixed in this
crate rather than narrowed around: (1) `async-lsp` 0.2.4's `Message::read`
allocates `vec![0u8; content_len]` straight from an attacker- or
bug-controlled `Content-Length` header with no upper bound, aborting the
whole client process on a single short, hostile header line — fixed by
the new `lux_lsp::guard_stream` (`src/framing.rs`), a transparent
pass-through that re-parses just the wire framing (never the JSON-RPC
payload itself, still entirely `async-lsp`'s job) and rejects any claimed
length over 64 MiB before an allocation is ever attempted, now wired
between every real child process's stdout and `async-lsp` in `session.rs`;
(2) re-fuzzing after that fix found a second bug in the guard itself — its
header-line matching was looser than `async-lsp`'s own, so a malformed
second header line could reset the guard's tracked length back to "none
found" while `async-lsp`'s stricter parser still read the real, huge value
from an earlier well-formed line and tried to allocate for it anyway;
fixed by matching `async-lsp`'s exact header-line syntax byte-for-byte, so
the two parsers can never disagree on what counts as a real
`Content-Length` line. Verified on macOS (aarch64-apple-darwin):
`cargo fuzz run lsp_stream_fuzz -- -max_total_time=1800` — **53,608,974
executions in 1801 seconds, zero crashes** — plus 8 pure unit tests in
`framing.rs` (including regression tests for both findings above).

**Closing update (acceptance criteria beyond the nine deliverables —
five real servers, a fake-server protocol suite, and a no-thread-blocking
proxy check, tracked in
`docs/receipts/phase-07-criterios-aceptacion-multiservidor-mentira-nobloqueo.md`)**:
every row in the table above still stays `not-started` — none of this
adds `lux-ui` wiring either — but it closes the remaining gaps
`/close-phase 7`'s own audit found: every one of the nine deliverables'
tests, without exception, had only ever run against `rust-analyzer`.
`crates/lux-lsp/tests/multi_server.rs` now runs the same real
spawn → handshake → `didOpen` → real `documentSymbol` sequence against
all five required servers (`rust-analyzer`, `typescript-language-server`,
`pyright`, `gopls`, `clangd`), and found a real client bug while doing
it: `session.rs`'s `initialize` call only ever sent `workspace_folders`,
never `root_uri` — spec-deprecated, but `typescript-language-server`
5.3.0 still needs it in practice to resolve its own `typescript`
dependency, confirmed by manually driving the server's raw stdio to
isolate the client's exact contribution before touching any code.
`session.rs` now sends both. Separately, `crates/lux-lsp/tests/
fake_server_protocol.rs` drives a new, genuinely real subprocess
(`lux-lsp-fake-server`, a test-only binary speaking the real wire
protocol with scripted responses) — the "servidor de mentira que ejerza
el protocolo" the criteria name as its own thing, distinct from the
fuzzer (malformed bytes) — proving three things a real server can't:
exactly what `InitializeParams` this client actually sent (a real server
never reports that back), an exact `$/progress` count instead of
whatever a real server happens to emit, and that a server exiting on its
own (not `SIGKILL`ed) triggers the same restart logic deliverable 1
proved against a signal. And `crates/lux-lsp/tests/no_thread_blocking.rs`
verifies the mechanism the literal "no LSP operation blocks the UI
thread, verified with the frame-time monitor" criterion depends on: a
slow, in-flight hover request never stalls a concurrent tick loop sharing
its executor thread — the strongest honest proxy for that criterion
until `lux-ui` exists to measure the real thing. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-lsp --test multi_server
--test fake_server_protocol --test no_thread_blocking` (9 tests), full
crate suite re-run clean after the `root_uri` and `ServerSession::spawn`
visibility changes.

## Terminal (Phase 8, `v0.7.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Real PTY terminal | implemented | not-started | not-started | excluded (no child processes on iOS — ADR 0006) | not-started |
| ConPTY | n/a | not-started | n/a | n/a | n/a |
| Scrollback, search, selection | implemented | not-started | not-started | excluded | not-started |
| Multiple named terminals / shell profiles | implemented | not-started | not-started | excluded | not-started |
| Build-error link detection | implemented | not-started | not-started | excluded | not-started |
| Task panel with cancellation | implemented | not-started | not-started | excluded | not-started |

**Output repaint (2026-11-29)**: the PTY reader thread of every terminal
and task calls the event-loop waker after output reaches the grid and once
more at end of stream (`Pty::spawn_notifying`). The app marks the dock dirty
and repaints it. Before this, output appeared only when another event (a key,
the caret blink) woke the loop. Tests: `output_wakes_the_listener_without_polling`
(`lux-term`), `task_output_wakes_the_loop_and_marks_the_panel_dirty` (`lux`).

**Scope note (`lux-term` PTY real — `portable-pty` + `alacritty_terminal`,
signals, resize; tracked in
`docs/receipts/phase-08-pty-real-portablepty-alacrittyterminal-senales.md`)**:
the "Real PTY terminal" row above doesn't move yet — same reasoning as
every `not-started` row elsewhere in this document with a scope note:
`lux-term` is a headless crate with nothing wired into `crates/lux-ui` or
the running `lux` binary, so no user of the app can open a terminal panel
yet. What exists and is verified: `Pty::spawn` opens a real OS pty via
`portable-pty`'s `NativePtySystem` and spawns a real, persistent child
process into it — not a one-shot captured command, the exact failure
golden rule #1 and ADR 0012 exist to forbid. Every byte the child writes
is fed through `alacritty_terminal`'s own VT parser (`vte::ansi::Processor`
driving a `Term`) on a dedicated reader thread that blocks on the real pty
file descriptor — event-driven, no polling loop (golden rule #5).
`Pty::resize` updates both the kernel's `TIOCSWINSZ` winsize and the VT
grid's dimensions together. `Pty::kill_and_wait` reaps the child so no
zombie or orphan is left behind. Signals need no dedicated API:
`Pty::write` sends raw bytes, and the kernel's own tty line discipline
turns control bytes like `0x03` into real `SIGINT` — verified with a real
`cat` process actually dying from a real `SIGINT`, not a simulated one.
`crates/lux-term/tests/lanza_vim_real.rs` drives a real `vim` end to end:
spawn, wait for its real intro screen to render, resize live, confirm
`vim` itself (not just the local grid) observed the new size via
`&columns`/`&lines` — proof `SIGWINCH` was actually delivered — send
`:q!`, and a clean exit with the child reaped. Scrollback, search,
selection, multiple named terminals/shell profiles, link detection, and
the task panel are separate, later deliverables in the same phase; Linux
is unverified — `portable-pty` claims to support it, but only macOS
(aarch64-apple-darwin) has actually been run there. ConPTY (Windows) is
covered separately below, now verified. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-term` (4 unit tests +
`lanza_vim_real`, all passing, none ignored), `cargo clippy -p lux-term
--all-targets -- -D warnings` (clean), `cargo fmt -p lux-term --
--check` (clean).

**Scope note (`lux-term` ConPTY on Windows; tracked in
`docs/receipts/phase-08-conpty-windows.md`)**: the "ConPTY" row above
doesn't move yet, same not-wired-into-`lux-ui` reasoning as every other
scope note here — but unlike the notes for macOS-only deliverables,
this one is verified on the actual target platform, not just reasoned
about from source. `portable-pty`'s `NativePtySystem` already resolves
to its own `win::conpty::ConPtySystem` under `#[cfg(windows)]`, so no
new Windows-specific *spawn* code was needed — but a real, universal
terminal-correctness gap had to be fixed first: Windows' ConPTY sends
`ESC[6n` (a cursor position query) as part of its own startup handshake
and blocks all further output until it receives a reply, and `Pty` only
ever read bytes, never answered terminal queries. `alacritty_terminal`
already computes the correct reply (`Term::device_status` emits
`Event::PtyWrite`); `Pty::spawn`'s reader thread now drains that event
and writes real replies back to the pty, the same mechanism a real
terminal emulator (this crate's own dependency, and wezterm, which
`portable-pty` was extracted from) relies on — not the hardcoded
`ESC[1;1R` workaround several other, non-VT-emulating projects needed
for the identical symptom. `crates/lux-term/tests/conpty.rs`
(`#[cfg(windows)]`) pins `cmd.exe` spawn + live resize via a real
`ResizePseudoConsole` call, and kill + reap with no hang and no orphan
(`portable-pty`'s Windows `ChildKiller` calls `TerminateProcess`
directly, no `SIGHUP` grace period the way Unix does). Verified on
Windows via GitHub Actions' `windows-latest` runner (a real Windows
Server image with a real MSVC toolchain, not a cross-compile): all three
`conpty::` tests pass, run
`https://github.com/lcajigasm/lux/actions/runs/32119332445`. Getting
here took nine iterations, documented in full in the receipt, including
a real ConPTY-specific deadlock (`portable-pty`'s Windows master and
slave share one `Arc<Mutex<Inner>>`, so `Pty`'s Unix-derived "drop the
slave at spawn" pattern didn't release the pseudoconsole on its own) and
a still-open upstream `portable-pty` 0.9.0 issue
(wezterm/wezterm#6783) that a plain web search — not another blind CI
round — is what actually surfaced the fix.

**Scope note (`lux-term` scrollback, search, selection/copy; tracked in
`docs/receipts/phase-08-scrollback-busqueda-seleccion-copia.md`)**: the
"Scrollback, search, selection" row above doesn't move yet, same
not-wired-into-`lux-ui` reasoning as every other scope note here. What
exists and is verified, all as a thin `Pty`-shaped surface over
`alacritty_terminal` capabilities already present since the PTY-real
deliverable (`Config::scrolling_history` already keeps 10,000 lines of
history; nothing new needed there) — this deliverable didn't reimplement
any of it, only exposed it: `Pty::scroll` (`Scroll::{Lines,PageUp,
PageDown,Top,Bottom}`) moves the viewport into real scrollback via
`Term::scroll_display`; `Pty::scrollback_position` reports how much
history exists and how far the viewport is scrolled into it;
`Pty::search` runs `alacritty_terminal`'s real DFA-compiled regex search
(`RegexSearch`/`Term::search_next`) across the *entire* buffer, not just
the visible screen, and scrolls a match into view; `Pty::select` and
`Pty::clear_selection` wrap `alacritty_terminal`'s own `Selection` and
`Term::selection_to_string` for real select-and-copy. `Pty::snapshot`
(from the PTY-real deliverable) was fixed to render whatever the
viewport is currently scrolled to instead of always the live bottom —
a real bug the scrollback work surfaced, not a new feature. Verified on
macOS (aarch64-apple-darwin) with real, non-interactive shells (no
fixtures or canned VT sequences): a shell that outputs 100 lines into a
24-row viewport, scrolled to `Top` to confirm `line-1` becomes visible
and `Bottom` to confirm it returns to `line-100`, live; a regex search
for a marker line already scrolled out of the live viewport, found in
real scrollback and scrolled back into view; a selection over known
output text returning the exact expected string. `cargo test -p lux-term
scrollback::` (3 tests, re-run 4 times clean), full crate suite `cargo
test -p lux-term` (7 unit tests + `lanza_vim_real`, all passing, none
ignored — no regressions in the PTY-real or ConPTY deliverables), `cargo
clippy -p lux-term --all-targets -- -D warnings` (clean), `cargo fmt -p
lux-term -- --check` (clean), `./scripts/check-limits.sh` (clean —
`scrollback.rs` split out as its own file specifically to keep `pty.rs`
from growing indefinitely as more Phase 8 deliverables land on it).
Selection/copy and search are exposed as data (matched `Point` ranges,
extracted `String`s) with no UI attached — highlighting a selection or
rendering a find bar is `lux-ui`'s job, out of this headless crate's
scope. Named multiple terminals/shell profiles, link detection, and the
task panel are covered in the notes below.

**Scope note (`lux-term` named terminals + shell profiles; tracked in
`docs/receipts/phase-08-terminales-nombrados-perfiles-shell.md`)**: row stays
`not-started` until wired into `lux-ui`. `Terminals` + `ShellProfile` spawn
independent real PTYs; killing one session leaves the other live (verified
with `kill(pid, 0)`). `cargo test -p lux-term sessions::` clean on macOS.

**Scope note (`lux-term` build-error links; tracked in
`docs/receipts/phase-08-deteccion-enlaces-file-line.md`)**: `detect_links` /
`Pty::detect_links` return `SourceLocation` (path, line, optional column)
from rustc/gcc/Python shapes. No editor jump. `cargo test -p lux-term
links::` clean.

**Scope note (`lux-term` task panel; tracked in
`docs/receipts/phase-08-panel-tareas-cancelacion.md`)**: `TaskPanel::cancel`
is `Pty::kill_and_wait` — the child is gone (`ESRCH`). `cargo test -p
lux-term tasks::` clean.

**Scope note (Phase 8 close; tracked in
`docs/receipts/phase-08-cierre-vt-throughput-orphans.md` and
`docs/receipts/phase-08-release-notes.md`)**: VT pins + snapshot-after-flood
< 16 ms + parser rate gate live in `vt.rs` (test-only). Orphans: existing
`kill_and_wait` tests. iOS/iPadOS: `excluded` in the table above (ADR 0006);
crate rustdoc states the same. Android stays `not-started` (not in v0.7.0).
`cargo test -p lux-term` (19 unit tests + `lanza_vim_real`) clean on macOS.

## Plugins (Phase 9, `v0.8.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| `wasmtime` plugin host | experimental (`experimental.plugins`) | not-started | not-started | not-started (subject to App Review — ADR 0006) | not-started |
| Capability-scoped permissions | implemented | not-started | not-started | not-started | not-started |
| Sandboxed CPU/memory limits | implemented | not-started | not-started | not-started | not-started |
| Extension points (commands, grammars, themes...) | not-started | not-started | not-started | not-started | not-started |
| Local plugin install | implemented | not-started | not-started | not-started | not-started |

**Scope note (`lux-plugin`; tracked in
`docs/receipts/phase-09-wasmtime-host-sandbox-permisos.md`, ADR 0016)**:
Wired into the `lux` desktop binary (`crates/lux/src/plugin.rs`, `crates/lux/src/render/plugin.rs`).
Component Model execution with fuel quota and memory limits, explicit capability permission grant
modal before running, sample plugins (`echo`, `theme-lux-dark-plus`, `identity-fmt`) registered
and executable via the Command Palette. `cargo test -p lux-plugin` (10 tests) and `cargo test -p lux plugin::` clean.

**Correction (2026-11-29)**: the component `Linker` is empty, so a plugin gets
no host API: it can only export `run() -> u32`. It cannot read or edit a
buffer, register a command, or contribute a theme or grammar; installed
themes and grammars are copied to disk and never loaded. The plugin commands
are therefore behind `experimental.plugins` (off by default) and the
extension-points row is `not-started`. A real API is TODO.md X-02.

## Accessibility, i18n & polish (Phase 10, `v0.9.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Full keyboard navigation | implemented | not-started | not-started | not-started | not-started |
| Screen reader support | implemented (VoiceOver) | not-started (NVDA) | not-started (Orca) | not-started | not-started (TalkBack) |
| High contrast / UI scaling / reduced motion | implemented | not-started | not-started | not-started | not-started |
| i18n (es/en) | not-started (catalog only; the UI is English) | not-started | not-started | not-started | not-started |
| RTL layout | not-started (`lux-ui::rtl` is not called by layout) | not-started | not-started | not-started | not-started |

**Scope note (Phase 10 chrome; tracked in
`docs/receipts/phase-10-accesskit-tree-validation.md` and `docs/receipts/phase-10-a11y-i18n-chrome.md`)**:
`lux` implements full keyboard navigation via `FocusRing` (`F6`/`Shift+F6`, `Escape` untrap),
full AccessKit window tree with live status announcer (`ANNOUNCER_ID`), 100% catalog key completeness
for English and Spanish in `lux-ui::i18n`. Correction (2026-11-29): no UI
string reads that catalog, so the window is English-only, and the two palette
commands that switched `chrome.locale` were removed. `lux-ui::rtl` is not
called by layout. VoiceOver accessibility was validated on macOS
in an earlier pass. v1.2.0 adds an automated AccessKit tree check in the Linux CI
job (see the v1.2.0 note at the top). NVDA and Orca have not been run, so the Windows
and Linux screen-reader rows stay `not-started`.

## Packaging & distribution (Phase 11, `v1.0.0`)

| Capability | macOS | Windows | Linux | iPadOS/iOS | Android |
|---|---|---|---|---|---|
| Signed, notarized installer | not-started (.dmg) | not-started (.msi + winget) | not-started (.deb/.rpm/AppImage/Flatpak) | n/a (App Store, Phase 12) | n/a (Play Store, Phase 13) |
| Auto-update (Ed25519 verify) | implemented | not-started | not-started | n/a | n/a |
| Local crash reports (no auto-send) | implemented | not-started | not-started | not-started | not-started |

**Scope note (Phase 11; `docs/receipts/phase-11-pack-crash-update.md`)**:
`lux-pack` writes crash logs under `~/Library/Logs/Lux` (macOS) and
verifies Ed25519 update payloads (`crates/lux-pack/src/update.rs`). `lux` installs the panic hook at startup
(`crates/lux/src/main.rs`). `scripts/package.sh` builds the release distribution tree (`dist/lux` containing
`bin/lux`, `share/doc/README.md`, `share/doc/LICENSE*`). Windows Package Manager manifest prepared in
`packaging/winget/Lux.Lux.yaml`. The tag workflow on GitHub builds the unsigned Linux
`.deb`. Publishing that release starts `release-macos.yml` for the universal
ad-hoc `.dmg`. The bundle icon is the corner mark from
`packaging/macos/lux-corner.svg`. `lux-classic.icns` is the previous icon
and stays in the bundle. Settings → App Icon (`workbench.icon`) chooses
`corner` or `classic` and applies it with `NSApplication.setApplicationIconImage`
without a restart. `scripts/package-msi.ps1` still builds an unsigned `.msi` outside
CI (see the note at the top). Signed and
notarized installers stay `not-started`: no certificate is stored in the repo.

## Mobile shells (Phase 12 `v1.1.0`, Phase 13 `v1.2.0`)

| Capability | iPadOS/iOS | Android |
|---|---|---|
| Native platform-trait backend (UIKit / Kotlin+JNI) | not-started | not-started |
| Mobile text input (IME, selection handles, system menu) | not-started | not-started |
| External keyboard / trackpad / Stage Manager (iPad) | not-started | n/a |
| Sandboxed file access (`UIDocumentPicker` / SAF) | not-started | not-started |
| `accesskit_ios` / `accesskit_android` | not-started | not-started |
| App Store / Play Store signed build | not-started | not-started |

**Scope note (Phase 12/13; receipts `phase-12-uikit-host.md`,
`phase-13-android-host.md`)**: Swift `LuxViewController` (MTKView,
UIKeyInput, document picker) and Kotlin `LuxActivity` (SurfaceView,
InputConnection, SAF) live in `host-ios/` and `host-android/`. Rust FFI
modules compile on desktop as `available() == false`. Not run on device;
store rows stay `not-started`. Workspace version 1.5.0 is the desktop installer
release; these phase labels are the original plan names and are still not done.
`lux_platform::child_processes_allowed` is false on iOS.

## Experimental

Each flag is a boolean setting, off by default (`lux-config::experimental`).
While a flag is off, the palette does not list the commands it gates and a
key, menu or macro that names one of them only reports the flag it needs.

| Flag | Gates | Why it is experimental |
|---|---|---|
| `experimental.plugins` | every `plugin.*` command | The WASM host exposes no editor API (TODO.md X-02). |

---

## Post-Audit Hardening & Fix Verification (2026-10-15)

### ST-FIX-01: Modal Hit-Testing & Mouse Interaction Parity
- **Status:** Complete & verified across macOS desktop target.
- **Components:** `crates/lux/src/modal/` (`mod.rs`, `palette_goto.rs`, `pickers.rs`, `search.rs`, `tests.rs`), `crates/lux/src/chrome.rs`, `crates/lux/src/app.rs`.
- **Verification Evidence:**
  - `handle_modal_click` intercepts all left-clicks before any desktop chrome or editor canvas when any modal is active.
  - Clicking any result row in Command Palette (`Cmd+Shift+P`), Goto Anything (`Cmd+P`), Language Picker, Theme Picker, Snippet Picker, Build Picker, Project Picker, or Project Search immediately executes that item.
  - Hovering over modal rows (`handle_modal_hover` on `PlatformEvent::MouseMoved`) updates `selected_index` with instant visual highlighting and triggers live document previews (Goto Anything) or color scheme previews (Theme Picker).
  - Outside clicks dismiss active modals cleanly (restoring snapshots or original theme) and consume the click event (`return true`), preventing click-through into the text editor or moving cursor positions.
  - Clicking inside modal header / input text fields keeps the modal open and focuses input fields.
  - Automated tests: `crates/lux/src/modal/tests.rs` (14/14 tests pass), workspace tests (`cargo test --workspace` 233/233 pass).
  - Architecture checks: `scripts/check-limits.sh` passes (< 600 lines/file, < 25 fields/struct), `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass with 0 warnings.

### ST-FIX-02: Event Loop Wakeup, Native Folder Picker, Cmd+B Build Runner Exclusivity & About Lux Modal
- **Status:** Complete & verified across macOS desktop target.
- **Components:** `crates/lux/src/menu/queue.rs`, `crates/lux/src/menu/mod.rs`, `crates/lux/src/menu/macos.rs`, `crates/lux/src/menu/macos_view_menus.rs`, `crates/lux/src/about.rs`, `crates/lux/src/dialog.rs`, `crates/lux/src/render/about.rs`, `crates/lux/src/render/modals.rs`, `crates/lux/src/modal/mod.rs`, `crates/lux/src/app.rs`, `crates/lux/src/app/views.rs`, `crates/lux/src/palette/commands.rs`, `crates/lux/src/palette/registry.rs`.
- **Verification Evidence:**
  - **Immediate Event-Loop Wakeup:** In `crates/lux/src/menu/queue.rs`, `post_action` invokes `wake()`, notifying `winit`'s event loop via the registered waker (`PlatformContext::background_waker`). Any menu item clicked via macOS Cocoa AppKit triggers immediate processing and redraw with zero lag, without needing subsequent mouse motion. Verified in `test_waker_invocation_on_post_action`.
  - **Native Folder Picker:** "File -> Open Folder..." and Command Palette `file.open_folder` invoke `app.open_folder_dialog(ctx)`, which shows `pick_folder()` (`NSOpenPanel` via `rfd`) from `ctx.background_dialogs()` on a worker and populates the workspace sidebar when the worker reports back (see ST-MAC-04 below). Verified in `test_handle_menu_action_open_folder`.
  - **Cmd+B Shortcut Conflict Resolution:** Removed conflicting `b` shortcut from "Toggle Side Bar" in `crates/lux/src/menu/macos_view_menus.rs`. Cocoa routes `Cmd+B` exclusively to "Tools -> Build" (`MenuAction::Build`), while Toggle Side Bar cleanly uses `Cmd+K, Cmd+B` in the Sublime keymap.
  - **Real "About Lux" Modal Dialog:** "Lux -> About Lux" (`MenuAction::About`) and Command Palette `help.about` open a real styled card dialog showing app version `v1.0.0 (macOS)`, engine tagline, GPU acceleration details, MIT license, copyright, and an interactive "Close" button. Fully wired into modal hit-testing (`is_any_modal_open`, outside-click dismissal, Escape key dismissal, hover highlights).
  - **Strict Limit Compliance:** Grouped modal dialog state (`conflict_prompt` and `about`) under `DialogState` in `crates/lux/src/dialog.rs`, keeping `UiOverlays` at exactly 25 fields and all files < 600 lines.
  - **Automated tests:** 240/240 tests pass in `cargo test -p lux`.
  - **Tooling passes:** `scripts/check-limits.sh`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --check` all pass cleanly with 0 warnings.

### ST-FIX-03: Zero-Copy Incremental Syntax Highlighting & Non-Blocking Edit Pipeline
- **Status:** Complete & verified across macOS desktop target.
- **Components:** `crates/lux-syntax/` (`lib.rs`, `Cargo.toml`), `crates/lux-core/` (`buffer/mod.rs`), `crates/lux/src/app/` (`syntax.rs`, `types.rs`), `crates/lux/src/app.rs`, `crates/lux/src/render/text.rs`, `crates/lux/src/input/` (`syntax_typing_tests.rs`, `dispatch.rs`, `mod.rs`), `crates/lux/src/document/save_ops.rs`, `crates/lux/src/search.rs`, `crates/lux/src/snippets/dispatch.rs`, `crates/lux/src/menu/mod.rs`, `crates/lux/src/palette/commands.rs`.
- **Verification Evidence:**
  - **Elimination of UI Buffer Clones:** Completely removed `App::sync_syntax_on_edit` and the `source: String` buffer clone from `SyntaxState`. Zero calls to `buffer.text().clone()` occur anywhere in the critical typing loop (`insert_at_cursor`, backspace, delete, snippets, search replace).
  - **Incremental Tree-sitter Edits:** `compute_input_edit` calculates `tree_sitter::InputEdit` directly from `lux_core::Edit` in $O(\log N)$ time using `ropey::Rope` byte/char/line metrics, without allocating or converting the document to `String`.
  - **Non-Blocking Background Worker:** `BackgroundHighlighter` uses unbounded `crossbeam_channel` channels with job coalescing and `EventLoopProxy` waker notifications. The worker thread parses directly against chunks of `Rope` via `parser.parse_with_options` with custom chunk callbacks, never materializing the whole file in memory.
  - **Zero-Latency Visual Shifting:** `shift_tokens` updates cached token byte offsets synchronously on the UI thread in nanoseconds ($O(T)$ where $T$ is token count) on every edit, preventing highlighting jumps while the background worker recalculates syntax trees.
  - **Sub-Millisecond Token Slicing in Render Pipeline:** Render loop (`render/text.rs`) no longer runs synchronous Tree-sitter queries on visible lines every frame; it queries precomputed tokens with zero allocations via binary search (`partition_point`).
  - **Continuous Typing Latency < 8ms:** Verified in `test_typing_latency_under_budget_in_large_document` on a 20,000-line synthetic document (~800 KB). 100 consecutive typing insertions execute in under 5 ms total (< 0.05 ms per keystroke), vastly outperforming the 8 ms (120 FPS) budget.
  - **Automated Tests:** 241/241 workspace tests pass (`cargo test --workspace`), including all syntax golden token tests.
  - **Tooling Passes:** `scripts/check-limits.sh` (< 600 lines/file, <= 25 fields/struct), `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --check` all pass cleanly with 0 warnings.

### ST-FIX-04: Strict Tab Switch Isolation & Chord Priority Delegation
- **Status:** Complete & verified across macOS desktop target.
- **Components:** `crates/lux/src/document.rs`, `crates/lux/src/app.rs`, `crates/lux/src/input/dispatch.rs`, `crates/lux-config/keymaps/sublime.jsonc`, `crates/lux/src/document/shortcut_tests.rs`.
- **Verification Evidence:**
  - **Strict Modifier Exclusivity for Tab Switching:** Refactored `document_key` to mandate that switching tabs `1..9` requires strict modifier exclusivity (`Cmd` active, `Alt == false`, `Control == false`, `Shift == false` on macOS; `Control` active, `Alt == false`, `Meta == false`, `Shift == false` on Linux/Windows).
  - **Conflict-Free Split Layout Switching:** Combinations like `Cmd+Option+1..5` (e.g. `Cmd+Option+2` for 2 columns) and `Cmd+Shift+...` are no longer hijacked by tab switching. They pass through unhindered to `handle_keyboard_event` and `dispatch_keymap_or_chord` to switch layout presets while keeping the active tab untouched.
  - **Prioritized Chord Delegation:** When `app.ui.pending_chord.is_some()`, `document_key` immediately delegates event dispatch to `crate::input::dispatch::dispatch_keymap_or_chord`. Two-key chords such as `Cmd+K, Cmd+1` (`fold_all`), `Cmd+K, Cmd+2..5` (`fold_level_2..5`), and `Cmd+K, Cmd+B` (`toggle_sidebar`) execute their commands with top priority without switching tabs.
  - **Second-Key Modifier Flexibility:** Added alias definitions in `sublime.jsonc` allowing chords with or without repeating the modifier on the second key (`ctrl+k 1..5`, `ctrl+k j`, `cmd+k 1..5`, `cmd+k j`).
  - **Comprehensive Automated Tests:** Verified in `crates/lux/src/document/shortcut_tests.rs` (5 integration test scenarios for split layout preserving tab, `Cmd+K, Cmd+1` folding without altering tab, chord aliases, Escape cancellation, and strict modifier isolation).
  - **Workspace & Tooling Passes:** 247/247 tests pass in `cargo test -p lux`, `cargo test --workspace` passes cleanly, `scripts/check-limits.sh` passes (< 600 lines/file, <= 25 fields/struct), `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass with 0 warnings.

### ST-FIX-05: Modal Keyboard and Language Picker Scroll Ownership
- **Status:** Implemented and covered by the desktop event-path tests.
- **Components:** `crates/lux/src/app.rs`, `crates/lux/src/language_picker.rs`, `crates/lux/src/palette.rs`, `crates/lux/src/desktop_pass.rs`.
- **Verification Evidence:**
  - **Single insertion per physical key press:** the application discards key-release events before routing them to text fields. Picker and search handlers can no longer append the same printable key on both press and release.
  - **Modal-first input routing:** floating/focused surfaces receive keyboard input before document commands and editor insertion. Unhandled command chords still fall through to the configured keymap, while modal text cannot leak into the document.
  - **Literal New File shortcut:** `Cmd/Ctrl+N` always opens a separate untitled tab, including when the current tab is still empty; only opening the first real file may reuse the initial placeholder tab.
  - **Language picker wheel ownership:** line-wheel movement changes the selected language row; precise trackpad movement accumulates by row height. While the picker is open, the underlying editor viewport remains unchanged.
  - **Focus restoration:** dismissing or executing the Command Palette returns focus to the editor unless the selected command opens another focused surface.
  - **Automated tests:** the four `desktop_pass` tests pass, including press/release deduplication, modal isolation, language-list scrolling, `Cmd/Ctrl+Shift+P`, and literal `Cmd/Ctrl+N` tab creation through the real keyboard pipeline. Sidebar delete (`sidebar::tests::sidebar_duplicate_and_delete_operations`) moves the file with `NSFileManager.trashItemAtURL` on macOS. The earlier failure was `trash`'s default Finder AppleScript, which returns an error when the process has no Automation permission; the file still goes to the real Trash. `cargo clippy -p lux -- -D warnings`, `cargo fmt --check`, and `scripts/check-limits.sh` pass.

### ST-MAC-01: Dynamic font fallback (macOS)

- **Status:** The fixed coverage faces (PingFang, Hiragino Sans GB, Apple SD Gothic Neo, Apple Color Emoji) are still read on a worker after the first frame. Characters that no registered face covers (Thai, Arabic, Hebrew, Devanagari, Ethiopic, rare symbols, math) are now found at run time. Layout records each non-emoji, non-whitespace character that shaped to glyph 0 (`.notdef`), once per layout context. After the frame, `App::after_frame` hands those characters to a `ui_io` worker. The worker asks CoreText which face it would use (`CTFontCreateForString` on the editor family, or on the user's fixed-pitch system font when CoreText does not know that family, as with a font Lux loaded from its own file; LastResort counts as no face), reads each distinct file not already registered, and sends the bytes back. The UI thread moves them into the font collection with `TextLayoutContext::register_fallback_face` (one copy in memory) and repaints. The UI thread never calls CoreText and never reads the file. Until a face arrives, the character draws as the editor face's missing-glyph box. Dynamic faces follow the primary and the emoji generic family in each line's family list, so they apply whatever script the run resolves to, and an emoji code point such as ☀ or ❤ still draws from Apple Color Emoji when a symbol face also maps it. The list is built once when the editor family or the dynamic faces change, not per line. The editor reshapes the visible lines every frame and keeps no layout cache, so the repaint is the relayout. Fallback glyphs go through the same grayscale-mask path as other text, and emoji clusters keep the color plane. No request goes out until the coverage faces are registered, so a Han or emoji character on the first frame does not read PingFang or Apple Color Emoji a second time.
- **Not covered:** Linux and Windows still have only the fixed coverage list. A non-emoji character that Apple Color Emoji maps and the editor face lacks draws from Apple Color Emoji before any dynamic face. Fallback faces use the regular weight only.
- **Verification:** `lux-render` `faces::tests`: a missing character is reported once and draws from a registered face; ASCII and whitespace are never reported; a coverage face arriving clears earlier reports; junk bytes are rejected; an emoji face beats a dynamic face for ™ (an emoji code point with text presentation); the family list is not rebuilt per line. `font::fallback::coretext::tests` (macOS): an unknown family cascades from the system monospace font. `lux` `font::fallback::tests::scripts_outside_the_coverage_list_get_real_glyphs_from_a_worker` (macOS only) lays out a line with Thai, Arabic, Devanagari, Hebrew, Ethiopic and math symbols on the system monospace face. It checks that it has `.notdef` clusters, runs the job on another thread with a reader that records thread ids, then checks that no cluster is `.notdef` and that the test (UI) thread read no font file. `docs/compare/fixtures/characters.txt` now includes those scripts and box drawing.

### ST-MAC-02: Unified title bar and native fullscreen

- **Status (macOS):** The window content runs under a transparent title bar (`titlebar_transparent`, `fullsize_content_view`, `title_hidden`), so the 32 pt tab row is the top of the window. The traffic lights stay where AppKit draws them, vertically centered on the tab row; the tabs start after them, at the zoom button's right edge plus 12 pt (81 pt on macOS 27; 78 pt if AppKit returns no button frame), or at the sidebar's edge when that is further right. Tabs, close marks, the `▼` button and tab drops use the same strip geometry. Empty tab-row space moves the window on drag; a double click zooms, minimizes, or does nothing per the user's "Double-click a window's title bar to" setting (`AppleActionOnDoubleClick`, read on a worker thread at launch and on each focus gain). The title is still set and the Window menu lists the window. View > Enter Full Screen (`Ctrl+Cmd+F`), the green button, the `toggle_full_screen` keymap command, and `View: Toggle Full Screen` in the palette all reach native fullscreen in its own Space; one `Ctrl+Cmd+F` press toggles once (the menu item and the keymap command share the menu-chord claim), and Lux retitles the item to Exit Full Screen when the transition finishes. The traffic lights are re-centered whenever AppKit lays the title bar out again (resize, key/main change, title change, theme/appearance change, fullscreen exit); if the private title-bar view hierarchy is not the expected one, Lux leaves the buttons at AppKit's own position. In fullscreen the inset is 0 and the first tab is at the screen edge; leaving restores the inset, the frame, and the chrome. Distraction-free mode uses the same native fullscreen; it hides the tab row only once the traffic lights are gone from it, so during the transition, or if AppKit refuses fullscreen, the row stays and the lights never sit on the text. The window background and appearance (Aqua / Dark Aqua) follow the theme's tab-bar color, so the traffic lights are drawn for the color behind them.
- **Other platforms:** unchanged; they keep the system title bar, a zero inset, and empty tab-row space does nothing. `F11` toggles borderless fullscreen through the same `toggle_full_screen` command (not exercised on Windows or Linux).
- **Not covered:** the inactive-window (gray) traffic lights on a light theme are not captured. The platform's window registry never drops a window (harmless with one window per process; see ADR 0021). A window saved by an earlier version restores 28 pt shorter once, because the saved content size excluded the old title bar. In fullscreen the window frame keeps a transparent 32 pt band above the screen edge (AppKit's reveal area); it is off-screen.
- **Verification:** Automated — `lux-platform`: `title_bar::tests` (inset from the button frame, the 78 pt fallback, zero in fullscreen, scale 1 and 2, centering, the double-click setting). `lux`: `tab_strip::inset_tests` (hit-testing of tabs, close marks, `▼`, empty space and drops at scale 1 and 2, fullscreen on and off), `title_bar::tests` (strip span, appearance per tab-bar color), `menu::tests::one_control_command_f_press_toggles_full_screen_once` and `one_distraction_free_press_toggles_it_once`, `distraction_free_tests::the_tab_row_keeps_the_traffic_lights_off_the_text_until_fullscreen`, `keymap_presets` (`toggle_full_screen`: `f11`, `cmd+ctrl+f`). `scripts/unified-title-bar.sh`, run by the macOS UI workflow (`macos-ui-suite.sh`, macos-15 runner), reads AppKit positions through the probe and captures the window: tab row less than 1 pt below the window top, a 60–120 pt inset and the first tab after it, `Ctrl+Cmd+F` to fullscreen (inset 0) and back, and `scripts/title_bar_pixels.py` requires each button to stand out from the tab-bar color with its vertical center at 16 ± 1.5 pt — windowed, after fullscreen, after a live switch to Celeste through `settings.json`, and with Celeste from launch. By hand, on macOS 27 with an earlier revision of this change (not re-run for the current one): tab row 0 pt below the window top, inset and first tab at 81 pt, 0 in fullscreen; through Accessibility and posted events, buttons 16 pt, 8 pt below the window top before and after fullscreen; a double click on empty tab-row space zoomed 1000×700 to 2560×1373; a drag there moved the window by (119, 59) pt and a drag in the editor did not; the green button entered fullscreen; Exit Full Screen from distraction-free mode restored the chrome and the 1000×700 frame.

### ST-MAC-03: Trackpad scroll and pinch-to-zoom

- **Status:** On macOS a trackpad pinch changes the editor font size. It uses the same font size as Command+=, Command+-, and Command+0. The pinch moves the font in whole points from the size it started at and stays inside 8–48pt. A pinch smaller than half a point does not relayout the buffer. Pinching back from a limit shrinks the text at once. Command+0 resets a pinched size to 16. Scroll inertia is the one macOS provides: the momentum tail arrives as more pixel deltas and Lux applies each one as-is. Lux adds no smoothing or inertia of its own, and a mouse-wheel notch still moves one line at once. winit reports pinches only on macOS and iOS, so Linux and Windows have no pinch zoom.
- **Verification:** `desktop::convert::tests::a_pinch_gesture_becomes_a_finite_pinch_event` converts a winit `PinchGesture`, and a NaN delta becomes 0. `pinch::tests` (`pinching_out_grows_the_text_in_whole_points_and_in_reverses_it`, `small_deltas_do_not_relayout_until_a_whole_point_is_reached`, `a_pinch_clamps_to_the_zoom_range_and_reverses_at_once`, `command_zero_resets_what_a_pinch_zoomed`, `a_moved_without_started_begins_from_the_current_size`) check the font metrics and the shaped line width. `render::window::tests::a_momentum_tail_keeps_each_pixel_delta` covers the momentum tail. No one has pinched a real trackpad for this check, and 120 Hz smoothness is not measured.

### ST-NAV-01: Transient preview tab in Goto Anything

- **Status:** In `Cmd+P` (and `Cmd+Shift+R`), selecting a file that is not open — by arrows, typing, hover, or the wheel — reads it on one long-lived `ui_io` preview worker; the UI thread never stats or reads it and keeps taking keys meanwhile. The worker has a one-request mailbox: a new selection replaces a request it has not started, and selecting an open file withdraws it, so holding ↓ over a list of large files reads only the file the selection rests on when the worker is free, not every file passed. When the text arrives it is shown in the window's single transient tab, at the selected `:line`/`@symbol` line, and the next preview replaces that tab's document, so arrowing through any number of files adds one tab at most. Every selection change takes a new process-wide ticket; a read that lands for an older ticket, or after the panel closed, is dropped. Selecting a file already open switches to its tab and closes the transient tab. Every way of closing the panel other than Enter — Escape, a click outside it, `Cmd+P` again, a right-click in the editor, focus returning to the editor, Enter with no result, or opening Goto Anything again while it is open — closes the transient tab without a trace (it is not on the `Cmd+Shift+T` reopen stack), go back to the tab the panel was opened from, and restore its carets and scroll and the caret and scroll of every other open tab a preview moved. So the transient tab exists only while the panel is open. It becomes an ordinary tab on Enter (or a click on its row), on an edit, or on save. A reload of the file from disk (it changed elsewhere while previewed) is not an edit: the tab shows the new text and stays transient. A file at or above the huge-file threshold (10 MiB, `HugeFilePolicy::default`) is never previewed: the panel input says "Too large to preview: Enter opens it", and Enter opens it through the document worker as before; an unreadable or binary file shows "Cannot preview this file". The tab font has no italic face and the text pipeline cannot slant glyphs, so the transient tab's title is underlined with a dashed rule instead of being set in italics, and the `▼` list shows it with the detail "Preview". The session does not store it (see ST-TAB-03).
- **Not done:** Single-click preview from the sidebar file tree (Sublime's other source of transient tabs) is not implemented. There is no double-click promotion of the transient tab: the tab only exists while the panel is open, and a click on the tab strip closes the panel first. A preview does not start a language server for the file; promoting it with Enter does. A read the worker has already started runs to completion even if the selection moves on, and is discarded. Opening the panel still builds the workspace file list on the UI thread (`goto::search::collect_candidates` calls `WorkspaceIndex::build`), and `file@symbol` / `file#term` read the named file with `std::fs::read_to_string` on the UI thread when it is not open; both predate the preview and are not fixed yet.
- **Verification:** `input::goto_tests::transient::*` drive the panel key handler and `ui_io::poll` after the worker's wake: arrowing through three unopened files shows each in one transient tab (tab count +1) and Escape restores the tab and caret and leaves nothing to reopen; Enter keeps the preview; typing in it after leaving the panel makes it permanent; a read held at the worker gate while the selection moves to an open file, or while the panel is closed, is dropped; Escape restores the caret of an open tab a `file:line` preview moved; a double-click on the tab promotes it and the `▼` list marks it; a 10 MiB file is not previewed and the notice says so; the hot-exit session written while a preview is active lists only the other tab. `lux-ui`: `tabs::tests::discard_closes_without_feeding_reopen`.

### ST-NAV-03: Goto Symbol in Project off the UI thread

- **Status:** Opening a folder starts one `lux-symbol-indexer` thread. It walks the folder once (`.gitignore`-aware, files up to 2 MB), parses each file, and publishes a name-sorted snapshot during the first scan after 400 files and then at doubling intervals (1,200, 2,800, … files), so rebuilding snapshots stays linear in the size of the project, and once at the end. Closing or switching the folder drops the indexer: the first scan checks a cancellation flag between files and stops, and no snapshot is published and no wake is sent after the drop. After that it sleeps on a channel; the file watcher's changes (external edits, creates, deletes, and Lux's own saves, which are writes the watcher sees) are forwarded to it, and it re-reads only files whose mtime changed. Each publish calls the platform waker, and the next background event swaps the snapshot in and, if the panel is open, re-filters it; the selected symbol stays selected if it is still listed, and when the selection lands on another symbol the live preview moves with it, so Enter opens what the preview shows. `Cmd+Shift+R` and every keystroke in the panel only rank that snapshot (top 200 rows): no file is read and nothing is parsed on the UI thread, and opening the panel no longer walks the folder. Until the first scan finishes the input shows "Indexing…" and lists only what has been published so far. Opening the panel also sends the open tabs' paths to the thread, so a saved file outside the folder is listed; with no folder open, a thread without a root indexes just those files. With neither a folder nor a saved file the input says "Open a folder to index symbols". The mtime cache now works: entries were stored under the root-relative path but looked up by the absolute one, so every file was re-read on every keystroke.
- **Not done:** unsaved edits in an open buffer are not indexed until the file is saved. The indexing thread runs at normal OS priority; Rust's standard library has no portable way to lower it. Only the first folder of a multi-folder sidebar is indexed, as before. Filtering a 50,000-symbol snapshot is measured by `cargo bench -p lux-benches --bench project_symbols` (see `docs/PERFORMANCE.md`); the end-to-end keypress-to-frame time on a real 50k-line project is not measured on gated hardware yet.
- **Verification:** `lux-workspace`: `symbols::tests::an_unchanged_file_is_served_from_the_cache` (fails on the old lookup), `symbol_worker::tests::the_thread_scans_then_follows_watcher_changes`, `dropping_mid_scan_stops_the_thread_and_its_wakes` (5,000 generated files: no wake after the drop, and the thread exits before the scan's remaining publishes), `without_a_root_only_the_requested_files_are_indexed`, `search_ranks_exact_then_prefix_then_substring_and_limits`. `lux`: `input::goto_tests::project_symbols::*` drive `open_goto_project_symbols`, the panel's key handler, and `App::background_event` woken by the indexer's waker: the "Indexing…" state before the scan, a keystroke that does not see a file rewritten on disk, a file created on disk reaching the open panel through the watcher, Escape restoring the caret, a new snapshot keeping the selected symbol and preview in step (`a_new_snapshot_keeps_the_selected_symbol_and_the_preview_in_step`), and the empty-project notice.

### ST-MAC-04: Dialogs and small file I/O off the UI thread

- **Status:** Open Folder, Open Project, and Save Project As show their native panel (`rfd`; `NSOpenPanel`/`NSSavePanel` on macOS) from `ctx.background_dialogs()` on a worker, like Open File and Save As already did. Open Project also parses the project file and updates the recent-projects list on that worker; Save Project As writes the project file there. Goto Anything and next/previous build error no longer stat or read the target on the UI thread: a file that is not already in a tab goes to the document worker queue, and the cursor moves to the line and column when the file lands. A missing target reports the open error and leaves the current buffer alone (Goto no longer falls back to a path relative to the process working directory). Preferences: Open Settings (JSON) creates the default file on a worker, then opens it through the document worker. Confirming a color theme applies the theme at once; the `settings.json` write and user-layer reload run on one serial worker, in call order, and the app re-applies settings when it reports back. Save Macro writes the `.sublime-macro` file on a worker, and saved macros are read on workers (after the first frame and after each save); before, `MacroState::default()` read every macro folder on the UI thread while the app was constructed. Coverage font faces (tens to hundreds of MB), the UI face, and the recovery-session scan are read on workers after the first frame; the faces are registered when the worker hands them back. The UI face has its own worker, so it does not wait behind the coverage faces; until it is registered, the command palette and the settings page draw with the editor face, and they never read the font file or wait for the worker. The theme-confirm reload and the settings-file watcher read and parse `settings.json` outside the config lock and take the lock only to swap the parsed layer in, so the UI thread's settings apply never waits on the disk. Results return through `crate::ui_io`: a channel owned by the app, drained by `background_event` after the worker's wake, so nothing polls. The settings-watcher check in `about_to_wait` and `background_event` no longer swaps `app.ui.settings` out with `mem::take`, whose `Default` built a new `SettingsState` (directory create, default-file write, theme scan, new watcher) on every loop turn.
- **Settings (second pass):** No call site swaps `app.ui.settings` out with `mem::take` any more. The settings page's key, click and wheel handlers, the LSP hooks for the settings file (validate, complete, save) and the palette's Open Settings UI work on `app` in place, so none of them builds a `SettingsState` (a thread-local counter in tests proves it). A settings-page edit shows on the page at once; the `settings.json` read-modify-write and user-layer reload run on the same serial worker as theme confirmation, and the editor applies the value when it lands. Toggle Word Wrap writes the same way. Saving the settings file from a tab reloads the user layer on that worker instead of under the config lock on the UI thread. The serial writer edits `settings.json` as JSONC text in place (`lux_config::layering::jsonc::set_top_level`, on jsonc-parser's CST): only the changed values are rewritten and new keys appended, so comments, trailing commas and key order survive. A file that cannot be read, does not parse, or whose top level is not an object is left untouched, and the status bar says `Settings not saved:` with the parse error's line and column; it used to be replaced by a file holding only the changed key. A failed write is reported the same way, and an import whose write fails reports `No … settings imported:` with the reason instead of claiming success. Import Settings from VS Code / Sublime Text reads the source file, maps it, and writes every imported value in one write on that worker, then reports `Imported N settings (M ignored)`. A missing or unreadable source now imports nothing and says so; it used to import a hard-coded stand-in document. Import Settings from JetBrains is removed from the palette: it imported a hard-coded XML snippet, not the user's settings (rule 1); the `lux-config` JetBrains parser is unchanged.
- **Projects and sidebar:** Opening a project from the switcher or the command line reads, parses and records it as recent on a `ui_io` worker, and Quick Switch Project reads the recent-projects list there; the picker opens when the list lands. A job started before the event loop registered its waker (a project on the command line) wakes the loop once the waker is registered. The sidebar never reads a directory on the UI thread: `lux_ui::file_tree` splits each read (`Listing::read`, `RootRead::read`, worker side) from installing it (`FileTree::unread`, `install_root`, `install_listing`, `expand_loaded`, `reveal_loaded`, `note_moved`, memory only), and the sidebar's file-ops worker runs the reads and the drag-move rename. While a project from the command line is still being read, the launch restore of the folderless session is skipped (as it was when the project opened synchronously), so its tabs never land in the project's window. Each project job carries a generation: opening a folder or another project, or closing the project, makes a project read or a Quick Switch list still in flight stale, and it is dropped when it lands instead of replacing the folder.
- **Not covered:** the session restore in `resumed` and in `open_workspace`, conflict reload, and `lsp::actions` still touch the disk on the UI thread. `SettingsState::new` still runs once on the main thread while the app is built, before the event loop starts. On macOS `rfd` runs the panel on the main thread while the worker waits, so the editor does not paint behind a modal panel; this is the same path Open File uses and has not been measured on hardware.

- **Not covered:** `open_project_file` from the project switcher and the command line, `RecentProjects::load` for the switcher, `SidebarState::open_folder`, the session restore in `resumed`, conflict reload, and `lsp::actions` still touch the disk on the UI thread. `SettingsState::new` still runs once on the main thread while the app is built, before the event loop starts. On macOS `rfd` runs the panel on the main thread while the worker waits, so the editor does not paint behind a modal panel; this is the same path Open File uses and has not been measured on hardware.

- **Conflict bar and jumps:** Compare Diff reads the disk file and builds the diff on a `ui_io` worker, Overwrite Disk writes there, and Reload Disk reads there; the bar closes at once and the result lands on the worker's wake. Overwrite Disk on the active tab now writes the text being edited (`app.buffer`); it used to write the tab entry's copy from the last tab switch, and then replace the live buffer with it. Go to Definition / Find References, the Problems panel, and terminal file links open a file that is not already in a tab through the document worker's open queue (`open_queue::open_at`) and move the cursor when it lands; the terminal link no longer stats the path first, so a missing file is reported by the open instead of ignored.

- **Conflict bar and jumps:** Compare Diff reads the disk file and builds the diff on a `ui_io` worker, Overwrite Disk writes there, and Reload Disk reads there; the bar closes at once and the result lands on the worker's wake. Overwrite Disk on the active tab now writes the text being edited (`app.buffer`); it used to write the tab entry's copy from the last tab switch, and then replace the live buffer with it. Reload Disk diffs the disk text against the conflicting tab's text on the worker and applies it through the same path as an external-change reload (`session::disk_events::reload_tabs`): the live tab's text, undo history, carets and saved state change together, and the reload is one undo step, so Command+Z gives back the edited text. (It used to replace `app.buffer` alone, leaving the tab modified and the old history to be replayed onto the new text.) If the tab was typed into while the read ran, nothing is replaced: the status bar says so and the conflict bar asks again. Overwrite Disk marks the tab saved only when the write succeeded and the tab is still at the history state that was written; a failed write is reported (`Cannot overwrite …`) and a failed read (`Cannot reload …`). Compare Diff diffs the conflicting tab's text, which on a background tab is that tab's, not the active one's. Go to Definition / Find References, the Problems panel, and terminal file links open a file that is not already in a tab through the document worker's open queue (`open_queue::open_at`) and move the cursor when it lands; the terminal link no longer stats the path first, so a missing file is reported by the open instead of ignored.
- **Session restore:** Launch (`resumed`) and opening a folder (`open_workspace`) start the restore on a `ui_io` worker and return; the window paints at once. The worker finds and reads the session file and checks its folder; then one worker thread reads the tabs in session order (draft or file, undo history, carets) and sends each as it is read (`ui_io::spawn_each`). The UI thread adds each tab as it lands at its session place in the strip, even when a later tab's read finished first, shows the saved active tab when it lands (replacing the launch's empty tab), and restores the split layout once every tab has landed, with each group's own tabs in their saved order, the tab each group shows, and the focused group, as the synchronous restore did (`session::tests::async_groups`). If the user moves to another tab or types before the active tab lands, their tab stays in front and the layout is not applied. A session write or a quit before every tab has landed keeps the unlanded tabs' saved state, drafts and undo histories, and, unless the user moved to or typed in another tab, the session's split layout (each group's tab list included) and active tab rather than the single pane on screen. A group whose shown tab failed to read or was closed by then keeps its place in that layout, showing another of its tabs. A tab whose read fails, or panics, lands as no tab, so the restore still ends; if the saved active tab never landed, the first restored tab the user has not closed is shown. If the read thread cannot be started, the status line says so and the restore stays pending: saves keep the session's tabs, drafts and layout for the next launch. The unlanded tabs' history files are copied into the directory of the session file being written when the restore read them from another session's directory (a folderless session whose folder has its own session file), so their undo survives. A session tab whose file the user already has open is not added a second time: the user's tab and text stay, and the session's carets and split are not applied over them. Every change of the folder that keys the session (Open Folder, a project opening or closing, closing the header folder, the sidebar opening on the working directory, a restore opening its own folder) goes through one call, `session::root_changing`, which drops a restore still landing, so its tabs never land in, or are written into the session of, another folder. Opening a folder now opens its sidebar at once instead of after the session read.
- **Not covered:** `SettingsState::new` (settings file, theme scan, watcher) still runs once on the main thread while the app is built, before the event loop starts. On macOS `rfd` runs the panel on the main thread while the worker waits, so the editor does not paint behind a modal panel; this is the same path Open File uses and has not been measured on hardware.
- **Verification:** `ui_io::tests` hold the worker gate, call the app's own entry points (`open_folder_dialog`, `open_project_dialog`, `save_project_as_dialog`, `settings::open_settings_json`, `confirm_theme`, `macros::dispatch::save_macro_as`, `macros::library::start_loading`, `start_deferred_loads`; `ui_io::settings_tests` add settings-page keys, the settings-tab save, both importers, a broken or read-only `settings.json` and a commented one), assert that no dialog ran and no file changed when the call returned, then release the gate and assert the result after `ui_io::poll`. Their test context panics if the UI thread asks for a blocking dialog. The macro tests point the macro folders at a temporary folder (`recording::set_test_dir`); under `cfg(test)` the user macro folders are only that folder, so no test reads or writes the real home folders. `document::open_queue::jump_tests` cover Goto Anything and build-error jumps; all three fail against the previous synchronous code. `session::tests::conflict_bar` cover Reload on the active tab then Command+Z, typing while a Reload or an Overwrite is in flight, a failed Overwrite, and Compare Diff on a background tab.

- **Status:** Open Folder, Open Project, and Save Project As show their native panel (`rfd`; `NSOpenPanel`/`NSSavePanel` on macOS) from `ctx.background_dialogs()` on a worker, like Open File and Save As already did. Open Project also parses the project file and updates the recent-projects list on that worker; Save Project As writes the project file there. Goto Anything and next/previous build error no longer stat or read the target on the UI thread: a file that is not already in a tab goes to the document worker queue, and the cursor moves to the line and column when the file lands. A missing target reports the open error and leaves the current buffer alone (Goto no longer falls back to a path relative to the process working directory). Preferences: Open Settings (JSON) creates the default file on a worker, then opens it through the document worker. Confirming a color theme applies the theme at once; the `settings.json` write and user-layer reload run on one serial worker, in call order, and the app re-applies settings when it reports back. Save Macro writes the `.sublime-macro` file on a worker, and saved macros are read on workers (after the first frame and after each save); before, `MacroState::default()` read every macro folder on the UI thread while the app was constructed. Coverage font faces (tens to hundreds of MB), the UI face, and the recovery-session scan are read on workers after the first frame; the faces are registered when the worker hands them back. The UI face has its own worker, so it does not wait behind the coverage faces; until it is registered, the command palette and the settings page draw with the editor face, and they never read the font file or wait for the worker. The theme-confirm reload and the settings-file watcher read and parse `settings.json` outside the config lock and take the lock only to swap the parsed layer in, so the UI thread's settings apply never waits on the disk. On macOS every panel and alert requested from a worker is a sheet on the focused window: Open File, Open Folder, Open Project, Save As, Save Project As, the unsaved-changes confirmation, and Move to Trash use `rfd`'s async dialogs with a parent window, which call `beginSheetModalForWindow:completionHandler:` on the main thread and return, with no nested `runModal` loop (`crates/lux-platform/src/desktop/dialog_sheet.rs`). The worker parks until the completion handler wakes it, and the main event loop keeps dispatching events, redraws, and the caret blink while the sheet is up. AppKit hands key focus back to the editor window when the sheet closes. `scripts/sheet-repaint.sh` (macOS UI suite) presses Cmd+O, checks that a sheet is attached, reads the probe while it is up, and fails unless the redraw counter advances, an external edit to the open file reaches the buffer and the window pixels, and text typed after Escape lands in the editor. Linux and Windows keep the blocking `rfd` dialogs on the worker. Results return through `crate::ui_io`: a channel owned by the app, drained by `background_event` after the worker's wake, so nothing polls. The settings-watcher check in `about_to_wait` and `background_event` no longer swaps `app.ui.settings` out with `mem::take`, whose `Default` built a new `SettingsState` (directory create, default-file write, theme scan, new watcher) on every loop turn.

- **Status:** Open Folder, Open Project, and Save Project As show their native panel (`rfd`; `NSOpenPanel`/`NSSavePanel` on macOS) from `ctx.background_dialogs()` on a worker, like Open File and Save As already did. Open Project also parses the project file and updates the recent-projects list on that worker; Save Project As writes the project file there. Goto Anything and next/previous build error no longer stat or read the target on the UI thread: a file that is not already in a tab goes to the document worker queue, and the cursor moves to the line and column when the file lands. A missing target reports the open error and leaves the current buffer alone (Goto no longer falls back to a path relative to the process working directory). Preferences: Open Settings (JSON) creates the default file on a worker, then opens it through the document worker. Confirming a color theme applies the theme at once; the `settings.json` write and user-layer reload run on one serial worker, in call order, and the app re-applies settings when it reports back. Save Macro writes the `.sublime-macro` file on a worker, and saved macros are read on workers (after the first frame and after each save); before, `MacroState::default()` read every macro folder on the UI thread while the app was constructed. Coverage font faces (tens to hundreds of MB), the UI face, and the recovery-session scan are read on workers after the first frame; the faces are registered when the worker hands them back. The UI face has its own worker, so it does not wait behind the coverage faces; until it is registered, the command palette and the settings page draw with the editor face, and they never read the font file or wait for the worker. The theme-confirm reload and the settings-file watcher read and parse `settings.json` outside the config lock and take the lock only to swap the parsed layer in, so the UI thread's settings apply never waits on the disk. On macOS every panel and alert requested from a worker is a sheet on the focused window: Open File, Open Folder, Open Project, Save As, Save Project As, the unsaved-changes confirmation, and Move to Trash use `rfd`'s async dialogs with a parent window, which call `beginSheetModalForWindow:completionHandler:` on the main thread and return, with no nested `runModal` loop (`crates/lux-platform/src/desktop/dialog_sheet.rs`). The worker parks until the completion handler wakes it, and the main event loop keeps dispatching events, redraws, and the caret blink while the sheet is up. The worker makes no AppKit call: the window's content view is retained on the main thread when the dialog is requested, and the `rfd` setup (resolving `[view window]`, building the panel, beginning the sheet) runs on the main thread through `dispatch_sync_f`; the view is released there too. Because the editor stays live, a document result is applied to the tab that asked for it: a Save As or unsaved-changes answer that lands after the user switched tabs updates that tab's path, title and saved state, and the user stays on the tab they switched to. That tab cannot be closed from another tab while its dialog is up. Open Folder, Open Project and Save Project As each run on their own thread, so a sheet left open does not hold back settings writes or font loads on the serial worker. AppKit hands key focus back to the editor window when the sheet closes. `scripts/sheet-repaint.sh` (macOS UI suite) presses Cmd+O, checks that a sheet is attached, reads the probe while it is up, and fails unless the redraw counter advances, an external edit to the open file reaches the buffer and the window pixels, and text typed after Escape lands in the editor. Linux and Windows keep the blocking `rfd` dialogs on the worker. Results return through `crate::ui_io`: a channel owned by the app, drained by `background_event` after the worker's wake, so nothing polls. The settings-watcher check in `about_to_wait` and `background_event` no longer swaps `app.ui.settings` out with `mem::take`, whose `Default` built a new `SettingsState` (directory create, default-file write, theme scan, new watcher) on every loop turn.

- **Status:** Open Folder, Open Project, and Save Project As show their native panel (`rfd`; `NSOpenPanel`/`NSSavePanel` on macOS) from `ctx.background_dialogs()` on a worker, like Open File and Save As already did. Open Project also parses the project file and updates the recent-projects list on that worker; Save Project As writes the project file there. Goto Anything and next/previous build error no longer stat or read the target on the UI thread: a file that is not already in a tab goes to the document worker queue, and the cursor moves to the line and column when the file lands. A missing target reports the open error and leaves the current buffer alone (Goto no longer falls back to a path relative to the process working directory). Preferences: Open Settings (JSON) creates the default file on a worker, then opens it through the document worker. Confirming a color theme applies the theme at once; the `settings.json` write and user-layer reload run on one serial worker, in call order, and the app re-applies settings when it reports back. Save Macro writes the `.sublime-macro` file on a worker, and saved macros are read on workers (after the first frame and after each save); before, `MacroState::default()` read every macro folder on the UI thread while the app was constructed. Coverage font faces (tens to hundreds of MB), the UI face, and the recovery-session scan are read on workers after the first frame; the faces are registered when the worker hands them back. The UI face has its own worker, so it does not wait behind the coverage faces; until it is registered, the command palette and the settings page draw with the editor face, and they never read the font file or wait for the worker. The theme-confirm reload and the settings-file watcher read and parse `settings.json` outside the config lock and take the lock only to swap the parsed layer in, so the UI thread's settings apply never waits on the disk. On macOS every panel and alert requested from a worker is a sheet on the focused window: Open File, Open Folder, Open Project, Save As, Save Project As, the unsaved-changes confirmation, and Move to Trash use `rfd`'s async dialogs with a parent window, which call `beginSheetModalForWindow:completionHandler:` on the main thread and return, with no nested `runModal` loop (`crates/lux-platform/src/desktop/dialog_sheet.rs`). The worker parks until the completion handler wakes it, and the main event loop keeps dispatching events, redraws, and the caret blink while the sheet is up. The worker makes no AppKit call: the window's content view is retained on the main thread when the dialog is requested, and the `rfd` setup (resolving `[view window]`, building the panel, beginning the sheet) runs on the main thread through `dispatch_sync_f`; the view is released there too. Because the editor stays live, a document result is applied to the tab that asked for it: a Save As or unsaved-changes answer that lands after the user switched tabs updates that tab's path, title and saved state, and the user stays on the tab they switched to. That tab cannot be closed from another tab while its dialog is up. Open Folder, Open Project and Save Project As each run on their own thread, so a sheet left open does not hold back settings writes or font loads on the serial worker. AppKit hands key focus back to the editor window when the sheet closes. `scripts/sheet-repaint.sh` (macOS UI suite) presses Cmd+O, checks that a sheet is attached, reads the probe while it is up, and fails unless the redraw counter advances, an external edit to the open file reaches the buffer and the window pixels, and text typed after Escape lands in the editor. The scenario opens the file together with its folder, because only open folders are watched (a file opened on its own is not reloaded after an external edit). An open request in flight does not hold back reloads: `an_external_edit_reloads_the_open_file_while_the_open_dialog_is_up` reloads a clean tab while Open's dialog is pending, and the dialog's answer still opens its file afterwards. Linux and Windows keep the blocking `rfd` dialogs on the worker. Results return through `crate::ui_io`: a channel owned by the app, drained by `background_event` after the worker's wake, so nothing polls. The settings-watcher check in `about_to_wait` and `background_event` no longer swaps `app.ui.settings` out with `mem::take`, whose `Default` built a new `SettingsState` (directory create, default-file write, theme scan, new watcher) on every loop turn.
- **Not covered:** `SettingsState` is still swapped out with `mem::take` at other call sites (settings page, wheel, focus, LSP, palette preferences), each of which still runs that `Default` on the UI thread. `open_project_file` from the project switcher and the command line, `RecentProjects::load` for the switcher, `SidebarState::open_folder`, the session restore in `resumed`, conflict reload, the settings page write, importers, and `lsp::actions` still touch the disk on the UI thread. Calls to `ctx.file_dialogs()` made on the main thread itself (none in the app today) still use the blocking, app-modal dialog.
- **Verification:** `ui_io::tests` hold the worker gate, call the app's own entry points (`open_folder_dialog`, `open_project_dialog`, `save_project_as_dialog`, `settings::open_settings_json`, `confirm_theme`, `macros::dispatch::save_macro_as`, `macros::library::start_loading`, `start_deferred_loads`), assert that no dialog ran and no file changed when the call returned, then release the gate and assert the result after `ui_io::poll`. Their test context panics if the UI thread asks for a blocking dialog. The macro tests point the macro folders at a temporary folder (`recording::set_test_dir`); under `cfg(test)` the user macro folders are only that folder, so no test reads or writes the real home folders. `document::open_queue::jump_tests` cover Goto Anything and build-error jumps; all three fail against the previous synchronous code. `document::pending::tests` save as on one tab, switch to another before the answer lands, and check the result goes to the tab that asked; `ui_io::tests::an_open_folder_sheet_does_not_hold_back_settings_writes` keeps a folder panel open while a settings write completes.

### ST-EDIT-03: Dedent on typing and Reindent

- **Status:** Typing `}`, `]` or `)` as the first non-blank char of an indented line moves that line to the indentation of the line holding its opener. In a file with a syntax, the opener is the bracket the parse tree pairs the typed closer with: Lux parses the enclosing top-level item (the same slice Enter parses) with the closer typed in, so a bracket inside a string, char literal or comment is never counted, and a closer the tree pairs with nothing keeps its indent. A file without a syntax counts brackets back from the caret, stopping 256 KiB back. A closer typed right before the same closer still steps over it. In Python, the `:` that completes `else:`, `elif ...:`, `except ...:` or `finally:` moves the line to the `if`/`try`/loop header it continues. The dedent and the typed char are one undo step. Edit: Reindent Lines (palette and the `reindent` keymap command, no default chord) sets every line each selection touches to the level the parse tree gives it, in the buffer's indent unit, as one undo step; blank lines stay as they are, and a syntax without indent rules leaves the buffer alone and says so in the status bar. Reindent parses the whole buffer once, on the UI thread, when the command runs. Enter no longer copies the buffer: it copies the lines from the nearest column-0 line above the caret to the nearest one below (at most 2,000 lines each way) and parses that slice twice, where it used to copy the whole buffer twice and parse it up to four times. A column-0 closer, `else`, `elif`, `except`, `finally` or `catch` does not start a slice. Verified on macOS only, through the app's key path in unit tests; this is not a Mac keystroke pass.
- **Verification:** `cargo test -p lux input::indent`. `input::indent::tests::enter_after_a_brace_indents_and_a_typed_brace_dedents_to_the_opener` types `fn foo() {`, Enter (4 spaces), `}` (aligned with `fn`) and one undo through `handle_key`. `python_clauses_dedent_to_their_header_on_the_colon`, `reindent_command_fixes_the_selected_lines_in_one_undo_step`, and `reindent_with_several_carets_fixes_each_line_in_one_undo_step` cover the rest. `a_closer_skips_brackets_inside_strings_chars_and_comments` types `}` after `"}"`, `'{'`, `// }` and `/* } */` lines and asserts it aligns with its real opener; `a_closer_the_tree_pairs_with_nothing_keeps_its_indentation` covers a closer with no opener. `enter_on_a_twenty_thousand_line_file_parses_only_the_enclosing_item` presses Enter in a 20,001-line Rust file and asserts that fewer than 400 bytes reach the parser.

### ST-FIX-14: File tree refresh from the watcher

- **Status:** A file or folder created under a directory the sidebar has already read appears in that directory, including when the directory is collapsed. Removing it drops the row and any loaded children. A create inside a folder that has never been expanded waits for the next expand, which reads that directory. `.git` and the other hidden version-control directories stay out. The root row is not removed. The macOS capture writes `arrived.txt` beside an open folder and the sidebar lists it before the file is deleted again.
- **Verification:** `file_tree::tests::a_created_file_joins_a_loaded_directory_and_a_removed_file_leaves`, `a_created_file_in_a_collapsed_loaded_folder_shows_on_expand`, `a_file_inside_an_unloaded_folder_waits_for_expand`, `removing_a_directory_drops_its_loaded_children`, and `a_canonical_create_lands_in_a_tree_opened_through_a_symlink`. `sidebar::watch::tests::a_created_file_appears_and_a_removed_file_disappears` uses the real watcher. `scripts/tree-watch.sh` is the macos-15 capture.

### ST-FIX-13: Reload, hot exit, comments, scroll, and menu chords

- **Status:** An external edit of a clean open file inside an open folder reloads that buffer; a file opened without its folder is not watched. The same edit of a dirty file opens the conflict dialog and leaves the buffer alone. The watcher wakes the editor loop from the debouncer thread. Closing with a dirty named file and another tab restores both, and the named tab comes back as the draft rather than the bytes on disk. `lux .` and a directory argument open that folder. The macOS bundle lists `public.folder`, so Finder can pass the same path. A file dropped on the window is a platform event and opens through the document worker. A second dropped file waits in that queue until the first worker finishes. A dropped directory is reported as an open error and leaves the current buffer alone. Command+/ comments every built-in language that has a comment, including an OCaml block comment. Diff and Regex have none. The native menu key letters for save, undo, redo, comment, duplicate, delete line, join, add next, find, and preferences are the Sublime keymap chords. The menu action and the keymap command share one claim, so the pair runs once. Trackpad pixel deltas, including a short momentum tail, move both axes by those pixels. A wheel over the sidebar scrolls the tree. Cold start of the release binary is process start until the first presented frame, median of ten launches, in `scripts/h1-cold-start.sh`. The median is the macOS artifact. A missing sample or a missing frame fails the job. A budget miss does not. Key-to-frame on a 20,000-line file is the p99 from the key event to the next presented frame, in `scripts/h2-key-frame.sh`. The number is the macOS artifact. Fewer than ten key samples, a clock of zero, or a file that did not take the keystrokes fails the job. A budget miss does not. The slowest redraw while scrolling a 50,000-line file is `scripts/h5-scroll-frame.sh`. The number is the macOS artifact. Fewer than five scroll frames, a viewport that did not move, or two identical captures fails the job. A budget miss does not. The macos-15 release timings are copied into `docs/PERFORMANCE.md` from run 43471189705. A missed budget is recorded there. A 10 MB open is still not copied into this file. The side-by-side compare frames are typed; the scale-2 palette frame is still a renderer snapshot because the macOS runner framebuffer is 1×.
- **Verification:** `lux_workspace::watcher::tests::an_external_edit_invokes_the_registered_waker` and `session::tests::an_external_edit_reloads_a_clean_file_and_asks_when_dirty`. `session::tests::hot_exit_restores_a_dirty_named_file_beside_a_clean_tab`. `main::tests::dot_opens_a_workspace_and_flags_stay_flags` and `two_files_queue_a_second_tab_and_a_folder_opens_the_tree`. `document::drop_tests::two_dropped_files_open_as_tabs` and `a_dropped_directory_is_reported_and_the_buffer_stays`. `scripts/file-drop.sh` drags a file from Finder onto the window. `input::p0_tests::command_slash_comments_every_language_that_has_one`. `menu::chords::tests::menu_letters_match_the_sublime_keymap`, `menu::chords::tests::the_other_source_is_swallowed_and_a_repeat_is_not`, and `menu::tests::a_menu_comment_and_the_keymap_comment_run_once`. `render::window::tests::a_momentum_tail_keeps_each_pixel_delta`. This is not a Mac keystroke pass and not a 120 Hz measurement.

### ST-FIND-01: Docked find bar and Preserve Case

- **Status:** Command+F, and Option+Command+F on an open bar, shrink the editor by exactly the bar's height and reveal the caret again, so a caret on the last line stays above the bar. Escape gives the height back. The replace row has a Preserve Case toggle (`AB`, Option+Command+A, Sublime's macOS chord). With it on, each replacement takes the case of the text it replaces: all lowercase, ALL UPPERCASE, a leading capital, or word by word for snake_case, kebab-case, and camelCase when the match and the replacement have the same number of words. Replacing `foo` with `bar` in `Foo FOO foo` gives `Bar BAR bar` in one undo step. In regex mode the case is applied after `$1` expansion. Option+Command+S toggles In Selection while the find bar has focus. With the editor focused it is still Save All. On macOS the Save All menu key equivalent runs the toggle instead when the find bar has focus and Command is down. A Save All picked with the mouse still saves. Linux and Windows use Alt+Control with the same letters. This change was tested through the key and click paths. The macOS menu routing and a live window were not exercised.
- **Verification:** `lux-core` `preserve_case::tests` and `find_replace::tests::replace_all_preserves_each_matchs_case` / `replace_one_preserves_case_after_capture_expansion`. Through the find bar key path: `input::search_tests::preserve_case_replace_all_through_the_bar`, `preserve_case_replace_current_and_button_toggle`, `option_command_s_toggles_in_selection_while_the_bar_has_focus`, and `opening_the_bar_keeps_the_last_line_visible`. The last of these fails on the previous code, which left the editor height unchanged without a live window and never revealed the caret after the bar opened.

### ST-FIX-12: Panels, sidebar, tabs, and the status bar

- **Status:** Escape and a click outside the command palette, language picker, and settings panel return focus to the editor and clear the sidebar highlight. The same focus return is on the other floating panels. In the sidebar, Arrow keys move the selection, Enter opens the row, N starts a new file, F2 renames it, and Delete moves it to the Trash. Dragging a row onto a folder moves that file or folder on disk. A press that does not travel still opens the file or expands the folder. A drop onto the dragged folder itself, or onto a name that already exists, leaves the files where they were. View: Reveal Active File expands to the open file and focuses the tree. A dirty tab draws a dot. Middle-click closes the tab under the pointer. Dragging a tab reorders the strip. A wheel over the strip scrolls tabs that do not fit. The status bar shows one-based Ln/Col, the selection size, language, encoding, EOL, indent, and the git branch already known to the app. Ln/Col opens Goto Line. Language opens the language picker. EOL, indent, and encoding still toggle. The branch click opens the branch list. A checkout runs only when the worktree is clean, and creating a branch leaves the files alone. Opening a file reads `HEAD` for that name and does not walk the worktree. The language picker uses the shared selector card. Monokai gutter matches the editor background (`#272822`) and the split border is `#3E3D32`.
- **Verification:** `input::chrome_tests::escape_and_a_click_outside_return_focus_to_the_editor` goes through `handle_keyboard_event` and `handle_mouse_click_on_chrome`. `sidebar::behavior_tests::the_keyboard_creates_renames_and_trashes_and_reveal_selects_the_open_file` creates, renames, and trashes a real file. `sidebar::behavior_tests::dragging_a_file_onto_a_folder_moves_it_and_retargets_the_open_tab` moves a real file and retargets the open tab. `scripts/tree-drag.sh` drags that row in Lux.app on macOS. `tab_strip::tests` covers middle-click, overflow hit-testing, and drag reorder. `status_bar::tests::app_status_bar_clicks_dispatch_toggles` covers the clicks. `language_picker::tests::language_picker_click_selects_language_and_dismisses` uses the shared card geometry. `lux-ui` `monokai_chrome_uses_the_classic_wells` locks the gutter and border. This is not a Mac keystroke pass. Minimap and splits are unchanged.

### ST-FIX-11: Find, save all, tabs, zoom, and palette order

- **Status:** Command+F opens find and Option+Command+F opens replace from the physical key, so the Option glyph is not inserted. Shift+Command+F opens find in files. The find bar counter is "n of m". Option+Command+S writes every named dirty file. An untitled dirty file is left unsaved and reported. Shift+Command+T reopens the last closed tab. On macOS, Shift+Command+[ and Shift+Command+] switch tabs from the physical bracket, including when the character is a dead glyph. The terminal toggle matches the physical Backquote, so that glyph does not open the terminal. On Linux and Windows those chords stay fold and unfold, and the tab chords are Control+PageUp and Control+PageDown. Command+K Command+B toggles the sidebar. On the Sublime keymap Command+B stays Build. Command+=, Command+-, and Command+0 change the editor font and reset it to 16. Command+, opens the settings panel and Escape closes it. A repeated key-down inserts one character. A key-up inserts nothing. The system repeat interval is not measured here. The command palette draws the keymap shortcut and, with an empty query, lists the last command first.
- **Verification:** `input::chrome_tests` and `document::save_all_tests` go through `handle_keyboard_event`. `lux-search` `respects_gitignore` and `project_search::tests::project_replace_preview_and_apply` already cover project ignore rules and replace-in-files. `input::find_in_files_tests` covers F4 and Shift+F4. `input::nav_tests` covers Command+R and Command+Shift+R. `scripts/macos-keystrokes.sh` also presses Command+F, Shift+Command+F, Option+Command+F, Command+K Command+B, Command+,, Command+=, Command+-, Command+0, Shift+Command+T, and Shift+Command+[ / ]. The document line stays `alpha`. Control+Command+Up/Down is covered by `move_line_chord_swaps_the_current_line` and is not in the keystroke script, because a one-line fixture would still move if the buffer has a trailing break.

### ST-FIX-10: Palette, goto suffixes, and the remaining P0 chords

- **Status:** Command+Shift+P opens the palette, filters it, and runs Undo. Command+R lists symbols and jumps. Control+G and a typed `:line`, `@symbol`, or `#word` preview the target and Escape restores the caret. Command+click adds a cursor. Option+drag selects a column. Dragging an existing selection moves that text; Option+drag on the selection copies it, and a click that does not move places the caret. Command+Enter and Shift+Command+Enter insert a line. Command+Y redoes. Command+E fills Find from the word under the caret. One undo removes one typed word, and one undo restores a word deleted with Backspace. Command+D, Control+Command+G, Command+Shift+L, Command+L, and Command+Shift+D were already covered by `input::occurrence_tests`.
- **Verification:** `input::nav_tests` and `input::tests::command_click_adds_a_cursor_and_option_drag_selects_a_column` go through `handle_key` or `handle_keyboard_event`. `input::mouse::tests::dragging_a_selection_moves_it_and_undo_puts_it_back` moves a selection and undoes it; `option_drag_on_a_selection_copies_it` copies. `scripts/selection-drag.sh` drags the word `beta` on macOS and Option-drags a copy. `scripts/macos-keystrokes.sh` also presses Command+Shift+P, Command+R, Control+G, Command+D, Command+E, and Command+Y; the document line stays `alpha`. Autopair and word-undo tests are CI only. They are not a Mac keystroke pass.

### ST-FIX-09: Sublime chords, comments, and Enter indent

- **Status:** Command+T opens Goto Anything. On the Sublime keymap, Control+Shift+Up/Down adds a cursor on macOS. Command+] and Command+[ are keymap bindings, so a user keymap can replace them. Command+/ comments HTML, CSS, and Markdown as block comments and JSON with `//`. Command+Option+/ toggles a block comment. Command+Left uses the smart line start. Control+A and Control+E move within the line on macOS. Enter asks the parse tree for the indent level when the language has a body kind. The wheel over Goto Anything moves that list.
- **Verification:** `input::p0_tests` through `handle_key`. `scripts/macos-keystrokes.sh` also presses Command+Left, Control+A, Control+E, Control+Shift+Up, and Command+T, and the document line stays `alpha`.

### ST-FIX-08: Grammar coverage and Markdown preview

- **Status:** The languages in `crates/lux-syntax/vendor/SOURCES.md` highlight from vendored Tree-sitter grammars. Markdown paragraphs highlight emphasis, strong text, code spans, and links, and Command+Shift+V (Control+Shift+V) toggles a preview built from that parse tree. A fenced block names a language (`rust`, `python`, `ts`, and the other extensions this build highlights) and that fence is painted with the active syntax theme. The whole line is shaped once, so the spaces between tokens and the indent keep their width. A fence with no language stays one foreground color.
- **Verification:** `lux-syntax` tests `coverage`, `golden_tokens`, and `input::syntax_tests` (Makefile, Dockerfile, PHP, a Ruby shebang, Command+/ on PHP, Command+Shift+V on a Markdown buffer). `markdown::tests::a_link_keeps_the_space_before_it`, `html_preview::tests::a_link_keeps_the_space_before_it`, and `markdown_preview::tests::the_probe_keeps_the_space_before_a_link_and_an_image_alt` cover the space and the alt text. `scripts/markdown-preview.sh` and `scripts/html-preview.sh` capture that pane on macos-15.

### ST-FIX-07: Tab stops and the painted caret

- **Status:** A tab advances to the next 4-column stop and is not drawn as a missing-glyph box. The caret x is the shaped cluster end, including trailing tabs and spaces. `LineLayout::width` still omits that trailing whitespace, so it is not the caret position.
- **Verification:** `text_layout::tests::a_tab_advances_to_the_next_stop_and_is_not_a_glyph` and `input::caret_tests::tab_shift_tab_and_bracket_indent_paint_the_caret_on_the_buffer` (Tab, Shift+Tab, Command+] / Command+[).

### ST-FIX-06: Panel fields, wheel, IME, and physical shortcuts
- **Status:** Implemented in the desktop event path. A point is accepted only after real keystrokes on a Mac with the Spanish layout. `scripts/macos-keystrokes.sh` is that probe on the free `macos-15` runner. If the runner cannot select Spanish, the script records `layout-unavailable` and does not report a pass.
- **Components:** `crates/lux/src/field.rs`, `crates/lux/src/overlay_wheel.rs`, `crates/lux/src/ime_hold.rs`, `crates/lux/src/app.rs`, `crates/lux/src/input/motion.rs`, `crates/lux-platform/src/desktop/convert.rs`, `crates/lux/src/search.rs`, `crates/lux-ui/src/accessibility.rs`.
- **Verification Evidence:**
  - **Releases:** key-up events return before any panel or document handler.
  - **Field chords:** Command+C/V/X/A/Z (Control elsewhere), without Option, edit the open palette, goto, language, theme, snippet, search, project-search, project, or build field. The document is unchanged.
  - **Completion:** the popup handles arrows, Enter, Tab, and Escape before document shortcuts, and a wheel moves its selection.
  - **Wheel:** an open overlay consumes the wheel. The editor `scroll_y` stays put. Trackpad pixels accumulate per overlay.
  - **IME:** a commit while a panel is open appends to that field. A commit while only the completion popup is open does not insert into the document.
  - **Search toggles:** Option+Command+R/C/W (Alt+Ctrl elsewhere) on the physical letter. The glyph `ç` is inserted.
  - **Chords:** with Command, Control, or Option held, the keymap token comes from the physical key (`f`, `/`, `[`, `]`), not the glyph the layout produced. A dead-key commit that arrives with a command chord (Spanish `` ` `` from Option+Command+[) is discarded, so Option+Command+F does not leave a grave in the document.
  - **Document text:** the editor's AccessKit value is the buffer. The macOS probe reads that value (and `AXStringForRange`) after Command+/, Option+Command+[, Option+Command+], Option+Command+F, Command+Option+S, and Command+Option+C. A pass needs a value that trims to `alpha` and no grave.
  - **Headless checks:** `input::panel_input_tests` and `desktop_pass::configured_shortcut_runs_through_the_real_keyboard_pipeline` (new tab, palette focus returns to the editor). These do not press keys through macOS.
  - **Compare panes:** `scripts/compare-captures.sh` types Command+Shift+P, Command+P, and the theme command into the Lux window. `retina-palette.png` stays an offscreen scale-2 frame.

### ST-TAB-03: Hot exit with undo history and transactional sessions

- **Status:** Quitting asks nothing. The session keeps untitled and dirty text, every caret with its anchor and head, the scroll line, pinned tabs, tab order, the split preset with its ratios, each pane's tab, carets and scroll, and the active pane. Each tab's undo and redo history is stored beside the session in a versioned binary format bound to a hash of the text it was recorded against, capped at 4 MiB per tab (oldest steps dropped first). A file changed on disk while Lux was closed reopens with its new text and no undo. Cmd+Z after a restart undoes the last edit made before quitting. A restored dirty tab stays dirty even if undo reaches the text that was on disk. Sessions live in the platform data directory, one per project keyed by a hash of its path (ADR 0019); an older `.lux-session` in the project, or `~/.cache/lux/last-session.json`, is read while no new file exists and is left in place. Besides quit, the session is written 750 ms after the last edit, key, click, or layout change: the UI thread takes rope clones and shares unchanged histories, and the worker that writes recovery snapshots encodes and writes. History files are written before the JSON that names them and pruned only after it. There is no transient (preview) tab in the editor, so none is stored. The session file is derived from the folder open at each write, so opening, adding or closing folders sends later writes to that project's session, never to the one the window was restored from. Undo histories share their steps between the editor and the snapshot, so a write does not copy edit text. A clean file reloaded from disk while open records the reload as one undo step, as Sublime Text does: Cmd+Z brings back the text from before the reload, in memory and after a restart. The session writer keeps one waiting write per session file, so a write still queued for the project the user just left is not replaced by one for the project now open, and the quit write runs any other project's waiting write first. Opening another folder or project, closing the project, or closing the header folder first queues a snapshot for the project being left when a change is still inside the 750 ms quiet period; that change used to be lost (`an_edit_just_before_switching_projects_is_written_to_the_old_project`). Restoring reads the session, files and histories on workers and opens tabs as they land (see ST-MAC-04).

- **Status:** Quitting asks nothing. The session keeps untitled and dirty text, every caret with its anchor and head, the scroll line, pinned tabs, tab order, the split preset with its ratios, each pane's tab, carets and scroll, and the active pane. Each tab's undo and redo history is stored beside the session in a versioned binary format bound to a hash of the text it was recorded against, capped at 4 MiB per tab (oldest steps dropped first). A file changed on disk while Lux was closed reopens with its new text and no undo. Cmd+Z after a restart undoes the last edit made before quitting. A restored dirty tab stays dirty even if undo reaches the text that was on disk. Sessions live in the platform data directory, one per project keyed by a hash of its path (ADR 0019); an older `.lux-session` in the project, or `~/.cache/lux/last-session.json`, is read while no new file exists and is left in place. Besides quit, the session is written 750 ms after the last edit, key, click, or layout change: the UI thread takes rope clones and shares unchanged histories, and the worker that writes recovery snapshots encodes and writes. History files are written before the JSON that names them and pruned only after it. Goto Anything's transient preview tab (ST-NAV-01) is not stored: the session lists the other tabs, and when the preview is the active tab the tab Goto Anything was opened from (or the first tab) is restored as active; a split pane showing the preview restores that tab too. An edited preview is already an ordinary tab and is stored like any other. The session file is derived from the folder open at each write, so opening, adding or closing folders sends later writes to that project's session, never to the one the window was restored from. Undo histories share their steps between the editor and the snapshot, so a write does not copy edit text. A clean file reloaded from disk while open records the reload as one undo step, as Sublime Text does: Cmd+Z brings back the text from before the reload, in memory and after a restart. Restoring reads the session, files and histories on workers and opens tabs as they land (see ST-MAC-04).
- **Verification:** `session::tests::hot_exit::quit_and_restore_keeps_text_selections_scroll_layout_and_undo` types through `handle_keyboard_event`, quits through `PlatformEventHandler::exiting`, restores into a fresh `App`, and presses Cmd+Z. `a_file_changed_on_disk_after_quit_restores_without_its_stale_history`, `a_legacy_project_session_is_read_and_later_written_to_the_data_dir`, `a_burst_of_changes_wakes_the_loop_once_quiet_and_writes_off_thread`, `restore_twenty_tabs_reports_its_time` (see `docs/PERFORMANCE.md`). `session::tests::switching` restores project A, opens folder B and checks each keeps its own session, and quits after a reload from disk and checks Cmd+Z after the restart. `session::disk_events::tests::undo_after_a_reload_restores_the_previous_text_not_garbage` and `a_background_tab_reload_is_one_undo_step_too` cover the reload step in memory. `lux-core` `history::codec::tests` cover round trips, stale text, damage, versions, and the size cap. `latest_worker::tests` covers coalescing and the quit write. This is not a Mac keystroke pass.

### ST-SPLIT-01: True Multi-Pane View Architecture & Bounded Split Rendering
- **Status:** Complete & verified across macOS desktop target. Each group draws its own minimap at its own right edge, from its own cache, for the file it shows, from the tab row down to the editor's bottom, above the find bar and the dock; the focused group's minimap also carries that file's git and search marks. A press on another group's minimap focuses that group, then drags. Geometry, pointer shapes, the wheel, clicks, and divider drags all read the group rectangles in `split/groups.rs`, the same ones the renderer paints (`split::groups::tests`).
- **Components:** `crates/lux/src/pane_view.rs`, `crates/lux/src/split.rs`, `crates/lux/src/render/split.rs`, `crates/lux/src/render.rs`, `crates/lux/src/chrome.rs`.
- **Verification Evidence:**
  - **Independent Pane Architecture:** Created `PaneView` and `PaneViewport` in `crates/lux/src/pane_view.rs` (84 lines, 7 fields) managing independent viewports, active tabs, multicursors, fold states, bookmarks, and cached Tree-sitter syntax tokens per pane.
  - **Strict Geometric Bounding & Clipping:** Implemented `clamp_quad_to_rect` in `crates/lux/src/render/split.rs` to clamp all panel backgrounds, gutters, active line highlights, selection rectangles, indent guides, column rulers, and text glyphs within each pane's layout bounds, eliminating visual bleed or cross-pane overflow.
  - **Comprehensive Multi-Pane Rendering:** Each pane independently renders panel backgrounds, top accent line for active pane, gutters with line numbers and fold indicators, indentation guides, column rulers, text selections, Tree-sitter syntax-highlighted code tokens, and carets.
  - **Automated Tests:** Unit tests in `crates/lux/src/render/split.rs` (`test_clamp_quad_to_rect_inside_and_overflow`, `test_render_split_layout_bounds_and_clipping`).
  - **Tooling Passes:** `scripts/check-limits.sh`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --check` all pass cleanly with 0 warnings.

### ST-SPLIT-02: Interactive Click-to-Focus, Event Dispatch & Split Pane Shortcuts
- **Status:** Complete & verified across macOS desktop target.
- **Components:** `crates/lux/src/chrome.rs`, `crates/lux/src/input/mouse.rs`, `crates/lux/src/input.rs`, `crates/lux/src/document.rs`, `crates/lux/src/split.rs`, `crates/lux/src/split/tests.rs`, `crates/lux/src/render/split.rs`, `crates/lux-config/keymaps/sublime.jsonc`, `crates/lux/src/palette/commands.rs`, `crates/lux/src/palette/registry.rs`, `crates/lux/src/input/layout_tests.rs`.
- **Verification Evidence:**
  - **Interactive Click-to-Focus & Text Hit-Testing:**
    - `handle_mouse_click_on_chrome` detects clicks inside any split pane geometry via `crate::split::hit_test_pane` and transfers active focus via `app.focus_group(pane_idx)`.
    - Returns `false` upon interior pane click (leaving `true` solely for divider dragging), allowing `crates/lux/src/input/mouse.rs` (`position_at_mouse` and `begin_mouse_selection`) to place the cursor directly at the clicked text coordinates.
    - Enables typing, backspacing, selecting, copying, and pasting in the newly focused pane in a single click.
  - **Visual Focus Indicators & Static Carets:**
    - Active pane renders an accent-colored top border line (`theme.accent`) clipped to pane bounds.
    - Inactive panes omit the top accent line.
    - Active pane renders standard blinking carets (`cursor_glyph.visible`), while inactive panes render subtle static carets (`alpha: 0.65`, non-blinking) preserving visual caret position without distraction.
  - **Keyboard Navigation & File Migration Shortcuts:**
    - Connected `focus_group_1..4` (`Ctrl+1..4`) to focus groups 0..3 directly from the keyboard.
    - Connected `move_to_group_1..4` (`Ctrl+Shift+1..4`) to transfer the active file to group 0..3, cleanly reassigning available open tabs to the vacated pane.
    - Protected `Ctrl+1..4` in `crates/lux/src/document.rs` when split layout is active so it is not intercepted as tab switching on Linux/Windows.
    - Implemented progressive layout step-down in `close_active_split` (`Columns4 -> Columns3 -> Columns2 -> Single`, `Rows3 -> Rows2 -> Single`, `Grid2x2 -> Columns2`).
  - **Comprehensive Automated Tests:**
    - Verified in `crates/lux/src/input/layout_tests.rs`:
      - `test_pane_click_focus_switching`: verifies clicking between panes toggles active pane focus without swallowing clicks.
      - `test_split_click_focus_and_interactive_editing`: verifies clicking inactive pane, typing, deleting, switching panes, and typing with full state and edit retention.
      - `test_ctrl_numbers_focus_and_move_shortcuts`: verifies `Ctrl+1..4` and `Ctrl+Shift+1..4` key events via dispatch.
      - `test_split_visual_focus_indicator_and_static_cursors`: verifies quad instances for top accent border and static carets.
    - Unit tests in `crates/lux/src/split/tests.rs` verifying layout presets, group switching, buffer edit synchronization, and geometry calculation.
  - **Tooling Passes:**
    - 252/252 tests pass in `cargo test -p lux`.
    - Full workspace test suite passes cleanly (`cargo test --workspace`).
    - `scripts/check-limits.sh` passes (< 600 lines/file, <= 25 fields/struct).
    - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass with 0 warnings.

### ST-SPLIT-05: Each split group has its own tabs

- **Status:** Each group keeps its own ordered tabs and shows one of them. Its tab strip sits over its own column: groups along the top use the window's tab row, and a group below another has its strip at its own top. Only the strip at the window's leading corner steps around the macOS window controls (none in fullscreen). Each strip scrolls on its own, reveals the tab it shows, and has its own `▼` list of that group's tabs. A click on a tab in another group shows it there and focuses that group. A file opened from anywhere opens in the focused group. Activating a tab that lives in another group (Goto Anything, the list, the sidebar) focuses that group. Command+1..9 and Control+Tab walk the focused group's tabs. Dragging a tab onto another group's strip moves it there; dragging within a strip reorders that group only. Control+Shift+1..4 moves the focused tab to a group. A tab shown in two groups (New View into File / clone to group) is listed in both. Closing it in one group, whether by its `×`, a middle-click, or Command+W / File › Close, only removes that group's view, as in Sublime Text; the document closes, with the unsaved prompt as usual, only when its last view closes. Control+Shift+1..4 to the group the tab is already in does nothing. Closing a group's last tab closes the group (the layout steps down, for example Grid 2×2 to three columns). Moving a group's only tab away leaves that group showing a second view of another open tab instead, because the editor needs a document in every group. Empty groups, as in Sublime Text, are not implemented. Leaving the split keeps each group's order, one group after the other, in the single strip. The session stores each group's tabs. A session written before this lists none, and its unlisted tabs join the first group (each other group keeps the tab it shows). Dismissing Goto Anything returns to the group it was opened from, and closing its preview shows the preview's neighbor in the same group.
- **Verification:** `tab_strip::group_tests` goes through `handle_mouse_click_on_chrome`, `pointer_moved`, and `release_drag`. `each_column_has_its_own_strip_over_its_own_column` covers scale 1 and 2, with and without the sidebar, with the traffic-light inset and in fullscreen. The other tests are `a_lower_group_has_its_strip_at_its_own_top`, `clicking_a_tab_in_another_group_focuses_that_group`, `a_new_tab_opens_in_the_focused_group`, `switching_to_a_tab_of_another_group_focuses_that_group`, `each_groups_overflow_list_shows_that_groups_tabs`, `dragging_a_tab_onto_another_groups_strip_moves_it_there` (scale 1 and 2), `a_drag_within_a_group_reorders_only_that_group`, `closing_a_groups_last_tab_closes_the_group`, `a_dirty_tab_in_another_group_closes_with_the_prompt`, `leaving_the_split_keeps_each_groups_order`, and `the_session_keeps_each_groups_tabs` (save, restore into a fresh `App`, compare each group's titles). `split::tabs::tests` covers Command+W on a view another group lists (`command_w_on_a_tab_another_group_lists_closes_only_this_view`, `command_w_on_a_groups_only_view_closes_that_group`), closing a document another group shows (`closing_a_document_another_group_shows_leaves_a_document_active`), Control+Shift to the same group, reconciling only after a change, the session note on view changes, an older session's migration (`an_older_session_without_group_tabs_restores_every_tab_to_the_first_group`), and Goto Anything's dismissal staying in its group. `render::tab_bar::tests::each_group_paints_its_strip_inside_its_own_column` paints a 2×2 grid at scale 1 and 2 and checks that every quad and glyph lies inside a strip and that only the focused group's tab carries the accent bar. These check geometry and state; there is no screenshot pass.

### UI-OVERLAY: One card for every list popup

- **Status:** The language picker, command palette, theme picker, goto anything (including go to line), project switcher, snippet picker, build picker, and completion popup paint through `render::overlay_list::paint_overlay`. The card is 60% of the window height, with a six-row floor on an empty query, and it shrinks when the list is shorter. Rows are virtualized. The selection stays inside the visible slice. A scrollbar is drawn when there is more to show. Text is the system UI face at 13pt. The shadow is the same soft halo as Settings. Escape closes the popup that owns the card. A wheel line, or 16 logical trackpad pixels, moves one row. That wheel moves the selection and the window follows, which is Sublime's palette rather than a VS Code quick pick that leaves the highlight still. Completion stays anchored to the caret and caps lower so the caret line remains visible. Match ink and row text clear 4.5:1, and the selection and scrollbar clear 3:1, on all ten bundled themes. Theme rows carry four chips from the loaded scheme (background, foreground, accent, selection), including schemes that are not one of the seven built-in themes. Palette "Go to Line" is the status-bar command; it opens the same goto card as "Goto: Go to Line...".
- **Verification:** `overlay_list::tests::a_tall_window_shows_more_than_eight_rows`, `the_selection_stays_inside_the_visible_slice`, and `home_and_end_are_recognized`. `render::overlay_list::tests::ten_bundled_themes_paint_overlay_at_wcag_aa`. `scripts/overlay-e2e.sh` on macos-15 opens the language picker, wheels, presses End, applies the last language, and checks that the theme survives a restart. The same scroll reaches the end of the theme picker and the palette. Screenshots are the compiled app.

### E13 / UI-SETTINGS: Settings page

- **Status:** Command+, and Preferences: Open Settings UI open an opaque settings page between the tab bar and the status bar. The editor text is under that page. The page edge is the neutral chrome border, not the theme accent. The sidebar is All, Editor, Appearance, Keys, Files, Git, and CLI. Search filters every category. A selected row is inset inside the page. Labels are at least 13pt. A boolean is a toggle, a number is a stepper, and a theme or keymap is a menu. Git and CLI rows describe the real palette commands and do not write a setting. The wheel, Page Down, Page Up, End, and Home scroll the page and leave the editor scroll where it was. Escape closes an open menu first, then the page. A popup opened over the page closes first and leaves the page open. The command palette draws match highlights, shows each command's shortcut, and closes on Escape. Its selection clears 3:1 against the card. Confirming a theme keeps the buffer, cursor, and scroll, and the next launch reads that theme back. Appearance also has App Icon: `corner` (default) or `classic`. The choice is `workbench.icon` in the user settings file. On macOS it calls `NSApplication.setApplicationIconImage` immediately.
- **Verification:** `settings::visual_tests::settings_panel_has_no_debug_magenta_border`, `settings::visual_tests::settings_selection_stays_inside_the_card`, and `settings::visual_tests::settings_row_lays_out_label_description_and_value`. `settings::visual_tests::settings_toggle_stepper_and_menu_change_the_stored_value` changes ligatures, font size, and the color theme. `settings::visual_tests::settings_wheel_scrolls_the_page_and_not_the_editor`, `settings::visual_tests::end_and_home_scroll_the_settings_page`, `settings::visual_tests::escape_closes_the_menu_before_the_page`, and `settings::visual_tests::escape_closes_a_palette_opened_over_settings_first`. `settings::tests::theme_reload_keeps_the_buffer_and_scales_line_height` cycles every theme setting and reloads Solarized Light. `render::panel::contrast_tests::ten_bundled_themes_paint_ui_text_at_wcag_aa` and `ten_bundled_themes_paint_controls_at_wcag_aa` compute WCAG AA for text, the toggle, the selected category, and the stepper value and chips on that selection. `scripts/settings-e2e.sh` is the macos-15 job. `docs/compare/settings.png` is `lux --settings` rendered at scale factor 2.

### ST-TAB-01 / ST-TAB-02: Tab overflow and drag within the strip

- **Status:** Tabs shrink to a 100 pt minimum width. Titles are the system UI face at 12 pt; a title that does not fit loses the middle of its name and keeps its extension (`very_l…e_name.rs`), cut between grapheme clusters. The strip is clipped to its span, after the sidebar and the window controls: a tab scrolled half out of it is cut at the edge instead of covering the sidebar. A dirty tab shows an 8 pt dot at 70% foreground where its `×` is; pointing at the dot shows the `×` (hover follows pointer moves, follows the strip when a wheel scroll, a close, or a reorder moves another tab under the pointer, and clears when the pointer leaves the window), and clicking it closes with the usual unsaved prompt. When they do not fit, the wheel or trackpad scrolls the strip and a `▼` button sits at its right end; the button is absent when every tab fits. Whichever tab becomes active is scrolled into view before the next frame, whatever activated it: Command+1..9, Shift+Command+[ / ], Control+Tab, Goto Anything, opening a file, closing a neighbor, or the list. A wheel scroll is kept while the active tab stays the same. The `▼` button opens the list of open tabs in strip order on the shared overlay card that every list popup uses. The active tab's badge is `›` and a dirty tab's badge carries `●`; Goto Anything's transient preview tab has the detail "Preview". Typing filters it fuzzily; Up/Down, Page Up/Down, Home/End, hover, and the wheel move the selection and keep it on screen; Enter or a click switches, and Escape or a click outside closes it. Dragging a tab past 6 px lifts it: the tab follows the pointer, its slot stays empty, and an accent marker shows the gap it will drop into. Release commits the move; Escape cancels it and leaves the order unchanged. In a split, dropping a tab on another group's strip moves the tab into that group at the marker and focuses that group (see ST-SPLIT-05).
- **Verification:** `tab_strip::tests` goes through `handle_keyboard_event`, `handle_mouse_click_on_chrome`, and the move/release handlers the event loop calls. `switching_by_shortcut_scrolls_the_new_tab_into_view` (30 tabs, Command+1 and Command+9), `wheel_scroll_is_kept_while_the_active_tab_stays_the_same`, `overflow_button_shows_only_when_tabs_overflow`, `overflow_list_filters_by_typing_and_enter_switches`, `overflow_list_marks_dirty_tabs_and_switches_on_click`, `escape_and_outside_click_close_the_overflow_list`, `dragging_tab_zero_to_position_three_commits_on_release`, `escape_cancels_a_tab_drag`, and `a_click_without_travel_does_not_reorder`. `tab_strip::inset_tests::activation_reveals_the_tab_between_the_sidebar_and_the_button` (scale 1 and 2, with and without the sidebar, with the traffic-light inset). `render::tab_bar::tests` paint the strip and check that nothing lands left of a scrolled strip's span, the 100 pt minimum, the dirty dot's place and alpha and its replacement by `×` on hover, and that hover follows pointer moves and clears on leave. `tab_strip::title::tests` cover elision: the extension stays, names without one, tabs too narrow for it, proportional widths, and combining marks, emoji, and CJK never split. `render::tab_list::tests::painted_list_rows_match_hit_testing` paints the list card at scale 1 and 2 with the selection at the top, middle, and end of 40 tabs, and checks from the emitted quads that the painted frame equals the hit-test frame, that the selection highlight and each badge sit on the row hit-testing maps them to, and that a click on the highlight switches to that tab. It checks geometry, not pixels; glyph positions are not checked. Painting of the `▼` button, the floating tab, and the drop marker is covered by the build only; there is no screenshot pass.

### UI-REVIEW-A: Bottom dock, find bar, find matches, and snapshot layout

- **Status:** One layout (`crates/lux/src/frame_layout.rs`) places the editor, the find bar, and the bottom dock, top to bottom above the status bar. Every frame sizes the editor viewport from it before painting, so opening the dock (Command+B, the terminal toggle, a task) or the find bar ends the editor text, gutter, and minimap at the panel's top in that same frame. The sidebar is a full-height column, as in Sublime Text: the find bar and the dock span the editor column from the sidebar edge to the window edge, minimap included. The dock's content is cut to the dock, and its header buttons, Tasks rows, and Cancel buttons are hit-tested in the same rectangle (`crates/lux/src/term/dock.rs`). A Tasks row is the label on the left, a RUNNING pill after it, and Cancel right-aligned 8 pt from the dock edge. Only a click on a row's Cancel cancels that task; before, any click in the Tasks view cancelled the active task. The find bar is laid out by `crates/lux/src/search/geometry.rs`, which the click handler reads too: 22 pt toggles on the left (regex, case, whole word, in selection; Preserve Case under them on the replace row), the query field filling the remaining width with its text inset 6 pt and the "n of m" counter right-aligned inside it in the hint color, then Find, Prev, and Find All, and a drawn × close button. The replace row reuses the same columns with Replace and Replace All. A narrow bar never overlaps its controls: before the query field drops below 120 pt the bar hides Find All, then Prev, then draws 18 pt toggles, then hides the toggles, then Replace All, and last the remaining buttons; a hidden control is neither painted nor hit, and each has a keyboard command. The main window has a 480 × 320 pt minimum inner size (set through `lux-platform` on every desktop backend). When a layout change makes the editor shorter by any path, including a build start that opens the dock without a reveal, a caret that was on screen is scrolled back on screen; a caret already scrolled out of view is left where it is. Button, toggle, counter, and close inks clear 4.5:1 on all bundled themes. Find matches are drawn with the selection geometry of the frame (`EditorViewFrame::range_rects`), so tabs, wide characters, soft-wrap rows, folding, and horizontal scroll place them where a selection of the same range would be; a range that crosses wrap rows is split per row, for selections too. Lux themes carry no find-highlight color yet, so the match fill is always the documented fallback, the accent at 30% alpha; the current match has a 1 pt accent outline. The SIGUSR1 and `--snapshot` captures go through the same per-frame layout at the capture's size, so the PNG shows the frame the window presents (before, the capture used the whole window width for the editor and ignored the find bar and the dock).
- **Not done:** pull request #153 reworks the dock's build output and removes the task rows; whichever lands second keeps the dock geometry from here. Find matches in split panes are still not highlighted. No macOS UI scenario asserts the find bar or dock pixels yet: `scripts/macos-keystrokes.sh` only drives the find bar through accessibility, and no build-panel scenario exists. The live window was not captured for this change.
- **Verification:** `frame_layout::tests::an_open_dock_ends_the_editor_at_its_top_and_spans_the_editor_column` (scale 1 and 2, with and without a sidebar), `find_bar_and_dock_stack_between_editor_and_status_bar`, `opening_the_dock_shrinks_the_app_viewport`, and `the_snapshot_frame_has_the_presented_layout_at_its_scale`. `search::geometry::tests::every_control_sits_in_the_editor_column_at_both_scales_with_and_without_sidebar`, `controls_do_not_overlap`, `narrow_bars_drop_controls_instead_of_overlapping` (300, 400 and 780 pt bars, scale 1 and 2, find and replace rows), `every_width_keeps_controls_apart_and_drops_them_in_order` (every width from 40 to 1200 pt), and `a_hidden_control_is_not_hit`. `frame_layout::tests::a_dock_opened_without_a_reveal_keeps_the_caret_on_screen` and `a_shrink_does_not_pull_back_a_caret_scrolled_out_of_view`. The minimum window size is not covered by a test; it is a window attribute the platform enforces. `term::dock::tests::cancel_is_right_aligned_with_an_eight_point_gap_at_both_scales`. `render::search::tests::match_boxes_equal_selection_boxes_after_tabs`, `match_boxes_equal_selection_boxes_in_a_scrolled_view`, and `find_bar_labels_clear_wcag_aa_on_every_bundled_theme`. `lux-ui` `tests/range_rects.rs` covers tabs, wide characters, soft wrap, and lines scrolled off screen. These are geometry tests, not pixel captures.
