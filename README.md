# Lux

A native Rust code editor for navigating projects, editing multiple selections
and following build errors without leaving the keyboard. Lux uses GPU rendering
and incremental Tree-sitter highlighting. No account or telemetry.

[Download](https://github.com/lcajigasm/lux/releases/latest) ·
[Website](https://lcajigasm.github.io/lux/) ·
[Wiki](https://github.com/lcajigasm/lux/wiki) ·
[Español](README.es.md) · [Changelog](CHANGELOG.md)

![Lux with two Rust files open in a split layout](site/assets/screenshots/split.png)

## Install on macOS

```sh
brew install --cask lcajigasm/tap/lux
```

Alternatively, download **lux-macos-universal.dmg** from
[Releases](https://github.com/lcajigasm/lux/releases/latest). Open the disk
image and drag Lux into Applications. Verify downloads against the release's
`SHA256SUMS`.

For the CLI, open the command palette with **⌘⇧P**, run **Install 'lux' Command**,
then run `lux .` in a new shell from your project directory.

macOS has the broadest verified coverage. Linux packages are available with
limited desktop verification. Windows requires a local build. Check the
[installation guide](docs/guide/en/install.md) and [platform matrix](docs/STATUS.md).

## First project

| Task | Default macOS workflow |
|---|---|
| Find a file | Press **⌘P** and type part of its name. Preview sidebar files with one click. **Esc** returns to the previous tab. |
| Change several occurrences | Select a word, press **⌘D** repeatedly, skip with **⌘K, ⌘D**, then type once. |
| Review a wider change | Use project replace and inspect the proposed diff before confirming. |
| Follow a build | With a build configured, press **⌘B**. Jump between recognized errors with **F4** and **⇧F4**. |
| Adapt the controls | Press **⌘,** to choose a Sublime, VS Code or JetBrains preset. |

[Editing](docs/guide/en/editing.md) · [Shortcuts](docs/guide/en/shortcuts.md) ·
[Settings](docs/guide/en/settings.md) · [Themes and fonts](docs/guide/en/themes-fonts.md)

## Changes in 1.10.0

See the [release notes](CHANGELOG.md) for availability and the
[verification report](docs/VERIFICATION.md) for platform limits.

- **Format safely.** Undo a completed format in one step. If you type while
  the formatter is running, Lux discards the obsolete reply.
- **Navigate.** Use **F12** for definitions, **⇧F12** for references and
  **⌥F12** to return. Filter multiple locations by path.
- **Large files.** Files from 10 MiB through 128 MiB open read-only by
  default. Larger files, detected binaries and lines over 1 MiB are refused.

## Developer tools

- **Code intelligence.** A configured language server provides diagnostics,
  hover and completion. Without a server, completion uses words in the buffer.
  Use the keyboard to preview locations before jumping.
- **Review.** Compare files side by side, inspect blame, stage changes and
  commit. Use named PTY terminals for shell commands and cancellable tasks.
- **Editing.** Use snippets, macros and folding, or clone a view into another
  pane to edit two parts of the same file.

For multi-file rename and text-only quick fixes, enable
`experimental.workspaceEdits` and save the target files first. Review
the changes in one pane and keep the tabs open for linked undo. Save
explicitly after review. Plugins remain experimental and disabled by default.

## Privacy

Lux does not collect usage telemetry. Language servers, shell commands and
build tools run as separate programs. Review project tasks before running them.

## Performance

The macOS targets are under 150 ms to the first interactive frame and under
8 ms at p99 from keypress to updated pixel. A buffer edit, a presented frame
and a visible pixel have different timings. See [measurements and hardware](docs/PERFORMANCE.md)
for individual runs, including missed budgets.

## Build and contribute

Install Rust through rustup using the [pinned toolchain](rust-toolchain.toml).
On macOS install Xcode Command Line Tools with `xcode-select --install`.

```sh
git clone https://github.com/lcajigasm/lux.git
cd lux
cargo run --release -p lux -- .
```

Run `./scripts/pre-push.sh` and `./scripts/check-limits.sh` before submitting.
See [Contributing](CONTRIBUTING.md), [architecture decisions](docs/adr/),
[documentation](docs/README.md) and the [roadmap](TODO.md).

## License

MIT or Apache-2.0, at your option. See [workspace metadata](Cargo.toml).
