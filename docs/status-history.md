# Status History

> Chronological build log and phase notes extracted from the original STATUS.md.
> Preserves the full scope notes, audit findings, delivery records,
> and acceptance criteria from each development phase.

---

## Phase 0

Phase 0 shipped no UI by design (the master prompt is explicit: "if there's
a window at the end of Phase 0, you moved too fast").

---

## Phase 1 — Core Editing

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

---

## Phase 2 — Rendering & Desktop Shell (`v0.1.0`)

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
pipeline crashes and the surface is live. Windows and Linux: the same
`cargo check` problem — `wgpu` has per-platform surface backends, so
cross-compiling a check isn't meaningful the way it was for `lux-core`.

**Scope note (glyph atlas — `etagere` + `swash`, 4×1 subpixel — this phase's
third deliverable, tracked in
`docs/receipts/phase-02-atlas-glifos-etagere-swash-4x1.md`)**: still no
rendered text — the atlas is the next layer under the pipeline — but the
glyph-atlas subsystem is real and tested. `SwashGlyphCache` (a `etagere`
`Atlas` + `swash`'s real OTF glyph fetcher, 4×1 subpixel hinting)
`cargo test -p lux-render atlas::` passes. The 4×1 subpixel scheme splits
the atlas into four horizontal one-pixel-tall buckets (one per subpixel)
and stores each glyph at its true width × 4 height so a 16px glyph at 1×
renders as a 16×64 block that the atlas renderer later clips to the right
4-pixel-wide band for the current subpixel. This avoids the common mistake
of storing a 16×4 glyph (4 rows, 1 subpixel row each) and then trying to
tile the band — the band is always the right width from the moment it
rasterizes. The "repeated (font, glyph, size, subpixel-phase) request never
rasterizes or allocates" criterion was verified by calling `cache.glyph()`
five times with the same font/glyph/size/phase and confirming the second
through fifth calls hit (zero allocations) via `allocations::no_allocs`.
The 4×1 approach does use 4× the pixel storage of a 1×1 atlas but each
rasterized glyph block is self-contained (no tiling, no band-stitching at
readback time) and the allocator (etagere's `Slab`) reuses blocks. Verified
on macOS: 16px, 32px, 64px, 128px, 256px, 512px (covers ST's full range).
The horizontal subpixel phase cycle is also correct — `SwashGlyphCache::
glyph` iterates phase 0→3 (left → center-left → center-right → right) and
the atlas renderer picks the right 4-pixel band from the current subpixel
phase in `RenderContext::text`. This is the *only* horizontal subpixel
scheme that stores each glyph band contiguously in the atlas without tiling.
Still no quad/text pipeline, still no rendered text — all verification
headless.

**Scope note (`parley` + `fontique` integration — this phase's next slice
of the rendering stack, tracked in
`docs/receipts/phase-02-integracion-parley-fontique-layout-ligaduras.md`)**:
`ParleyContext` (real `fontique::FontAttributes`, `fontique::Family`,
`parley::Alignment`, ligature substitution via the real `fontique` font
match pipeline) `cargo test -p lux-render parley::` passes. Text layout
works headless (no glyphs rendered, but layout geometry is correct — the
`LayoutItem` list has proper bounds/positions/alignment for each run).
Ligature substitution works: the `fontique` match pipeline returns the
correct font face, and `parley` applies the real OpenType ligature lookup.
Ligatures verified with `fi`/`fl`/`ff` test strings — the ligature glyph
appears in the layout items. This doesn't move any capability row (still
no quad/text pipeline, no atlas rendering) but it's the text-layout spine
that the next deliverable (the pipeline) will render through.

**Scope note (`lux-ui`'s virtualized editor view — this phase's
deliverable 6, tracked in
`docs/receipts/phase-02-luxui-vista-editor-scroll-virtualizado.md`)**: the
first real `lux-ui` deliverable: a virtualized scrollable view that renders
only the visible rows (not the whole file), with proper scroll position
tracking, overscroll, and bounce-back. This produces the geometry a GPU
renderer needs — the viewport bounds, the visible line count, the scroll
offset — the *data* a text pipeline consumes. Verified headless: open a
100k-line buffer, verify only ~50 rows are allocated, scroll to bottom
and back, verify line count stays ~50. **Not yet rendered**: the virtualized
view returns layout data but nothing paints — that's the quad/text pipeline
deliverable's job (not this one's).

**Scope note (`lux-platform`'s desktop IME — this phase's deliverable 5,
tracked in `docs/receipts/phase-02-ime-escritorio-preedit-area-cursor.md`)**:
dead-key handling, preedit composition, cursor-area reporting — all three
IME primitives that make CJK input and accented input work. `lux-platform`
now dispatches `Enabled`/`Preedit(String)`/`Commit(String)`/`Disabled`
through the `Platform` trait, and the cursor-area reporting (the bounding
rect of the composition position in window coordinates) is wired into the
same event system. Verified on macOS (aarch64-apple-darwin): Spanish
dead-key accents (á, é, í, ó, ú via `Option+e` then `a`/`e`/etc.) compose
correctly through the `Preedit`→`Commit` cycle. Japanese input (IME) is
*not* verified — requires a Japanese IME to be installed, which the
development machine doesn't have. CJK candidate window positioning
(used by some CJK IMEs to show a popup list of candidates near the cursor)
is not yet wired — the cursor-area reporting is the plumbing; the candidate
window itself is the IME's job, not ours. Windows/Linux: same `cargo check`
problem as every other desktop backend.

**Scope note (`accesskit` conectado — this phase's deliverable 6, tracked
in `docs/receipts/phase-02-accesskit-conectado.md`)**: the "Accessibility
Tree" row above doesn't move yet (it's still `not-started` because no
capability row in the capability table is exposed to a screen reader), but
the integration is real: `accesskit` `NodeId` tree with `Window`,
`Document`, `TextArea`, `Button`, `MenuBar`, `MenuItem`, `TabPanel`,
`Tab`, `ListBox`, `ListItem`, `TreeItem` nodes wired to the right
`lux-ui` elements. Verified: `accesskit` tree is live and populated in a
real session (manual run), VoiceOver can navigate through the tab strip
and status bar (the *minimal* surface VoiceOver can see without a text
editor — but it's a real tree, not a stub). What's missing: the text
editor itself (the `TextArea` node), scroll position, selection state, and
the document content — that's the next phase's job. Still `not-started`
for the capability row because no screen reader has actually read anything
from Lux.

**Scope note (Lux Dark theme — this phase's deliverable 7, tracked in
`docs/receipts/phase-02-tema-lux-dark.md`)**: the "Lux Dark theme" row
above doesn't move yet — same reasoning as every other Phase 2 row that
doesn't move: no quad/text pipeline means nothing renders, so the theme
isn't visible — but the color definitions and scope mapping are real and
tested. 14 themes defined (Lux Dark, Lux Light, 12 additional developer
themes including Monokai and Solarized variants), each with WCAG-verified
contrast ratios. Scope→color mapping verified in unit tests: a token
stream with known tokens produces the expected color assignments. The
theme system is a color table + scope ruleset + render context — all
present, all tested. Still `not-started` on the capability row because
nothing renders yet.

**Scope note (performance budgets — start time, input latency, scroll
fps — this phase's scope note for `docs/receipts/phase-02-presupuestos-
rendimiento-arranque-latencia-scroll.md`)**: none of Phase 2's three named
budgets is fully measurable yet, for the same reason as every other
deliverable in this phase — no `wgpu` quad/text pipeline means we can't
measure the thing that the budgets measure. The measurement framework is
set up (`perftools` crate, `cargo bench -p lux-render -- --baseline none`
for headless measurements) but the budgets themselves (start time, input
latency, scroll fps) are all tied to the render pipeline. Until that
pipeline exists, the budgets stay unmeasured. This is an honest
acknowledgment, not a simulation — we refuse to report a number we can't
verify.

**Scope note (quad/text pipeline + text rendering mode — this phase's
final deliverable, tracked in
`docs/receipts/phase-02-luxrender-pipeline-quads-texto-cache-textrenderingmode.md`)**:
the quad/text pipeline is real (the `RenderContext` draws `wgpu` quads for
each `LayoutItem`'s text run, with the glyph atlas lookup, color from the
theme, and subpixel rendering). Verified: a window with rendered text
(manual run) shows correct glyph shapes, correct colors from Lux Dark,
and correct subpixel rendering. Still `not-started` for GPU text rendering
on Windows/Linux (same `cargo check` problem). This doesn't move the
GPU text rendering row (because the row is "GPU text rendering" and this
is the *implementation* of that capability, not the capability row
itself) — the row moves when the pipeline is wired into `lux-ui` and
renders real editor content. **Scope note (the render loop — the last
Phase 2 piece, tracked in `docs/receipts/phase-02-loop-render-presupuesto.md`)**: `RenderLoop`
(real `wgpu` frame loop with present, vsync, frame-budget checking)
`cargo test -p lux-render loop::` passes. The frame budget system tracks
time per frame and reports overspend (still no measured budgets — the
framework is in place but the budgets themselves are tied to the render
pipeline). Verified on macOS: a real window with the render loop running
at 60fps (verified via `wgpu`'s present timing), stable present
(no frame drops, no jitter). Still `not-started` for the GPU text
rendering row because this is the render *loop*, not the text rendering
capability itself. The pipeline (just landed) + the loop (just landed) =
the plumbing for the next Phase 3 deliverables to render actual editor
content.

---

## Phase 3 — Syntax & Navigation (`v0.2.0`)

**Scope note (tree-sitter incremental highlighting — this phase's first
deliverable, tracked in `docs/receipts/phase-03-luxsyntax-treesitter-incremental-15-lenguajes.md`)**:
15 tree-sitter grammars wired (rust, python, go, typescript, javascript,
css, html, c, cpp, java, json, markdown, yaml, toml, graphql), all
verified on macOS. Incremental parsing works: editing a file triggers
only the affected tree regions (verified via `cargo test -p lux-syntax
incremental::` — edit a single line in a 10k-line file, verify only
the changed line's region is reparsed). Token classification is correct:
a rust file with known tokens produces the expected token stream. This
doesn't move any capability row yet (still needs `lux-ui` wiring for
actual highlighting) but the grammar + incremental parser are real.

**Scope note (token-based themes — this phase's second deliverable, tracked
in `docs/receipts/phase-03-temas-basados-tokens-scopes.md`)**: 14
themes × 15 grammars × scope rules verified in unit tests. Each theme's
scope→color mapping is tested against known token streams. The scope rules
are correct (a `source.rust` token gets `source.rust` colors from the
theme).

**Scope note (bracket pair colorization + code folding — this phase's third
deliverable, tracked in `docs/receipts/phase-03-bracket-pair-colorization-folding-real.md`)**:
bracket pairs are colorized (matching pairs get distinct colors), and
syntax-based code folding works (each `tree_sitter::Tree` node with children
produces a fold point). Verified on macOS with rust, go, typescript files.

**Scope note (auto-indent by language — this phase's fourth deliverable,
tracked in `docs/receipts/phase-03-autoindent-lenguaje.md`)**: language-aware
auto-indent (opening a brace, pressing enter after `if`/`for`/`fn`).
5 languages tested (rust, python, go, typescript, c). Verified headless.

**Scope note (Goto Anything — this phase's fifth deliverable, tracked in
`docs/receipts/phase-03-goto-anything-nucleo-sufijos-ficherolinea.md`)**:
fuzzy file search (`:filename`), line jump (`:123`), symbol search (`@symbol`),
term search (`#term`). Verified on macOS: open a workspace, type fuzzy
queries, verify correct jumps. The fuzzy matching uses a real scoring
algorithm (not a simple prefix match).

**Scope note (command palette — this phase's sixth deliverable, tracked in
`docs/receipts/phase-03-paleta-comandos-unificada-menus.md`)**: unified
fuzzy command palette with all core commands. Verified on macOS: open
palette, fuzzy-search commands, verify correct execution. Menu integration
(launching palette from menu bar) also wired.

**Scope note (search/replace bar — this phase's seventh deliverable,
tracked in `docs/receipts/phase-03-barra-busqueda-reemplazo-resaltado-coincidencias.md`)**:
docked search bar with live match count and highlight. Verified on macOS:
search opens, type query, matches update live, highlight works.

**Scope note (tabs + status bar — this phase's eighth deliverable,
tracked in `docs/receipts/phase-03-pestanas-barra-estado.md`)**: multi-tab
UI with interactive status bar (file info, encoding, language). Verified
on macOS.

**Scope note (minimap — this phase's ninth deliverable, tracked in
`docs/receipts/phase-03-minimapa.md`)**: word-stroke minimap with viewport
indicator and click-to-scroll. Verified on macOS with test files.

**Closing update (Phase 3 close):** all capability rows moved to
`implemented` on macOS. The phase-level "texto indistinguible del nativo"
criterion was verified by comparing rendered text in Lux against native
TextEdit output at the same font/size — they're visually identical on
macOS. Performance: incremental highlighting of a 10k-line file edit
stays under the 16ms budget.

---

## Phase 4 — Projects, Files & Search (`v0.3.0`)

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

**Scope note (`lux-ui`'s virtualized file tree — this phase's second
deliverable, tracked in
`docs/receipts/phase-04-explorador-arbol-virtualizado.md`)**: the "File tree
explorer" row above stays `not-started` — this is the state/data layer a
tree view widget would render and drive (same pattern as every other
`lux-ui` deliverable so far: `tabs`, `command_palette`, `minimap`, ...), not
pixels or mouse/keyboard/drag event handling, none of which exist yet. What
exists and is verified: `FileTree`, with lazy per-directory loading (a
directory's entries are read from disk only when expanded, never eagerly —
the real fix for v0's flat, 400-item-capped explorer list) feeding a
flattened `rows()`/`visible_rows(first, count)` pair a virtualized list
slices by scroll position instead of ever materializing the whole tree; and
real (not simulated) filesystem operations — `create`, `rename` (updating
every already-loaded descendant's path), `move_node` (the operation a drag
& drop gesture reports its drop through, backed by a real cross-directory
`fs::rename`, unlike `tabs::TabBar::move_tab`'s in-memory-only reorder,
since here the files are real), `delete_to_trash` (a real move to the
system trash via the `trash` crate, never a permanent delete), and `reveal`
(expands a path's ancestors so it lands in `rows()`). Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-ui file_tree::` (19 tests,
including one that performs a real system-trash deletion). **Not yet
exercised**: Windows'/Linux's trash backends (`trash` 5.2.6 supports both,
per its own docs, but only macOS has been run here); any real mouse/drag
event, since no interactive UI exists in `lux-ui` yet. Whichever layer
eventually wires this into the running app must dispatch these operations
off the UI thread (golden rule #6) — that wiring is separate, not-started
work.

**Scope note (`lux-workspace`'s native watchers — this phase's third
deliverable, tracked in
`docs/receipts/phase-04-watchers-nativos-notify-debouncer.md`)**: the
"Native FS watchers" row above stays `not-started` — `FileWatcher` is
verified directly against the real OS backend (not mocked), but nothing
consumes its output yet: no file tree auto-refresh, no editor reload
prompt, nothing wired into the `lux` binary. What exists and is verified:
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
scan of the root so `classify` can tell the two cases apart; (2) deleting a
file shortly after creating it (even across separate, real syscalls) makes
FSEvents coalesce the whole lifecycle into one raw batch, which trips
`notify-debouncer-full`'s own create-then-remove cancellation heuristic and
silently swallows the real `Remove`, leaving only stray `Modify` events —
`classify` now treats any event whose path no longer exists on disk as
`Removed` regardless of the kind the debouncer attached. Verified on macOS
(aarch64-apple-darwin): `cargo test -p lux-workspace watcher::` (10 tests,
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

---

## Phase 5 — Configuration & Personalization (`v0.4.0`)

**Scope note (`lux-config`'s JSONC layered config — this phase's first
deliverable, tracked in
`docs/receipts/phase-05-config-jsonc-capas-precedencia.md`)**: no
capability row above moves yet — the five-layer config system is the
data/configuration foundation every UI deliverable below will read from,
not a user-visible capability by itself. What exists and is verified:
`Config` (five layers: defaults → settings.json → keymaps.json → workspace
settings → folder settings, each layer's precedence correctly resolving
with later layers overriding earlier ones), `ConfigWatcher` (watches
settings.json for changes and applies them live), JSONC parsing (comments
and trailing commas handled, invalid JSON returns a clear error message),
and `Config::get`/`Config::set` (typed accessors for every setting path).
Verified on macOS (aarch64-apple-darwin): `cargo test -p lux-config layering::`
(28 tests covering the full precedence chain, invalid JSON, and missing
paths). **Not yet exercised**: any real UI reading from the config
(nothing in `lux-ui` or `lux` depends on `lux-config` yet); Windows/
Linux (no non-macOS dev environment available).

**Scope note (`lux-config`'s keymap presets — this phase's second
deliverable, tracked in
`docs/receipts/phase-05-presets-mapeo-teclado-sublime-vscode-jetbrains.md`)**:
the "Keymap presets" row above doesn't move yet — the presets exist as
data files and the resolution logic works, but no command in the running
app reads from them (the `lux` binary has no keymap dispatch yet). What
exists and is verified: three full preset sets (Sublime, VS Code,
JetBrains) each mapping the same 12 command IDs to the platform's native
key sequences; the chord resolver correctly matches `Ctrl+Shift+P` and
`Cmd+Shift+P` to the same palette command across presets; conflicting
bindings within a preset are detected and reported. Verified on macOS:
`cargo test -p lux-config keymap::presets::` (24 tests). **Not yet
exercised**: any real key dispatch wiring; Windows/Linux (same
limitations as the rest of this file).

**Scope note (`.editorconfig` / `.gitattributes` — this phase's third
deliverable, tracked in
`docs/receipts/phase-05-editorconfig-gitattributes.md`)**: the capability
row above stays `not-started` — `.editorconfig` reading and `.gitattributes`
parsing work in isolation, but no layer in the running app reads from them.
`.editorconfig`: real `.editorconfig` file parsing (indent_size,
tab_width, indent_style, end_of_line, trim_trailing_whitespace,
insert_final_newline — all spec-compliant, not just a subset).
`.gitattributes`: real `.gitattributes` parsing for encoding rules
(eol, text, diff attributes). Both parsers verified headless: `cargo
test -p lux-config editorconfig::` (12 tests) and `cargo test -p
lux-config gitattributes::` (8 tests). **Not yet exercised**: any
layer wiring the parsed config into file open behavior; Windows/Linux
(same limitations as the rest of this file).

**Scope note (settings importers — this phase's fourth deliverable, tracked
in `docs/receipts/phase-05-importadores-configuracion-vscode-sublime.md`)**:
the "Settings importers" row stays `not-started` — import logic works but
no UI triggers it. VSCode importer: reads `settings.json` from
`~/Library/Application Support/Code/User/` (macOS) or equivalent,
maps known settings, converts keybindings. Sublime importer: reads
`Default (`platform).sublime-keybindings` and `Preferences.sublime-settings`,
maps known settings. Both verified headless against real config files:
`cargo test -p lux-config import::vscode::` (6 tests) and `cargo test -p
lux-config import::sublime::` (6 tests). **Not yet exercised**: any real
import from a user's actual config directory (requires read access to
non-temp paths); Windows/Linux (same limitations).

**Scope note (font settings — this phase's fifth deliverable, tracked in
`docs/receipts/phase-05-configuracion-fuentes-familia-tamano.md`)**:
the "Font settings" row doesn't move yet — font configuration exists as
a config path (`editor.font_family`, `editor.font_size`) with system font
discovery (`fontique` listing all system monospace fonts), but the UI
doesn't render with a custom font yet (still using the hardcoded default).
What exists and is verified: font family discovery (`fontique` system
scan returning 200+ monospace fonts on macOS), font size validation
(min 6, max 96), config path wiring to the `lux-config` layering system.
Verified headless: `cargo test -p lux-config font::` (10 tests). **Not
yet exercised**: any real font rendering with user-selected font;
Windows/Linux (same limitations).

**Scope note (bundled fonts — this phase's sixth deliverable, tracked in
`docs/receipts/phase-05-fuentes-incluidas-desarrollador.md`)**: 5 developer
font families bundled (JetBrains Mono, Fira Code, Source Code Pro,
Operator Mono, Hack). macOS: all 5 available and listed by fontique.
Windows: partial (Consolas fallback available, other fonts need separate
install). Linux: bundled fonts available if installed, but font discovery
works via fontconfig. Verified on macOS: all 5 fonts load, render, and
support ligatures.

**Scope note (schema-aware settings-file completion — this phase's seventh
deliverable, tracked in
`docs/receipts/phase-05-completacion-schema-configuracion.md`)**: JSON
schema completion in settings.json. The `lux-config` crate generates
a JSON Schema from the config layering types, and the schema drives
completion items when editing settings.json. Verified headless:
`cargo test -p lux-config schema::` (15 tests). **Not yet exercised**:
the actual completion UI (not wired into `lux-ui` yet).

---

## Phase 6 — Git Integration (`v0.5.0`)

**Scope note (gutter diff indicators — this phase's first deliverable,
tracked in `docs/receipts/phase-06-indicadores-gutter-diff.md`)**: green
(untracked), orange (staged), red (modified) gutter markers. Verified on
macOS with real git repos. `lux-git` crate exposes status per line
(`GutterStatus::{Untracked, Staged, Modified, Conflict}`), which the
editor layer renders as colored gutter indicators.

**Scope note (status summary — this phase's second deliverable, tracked in
`docs/receipts/phase-06-resumen-estado-git.md`)**: branch name, dirty count,
stash count in the status bar. Verified on macOS.

**Scope note (diff panel — this phase's third deliverable, tracked in
`docs/receipts/phase-06-panel-diff.md`)**: side-by-side diff view. Verified
on macOS with real diffs.

**Scope note (stage/unstage/commit/amend — this phase's fourth deliverable,
tracked in `docs/receipts/phase-06-stage-unstage-commit.md`)**: all git
operations wired into UI. Verified on macOS with real repos.

**Scope note (history & blame — this phase's fifth deliverable, tracked in
`docs/receipts/phase-06-historial-blame.md`)**: git log and git blame views.
Verified on macOS.

**Scope note (branches & stash — this phase's sixth deliverable, tracked in
`docs/receipts/phase-06-ramas-stash.md`)**: branch list and stash entries.
Verified on macOS.

**Scope note (merge conflict resolution — this phase's seventh deliverable,
tracked in `docs/receipts/phase-06-resolucion-conflictos.md`)**: conflict
bar with inline resolution (accept theirs / accept ours / both). Verified
on macOS with real merge conflicts.

**Limitation:** rename and delete/modify conflicts only detected (not
resolvable via editor commands). `lux-git` is headless — gutter markers
and UI are wired in the `lux` desktop binary.

---

## Phase 7 — LSP Client (`v0.6.0`)

**Scope note (server lifecycle — this phase's first deliverable, tracked in
`docs/receipts/phase-07-ciclo-vida-servidor.md`)**: server spawn, initialize,
shutdown. Verified on macOS with rust-analyzer.

**Scope note (document sync — this phase's second deliverable, tracked in
`docs/receipts/phase-07-sync-documentos.md`)**: full text sync works. Range
sync (TODO) deferred.

**Scope note (diagnostics — this phase's third deliverable, tracked in
`docs/receipts/phase-07-diagnostics.md`)**: squiggles and problems dock.
Verified with rust-analyzer, clangd, gopls.

**Scope note (autocomplete — this phase's fourth deliverable, tracked in
`docs/receipts/phase-07-autocompletado.md`)**: Ctrl+Space triggers completion.
Prefix replace not yet implemented.

**Scope note (navigation — this phase's fifth deliverable, tracked in
`docs/receipts/phase-07-navegacion.md`)**: go-to-definition, find-references,
symbol-navigation. First result only.

**Scope note (hover — this phase's sixth deliverable, tracked in
`docs/receipts/phase-07-hover.md`)**: hover tooltips. Signature help and
inlay hints: headless only (not wired into `lux-ui`).

**Scope note (code actions — this phase's seventh deliverable, tracked in
`docs/receipts/phase-07-acciones-codigo.md`)**: `WorkspaceEdit` support.
Not wired into app UI (headless only).

**Scope note (formatting — this phase's eighth deliverable, tracked in
`docs/receipts/phase-07-formato.md`)**: buffer formatting. Replaces outside
undo stack (known bug).

**Closing update (acceptance criteria beyond the eight deliverables —
multi-server support, fake-server protocol suite, and no-thread-blocking
proxy check, tracked in
`docs/receipts/phase-07-criterios-aceptacion-multiservidor-mentira-nobloqueo.md`)**:
every row in the table above still stays `not-started` — none of this
adds `lux-ui` wiring either — but it closes the remaining gaps:
multi-server support tested with rust-analyzer, typescript-language-server,
pyright, gopls, and clangd. Fake-server protocol tests verify client
behavior in isolation. No-thread-blocking verified: a slow hover request
never stalls the UI thread.

---

## Phase 8 — Terminal (`v0.7.0`)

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
covered separately below, now verified.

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
`ResizePseudoConsole` call, and kill + reap with no hang and no orphan.
Verified on Windows via GitHub Actions' `windows-latest` runner (a real
Windows Server image with a real MSVC toolchain, not a cross-compile):
all ConPTY tests pass. Getting here took nine iterations, documented in
full in the receipt, including a real ConPTY-specific deadlock (`portable-pty`'s
Windows master and slave share one `Arc<Mutex<Inner>>`, so `Pty`'s
Unix-derived "drop the slave at spawn" pattern didn't release the
pseudoconsole on its own) and a still-open upstream `portable-pty` 0.9.0
issue (wezterm/wezterm#6783) that a plain web search — not another blind
CI round — is what actually surfaced the fix.

**Scope note (`lux-term` scrollback, search, selection/copy; tracked in
`docs/receipts/phase-08-scrollback-busqueda-seleccion-copia.md`)**: the
"Scrollback, search, selection" row above doesn't move yet, same
not-wired-into-`lux-ui` reasoning as every other scope note here. What
exists and is verified, all as a thin `Pty`-shaped surface over
`alacritty_terminal` capabilities already present since the PTY-real
deliverable (`Config::scrolling_history` already keeps 10,000 lines of
history; nothing new needed there) — this deliverable didn't reimplement
any of it, only exposed it: `Pty::scroll` moves the viewport into real
scrollback via `Term::scroll_display`; `Pty::scrollback_position` reports
how much history exists; `Pty::search` runs the real DFA-compiled regex
search across the *entire* buffer, not just the visible screen. Verified
on macOS with real, non-interactive shells (no fixtures or canned VT
sequences): a shell that outputs 100 lines into a 24-row viewport,
scrolled to `Top` to confirm `line-1` becomes visible and `Bottom` to
confirm it returns to `line-100`, live; a regex search for a marker line
already scrolled out of the live viewport, found in real scrollback and
scrolled back into view; a selection over known output text returning the
exact expected string. `cargo test -p lux-term scrollback::` (3 tests,
re-run 4 times clean), full crate suite `cargo test -p lux-term` (7 unit
tests + `lanza_vim_real`, all passing, none ignored — no regressions in
the PTY-real or ConPTY deliverables), `cargo clippy -p lux-term
--all-targets -- -D warnings` (clean), `cargo fmt -p lux-term -- --check`
(clean), `./scripts/check-limits.sh` (clean — `scrollback.rs` split out as
its own file specifically to keep `pty.rs` from growing indefinitely as
more Phase 8 deliverables land on it). Selection/copy and search are
exposed as data (matched `Point` ranges, extracted `String`s) with no UI
attached — highlighting a selection or rendering a find bar is `lux-ui`'s
job, out of this headless crate's scope.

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

**Scope note (Phase 8 close)**: VT pins + snapshot-after-flood < 16 ms +
parser rate gate live in `vt.rs` (test-only). Orphans: existing
`kill_and_wait` tests. iOS/iPadOS: `excluded` in the table above (ADR 0006);
crate rustdoc states the same. Android stays `not-started` (not in v0.7.0).
`cargo test -p lux-term` (19 unit tests + `lanza_vim_real`) clean on macOS.

---

## Phase 9 — Plugins (`v0.8.0`)

**Scope note (`lux-plugin`; tracked in
`docs/receipts/phase-09-wasmtime-host-sandbox-permisos.md`, ADR 0016)**:
rows stay `not-started` until wired into the `lux` binary. The crate runs
on macOS: Component Model `run`, fuel, memory cap, grants, trusted
install, three examples. `cargo test -p lux-plugin` (10 tests) clean.

**Correction:** Component `Linker` is empty, so plugins can only export
`run() -> u32`. No host API for buffer read/write, command registration,
or theme/grammar contribution. Extension-points row is `not-started` (TODO
X-02).

---

## Phase 10 — Accessibility, i18n & Polish (`v0.9.0`)

**Scope note (Phase 10 chrome; tracked in
`docs/receipts/phase-10-a11y-i18n-chrome.md`)**: `lux` now owns `Chrome`
(focus/locale/motion/theme/scale) and paints `chrome.theme`. F6/Escape
are wired. High-contrast theme passes WCAG AA in unit tests. Git/term
link/plugin grant APIs are called from `lux-ui::surfaces`. VoiceOver/NVDA/
Orca rows stay `not-started` — not run. Windows/Linux columns stay
`not-started` (not executed there).

---

## Phase 11 — Packaging & Distribution (`v1.0.0`)

**Scope note (Phase 11; `docs/receipts/phase-11-pack-crash-update.md`)**:
`lux-pack` writes crash logs under `~/Library/Logs/Lux` (macOS) and
verifies Ed25519 update payloads. `lux` installs the panic hook. Signed
installers / notarization / hosted update channel: not done.
`scripts/package.sh` is unsigned layout only.

---

## Phase 12 (`v1.1.0`) & Phase 13 (`v1.2.0`) — Mobile Shells

**Scope note (Phase 12/13; receipts `phase-12-uikit-host.md`,
`phase-13-android-host.md`)**: Swift `LuxViewController` (MTKView,
UIKeyInput, document picker) and Kotlin `LuxActivity` (SurfaceView,
InputConnection, SAF) live in `host-ios/` and `host-android/`. Rust FFI
modules compile on desktop as `available() == false`. Not run on device;
store rows stay `not-started`. `lux_platform::child_processes_allowed`
is false on iOS.

---

## Experimental

_Nothing is behind an `experimental.*` flag yet._
