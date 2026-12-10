# Editing

High-level editing guide for Lux **1.8.4**. Capabilities below are verified on
**macOS** unless noted. [STATUS.md](../../STATUS.md) is authoritative; do not
assume Linux / Windows parity. UI strings are not localized yet (i18n catalog
exists only).

Website: [https://lcajigasm.github.io/lux/](https://lcajigasm.github.io/lux/).

## Multicursor and selections

- Quick Add Next (`Cmd+D` / `Ctrl+D`), Skip (`Cmd+K, Cmd+D`), Select All
  Occurrences (`Ctrl+Cmd+G` / `Alt+F3`)
- Split selection into lines; column / rectangular select (`Option`/`Alt` drag)
- Expand to line / scope; Sublime-style box and next-occurrence suite
- Parallel multicursor clipboard (line *i* pastes at cursor *i*)

## Goto and command palette

- **Goto Anything** (`Cmd+P` / `Ctrl+P`): files, `:line[:col]`, `@symbol`,
  `#term`
- **Goto Symbol in Project** (`Cmd+Shift+R`)
- **Command Palette** (`Cmd+Shift+P`): fuzzy command list
- One modal overlay at a time; field edits and clicks do not leak to the editor

## Find and replace

- In-buffer find / replace (`Cmd+F`, `Cmd+H` / `Cmd+Option+F`)
- Find in Files via ripgrep (`Cmd+Shift+F`); jump with `F4` / `Shift+F4`
- Project replace with preview / confirm (macOS)

## Splits and views

Layouts: single, 2/3 columns, 2/3 rows, 2×2 grid (`Cmd+Option+1..5` on macOS).
Focus groups with `Ctrl+1..4`; move tabs with `Ctrl+Shift+1..4`. Cloned views
across splits are supported.

## Git

In-process Git (`gix`): gutter markers, status, side-by-side diff, stage /
unstage / commit / amend, history, blame, branches, stash, and content merge
conflict resolution.

**Limit:** rename and delete/modify conflicts are detected only — not resolved
through editor commands.

## LSP

Language server client with lifecycle management and a Problems dock.
Verified against rust-analyzer, clangd, and gopls.

Honest limits (see STATUS):

- Document sync is full-text (`~`); range sync pending
- Autocomplete is basic; prefix replace incomplete
- Navigation returns the first result only in several paths
- Hover works in-app; signature help and inlay hints are largely headless
- Code actions, cross-file rename: headless crate only (not in UI)
- Formatting can replace the buffer outside the undo stack

## Terminal and build

Real PTY terminal (`Cmd+\``), scrollback, named sessions, build-error link
detection, and a cancellable task panel. Build with `Cmd+B` /
`Cmd+Shift+B`.

## Plugins

WASM plugins use a sandboxed wasmtime host. Every `plugin.*` command sits
behind `experimental.plugins` (off by default). The Component `Linker` is still
empty for rich exports; guests effectively export `run() -> u32` only. Do not
rely on plugins for production workflows yet.

## Related

- [Keyboard shortcuts](shortcuts.md)
- [Settings](settings.md)
- [STATUS.md](../../STATUS.md)
