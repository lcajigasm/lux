# Start with Lux

Lux is a native Rust code editor. This guide covers **1.10.0 on macOS** with the default shortcuts. Check [platform support](https://github.com/lcajigasm/lux/blob/main/docs/STATUS.md) before choosing a build.

[English guides](https://github.com/lcajigasm/lux/tree/main/docs/guide/en) · [Guías en español](https://github.com/lcajigasm/lux/tree/main/docs/guide/es) · [Release notes](https://github.com/lcajigasm/lux/releases)

## Install and open a project

Run `brew install --cask lcajigasm/tap/lux` or download the universal DMG from [Releases](https://github.com/lcajigasm/lux/releases/latest). Open Lux and choose a project folder. Press **⌘,** to choose a Sublime, VS Code or JetBrains keymap.

For a shell launcher, press **⇧⌘P** and run **Install 'lux' Command**. Open a new terminal in a project and run `lux .`.

## Try three everyday workflows

### Inspect a file without losing your place

Press **⌘P** and type part of a filename. Single-click another file in the sidebar to preview it. Press **Esc** to return to your previous position. Double-click or edit the preview to keep the tab.

### Edit repeated text safely

Select a word and press **⌘D** to add the next occurrence. Use **⌘K, ⌘D** to skip one. Type once, then undo and inspect the selections. For changes across files use project replace and review the diff before confirming. Text replacement can also change comments and unrelated identifiers.

### Follow a build failure

Open a project with a configured build system. Press **⌘B** to build, then **F4** and **⇧F4** to move between recognized errors. If navigation fails, check whether the output includes a file path and line number.

## Troubleshooting

| Symptom | What to check |
|---|---|
| Suggestions only contain words from this file | Buffer completion works offline. Check that the language server is installed and the project root is open. |
| A shortcut does something unexpected | Check the selected preset and focused panel. Look up the action in the command palette. |
| You need a multi-file rename | Enable `experimental.workspaceEdits` and save the target files. Review in one pane. Enter changes tabs without saving, Escape cancels. |
| You need to format valuable unsaved changes | Undo a format in one step. If you type during formatting, Lux discards the late reply. |
| A huge or binary file is detected | Files from 10 to 128 MiB open read-only. Larger files, detected binaries and lines over 1 MiB are refused. |

## Report a reproducible problem

[Open an issue](https://github.com/lcajigasm/lux/issues/new) with Lux and OS versions, keymap, a minimal non-sensitive example, steps, expected result and actual result. For performance include file size, language, display refresh rate and whether it was a cold start.

[Performance measurements](https://github.com/lcajigasm/lux/blob/main/docs/PERFORMANCE.md) · [Roadmap](https://github.com/lcajigasm/lux/blob/main/TODO.md) · [Contributing](https://github.com/lcajigasm/lux/blob/main/CONTRIBUTING.md)
