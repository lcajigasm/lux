# Editing

High-level editing guide for Lux **1.10.0**. Capabilities below are verified on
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

Open the command palette with **Cmd+Shift+P** on macOS.

- **Git: Compare Buffer with HEAD Side by Side** opens two aligned snapshots.
  The right side includes unsaved edits. Run it again to refresh the comparison.
- **Git: Blame Current Line** shows the author, short SHA and subject at the
  caret. A changed line is labeled as uncommitted.
- Save the file before staging a hunk. Unstaging changes only the index.
- **Git: Amend Last Commit** replaces the tip with the staged tree and a new
  message. Review the message, then confirm again or press Escape to cancel.

Use Git outside Lux for active commit hooks, custom hooks directories and
remote operations. Resolving a text block changes the buffer and can be
undone. While the index contains unresolved paths, finish conflict resolution
in Git, including rename, delete/modify and binary conflicts.

## LSP

Language server client with lifecycle management and a Problems dock.
Verified against rust-analyzer, clangd, and gopls.

### Development build

- **F12** opens a definition. Filter multiple results by path. **Shift+F12**
  lists references and **Option+F12** returns to the previous location.
- Completion filters suggestions as you type. Buffer words are available offline.
- Document changes use negotiated ranges with a full-text fallback.
- Formatting is a single undo step. An edit during formatting invalidates the reply.
- Set `experimental.workspaceEdits` to true for **LSP: Rename Symbol…** or
  **LSP: Preview First Text Quick Fix**. Save the affected files and use one
  pane. Review with the arrow keys. Escape cancels. Enter edits tabs without
  saving them. Keep all tabs open for linked undo. File operations, server
  commands and targets outside the project are rejected.
- Use **Snippets: Import File…** for VS Code JSONC or Sublime snippets.
  Invalid or unsupported constructs cancel the import.
- In project replace, review the before and after text before pressing Enter.
  Escape cancels. Save dirty targets before replacing.

## Terminal and build

Real PTY terminal (`Cmd+\``), scrollback, named sessions, build-error link
detection, and a cancellable task panel. Build with `Cmd+B` /
`Cmd+Shift+B`.

## Plugins

Enable `experimental.plugins` to install local samples and try the permission-gated
line-count command. See the [interface and lifecycle guide](../../EXPERIMENTAL-PLUGINS.md).

## Related

- [Keyboard shortcuts](shortcuts.md)
- [Settings](settings.md)
- [STATUS.md](../../STATUS.md)
