# Lux

<p align="center">
  <strong>The ultra-fast, zero-bloat native code editor engineered in Rust.</strong><br>
  Sublime Text 3 speed and muscle memory. Modern Rust safety and native macOS craftsmanship.
</p>

<p align="center">
  <strong>English</strong> ·
  <a href="README.es.md">Español</a> ·
  <a href="docs/guide/en/">User guides</a> ·
  <a href="https://lcajigasm.github.io/lux/es/">Sitio (ES)</a>
</p>

<p align="center">
  <a href="https://lcajigasm.github.io/lux/"><img src="https://img.shields.io/badge/website-lcajigasm.github.io%2Flux-e8af48.svg" alt="Website"></a>
  <a href="https://github.com/lcajigasm/lux/releases/latest"><img src="https://img.shields.io/github/v/release/lcajigasm/lux?color=brightgreen&label=release" alt="Release"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License"></a>
  <a href="https://github.com/lcajigasm/lux/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/lcajigasm/lux/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-2024%20edition-orange.svg" alt="Rust 2024"></a>
  <a href="#privacy--core-philosophy"><img src="https://img.shields.io/badge/telemetry-zero-blueviolet.svg" alt="Zero Telemetry"></a>
</p>

---

## Overview

**Lux** is a fast, free, open-source native text and code editor built from the ground up in Rust. It combines the legendary speed and ergonomics of **Sublime Text 3** — instant cold startup (< 150ms), imperceptible input latency (< 8ms, measured ~0.84ms p99), seamless editing of massive files, and first-class multi-cursor workflows — with modern native macOS craftsmanship.

🌐 **Website & Documentation:** [https://lcajigasm.github.io/lux/](https://lcajigasm.github.io/lux/)
(Spanish: [https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/)).
`.github/workflows/pages.yml` deploys `site/` to GitHub Pages on every push to `main`.

User guides: [docs/guide/en/](docs/guide/en/) · [docs/guide/es/](docs/guide/es/).
What works per platform: [docs/STATUS.md](docs/STATUS.md) (macOS is the only
fully verified platform today). Doc index: [docs/README.md](docs/README.md).

Unlike web-based or Electron editors, Lux compiles directly to native machine code with hardware-accelerated WGPU rendering. It incorporates an in-process Git engine (`gix`), an integrated PTY terminal (`portable-pty`), a non-blocking Language Server Protocol client (`async-lsp`), tree-sitter incremental syntax highlighting, and sandboxed WebAssembly plugins (`wasmtime`).

Target platforms, in order: **macOS**, **Windows**, **Linux**, then **iPadOS/iOS**, then **Android**.

All screenshots in this README and on the website are real Retina (`@2x`) PNGs captured directly from the compiled `lux` binary.

![Lux Dark workspace editing Rust source with floating sidebar and capsule tabs](docs/screenshots/editor.png)

![Lux Light workspace with alabaster paper canvas and luminous elevated chrome](docs/screenshots/editor-light.png)

![Lux Spotlight Theme Picker showcasing 20 redesigned themes](docs/screenshots/theme-picker.png)

![Lux Command Palette with Codicons and keyboard shortcut keycaps](docs/screenshots/palette.png)

![Lux two-column split layout with independent viewports and minimaps](docs/screenshots/split.png)

---

## Downloads

Lux is a macOS editor first. Linux packages are also built and published in CI; Windows builds from source via `scripts/package-msi.ps1`.

### Install on macOS (Recommended)

Install via Homebrew Cask (automatically tracks the latest signed & notarized universal release):

```bash
brew install --cask lcajigasm/tap/lux
```

Or download `lux-macos-universal.dmg` directly from [GitHub Releases](https://github.com/lcajigasm/lux/releases/latest):

- Contains `Lux.app` (bundle id `dev.lux.editor`), a **Universal Binary** (Apple Silicon `arm64` + Intel `x86_64`), all **8 bundled OFL developer fonts**, and **20 curated themes**.
- **Developer ID signed** with hardened runtime and **Apple notarized** — opens cleanly on macOS without clearing quarantine.
- Includes the `lux` CLI (`Contents/SharedSupport/bin/lux`); run `Install 'lux' Command` from the Command Palette or Tools menu to link it onto `PATH` (`lux .` opens the current folder). See [docs/macos-parity.md](docs/macos-parity.md).

### Release Assets

| Asset | Platform & Details |
|---|---|
| `lux-macos-universal.dmg` | Signed & Apple-notarized Universal macOS disk image (`arm64` + `x86_64`) |
| `lux-linux-x86_64`, `lux-linux-amd64.deb` | Linux `x86_64` binary & Debian package (requires `libfontconfig1`, `libegl1`, `xkbcommon`, X11/Wayland) |
| `SHA256SUMS` | SHA-256 verification digests for every published release asset |
| `lux-windows-x86_64.msi` | Built outside CI via `scripts/package-msi.ps1` |

See [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/STATUS.md](docs/STATUS.md) for current platform coverage.

---

## Highlights & Features

### 🎨 macOS-Award × IDE Theme System & Native Chrome
- **20 Redesigned Themes ([ADR 0025](docs/adr/0025-macos-award-ide-theme-system.md))**:
  - Flagship **Lux Dark** (`#14161D` obsidian slate, `#E4E7F0` crisp ink, `#E8AF48` warm amber-gold accent), paired with **Lux Light** (`#F7F6F2` alabaster paper, `#1D2028` ink, `#A45704` amber-bronze accent) and **Lux High Contrast**.
  - 17 refined classic & community themes: **Monokai**, **Mariana**, **Breakers**, **Celeste**, **One Dark**, **Dracula**, **Solarized Dark**, **Solarized Light**, **Nord**, **Gruvbox**, **Tokyo Night**, **Catppuccin**, **Catppuccin Latte**, **GitHub Dark**, **GitHub Light**, **Ayu**, and **Rosé Pine**.
  - Every theme passes strict OKLCH/APCA/WCAG contrast gates (body ≥ 9.5:1, APCA `|Lc|` ≥ 75, every core syntax token ≥ 4.5:1, tight perceptual lightness spread `ΔL ≤ 0.165`) and supports `"workbench.colorTheme": "system"` to follow macOS Dark/Light appearance.
- **Native macOS Chrome ([ADR 0023](docs/adr/0023-ui-redesign-and-codicons.md), [ADR 0024](docs/adr/0024-macos-chrome-and-one-chrome-rule.md))**: Floating rounded file-tree sidebar, polarity-aware capsule tabs, Spotlight-style floating pickers, macOS grouped Settings cards, and bundled Microsoft Codicons across every surface.
- **Live Theme Picker (`Color Theme`)**: Real-time instant theme preview with 4-chip swatches.
- **Distraction Free Mode (`Shift+F11` / `Cmd+Ctrl+Shift+F`)**: Clean fullscreen writing mode with centered text column, hiding tab bar, status bar, sidebar, minimap, and gutters.

### 🔤 8 Bundled Developer Fonts Ready Out of the Box
- Ships **8 unmodified SIL OFL 1.1 developer monospace fonts** ([ADR 0020](docs/adr/0020-bundled-developer-fonts.md), [ADR 0026](docs/adr/0026-expanded-developer-fonts.md)) — selectable directly from Settings (`Cmd+,`) with a live ligature & glyph preview (`0O 1lI -> != =>`) and zero manual installation:
  - **JetBrains Mono** (`calt` ligatures)
  - **Fira Code** (`calt` ligatures)
  - **Geist Mono** (Swiss neo-grotesque)
  - **Monaspace Neon** (`calt` texture healing)
  - **IBM Plex Mono**
  - **Source Code Pro**
  - **Cascadia Code** (`calt` ligatures)
  - **Intel One Mono** (engineered for low-vision & developer legibility)
- Plus native **`system`** (`SF Mono` / `Menlo` on macOS) as the zero-overhead default. Only the active font is loaded, off the UI thread.

### ⚡ Sublime Text 3 Editing & Multi-Cursor Ergonomics
- **Quick Add Next Occurrence (`Cmd+D` / `Ctrl+D`)**: Selects word under cursor or appends the next identical match as an independent cursor.
- **Skip Occurrence (`Cmd+K, Cmd+D`)**: Deselects the current match and advances to the next occurrence.
- **Select All Occurrences (`Ctrl+Cmd+G` / `Alt+F3`)**: Instantly creates cursors across all matching occurrences in the buffer.
- **Split Selection into Lines (`Cmd+Shift+L` / `Ctrl+Shift+L`)**: Splits multi-line selections into individual line-end cursors.
- **Column / Rectangular Selection (`Option+Drag` / `Alt+Drag`)**: Pixel-accurate vertical column cursor placement; extend cursors vertically via `Cmd+Option+Up/Down`.
- **Parallel Multi-Cursor Clipboard**: Copying $N$ lines with $N$ cursors pastes line $i$ into cursor $i$ rather than duplicating all lines at each cursor.
- **Smart Selection Expansion (`Cmd+L`, `Cmd+Shift+Space`)**: Expand selection to line (`Cmd+L`), or expand to enclosing scope / delimiters (`Cmd+Shift+Space`).
- **Line Manipulation**:
  - Swap line up / down (`Cmd+Ctrl+Up/Down` or `Ctrl+Shift+Up/Down`).
  - Duplicate line / selection (`Cmd+Shift+D` / `Ctrl+Shift+D`).
  - Join lines (`Cmd+J` / `Ctrl+J`) with whitespace collapse.
  - Delete line (`Cmd+Shift+K` / `Ctrl+Shift+K`) without altering clipboard.
- **Code Folding**: Gutter disclosure chevrons, folded inline pills (`⋯`), fold current block (`Cmd+Option+[`), unfold (`Cmd+Option+]`), and fold by level (`Cmd+K, Cmd+1..5`).
- **Auto-Pairs & Delimiter Navigation**: Auto-closing pairs (`()`, `[]`, `{}`, `""`, `''`), smart step-over, selection wrapping, and bracket jump (`Ctrl+M`).
- **Clean Whitespace on Save**: Automated trailing whitespace trimming with active cursor line protection (`editor.trimTrailingWhitespacePreserveCursor`) and trailing newline enforcement.

### 🧭 Navigation & Project Search
- **Goto Anything (`Cmd+P` / `Ctrl+P`)**: Instant fuzzy file matching with real-time transient buffer preview.
  - `:line[:col]` jump to exact line and column (e.g., `main.rs:120:15`).
  - `@symbol` filter functions, structs, and symbols within the active file.
  - `#term` jump to occurrences within the file.
- **Goto Symbol in Project (`Cmd+Shift+R`)**: Workspace-wide background symbol index covering all project roots.
- **Bookmarks (`Cmd+F2`)**: Gutter ribbons, sequential cycling (`F2` / `Shift+F2`), and multi-cursor selection of all bookmarks (`Option+F2`).
- **Interactive Find & Replace (`Cmd+F` / `Cmd+H`)**: In-buffer regex search bar, case sensitivity, whole word, match counter, and minimap match indicators.
- **Project Find in Files (`Cmd+Shift+F`)**: Ripgrep-powered workspace grep streaming matches into an interactive, editable "Find Results" virtual buffer with `F4` jump-to-source navigation.

### 📐 Multi-Pane Split Layouts
- **Preconfigured Grid Layouts (`Cmd+Option+1..5`)**:
  - 1 Column (Single view)
  - 2 Columns (Vertical split)
  - 3 Columns
  - 2 Rows (Horizontal split)
  - 2x2 Grid (4-pane quadrant)
- **Pane Management**: Navigate between groups (`Ctrl+1..4`), move tabs across groups (`Ctrl+Shift+1..4`), and resize with draggable pane dividers.
- **Windows / Linux**: the keymap binds two columns to `Alt+Shift+2` and two rows to `Alt+Shift+8`. `Ctrl+Alt+2` is an extra split-right chord. AltGr text (for example `€`) is still inserted.

### 🧩 Extensible Snippets & Keyboard Macros
- **Sublime Text Snippets**: Supports native `.sublime-snippet` XML and JSON formats. Interactive tabstop navigation (`Tab` / `Shift+Tab`), placeholder defaults (`${1:default}`), and real-time synchronized mirror fields.
- **Snippet Picker (`Cmd+Option+S`)**: Fuzzy searchable popup showing triggers, descriptions, and syntax scopes.
- **Keyboard Macros**:
  - Record macro (`Ctrl+Q`) with `● Recording Macro` status bar indicator.
  - Multi-cursor playback (`Cmd+Shift+Q`).
  - Sublime `.sublime-macro` JSON schema compatibility; save macros to `~/.lux/macros/`.

### 🛠️ Developer Tooling & Deep Integration
- **In-Process Git (`lux-git`)**: Native `gix` integration (zero shell-out overhead). Real-time gutter change indicators, floating diff hunk cards, inline stage/revert actions, and 3-way merge conflict resolution.
- **LSP Client (`lux-lsp`)**: Non-blocking language server integration with theme-adapted diagnostic squiggles, autocompletion popup, viewport-clamped markdown hover info, Go to Definition (`F12`), Find References (`Shift+F12`), and Problems dock.
- **Integrated PTY Terminal (`lux-term`)**: Native theme-aware terminal panel (`Cmd+\``) with ANSI 256/truecolor support, capsule shell tabs, background tasks panel with cancellation, and clickable compiler error jump links.
- **Build System Runner**: Build (`Cmd+B`), Build With... (`Cmd+Shift+B`), automatic detection for Cargo, `package.json`, and custom build definitions, streaming output, and error navigation (`F4`/`Shift+F4`).
- **Sandboxed WASM Plugins (`lux-plugin`)**: Wasmtime Component Model host with fuel consumption caps, memory quotas, and explicit user permission prompts.
- **Accessibility**: AccessKit node hierarchy with VoiceOver live announcer (`ANNOUNCER_ID`), and F6 focus ring navigation.
- **Workspace Projects**: `.sublime-project` and `.lux-project` multi-root workspace support with Quick Switch Project (`Cmd+Ctrl+P`).
- **Settings & Importers**: Native Settings page (`Cmd+,`) backed by layered JSONC configuration (`~/.config/lux/settings.json`) with hot-reload and import from VS Code or Sublime Text user settings.

---

## Keyboard Shortcuts Quick Reference

| Action | macOS Shortcut | Windows / Linux Shortcut |
|---|---|---|
| **Goto Anything** | `Cmd+P` | `Ctrl+P` |
| **Command Palette** | `Cmd+Shift+P` | `Ctrl+Shift+P` |
| **Settings** | `Cmd+,` | `Ctrl+,` |
| **Goto Symbol in Project** | `Cmd+Shift+R` | `Ctrl+Shift+R` |
| **Quick Add Next Occurrence** | `Cmd+D` | `Ctrl+D` |
| **Skip Occurrence** | `Cmd+K, Cmd+D` | `Ctrl+K, Ctrl+D` |
| **Select All Occurrences** | `Ctrl+Cmd+G` | `Alt+F3` |
| **Split Selection into Lines** | `Cmd+Shift+L` | `Ctrl+Shift+L` |
| **Column Selection** | `Option+Drag` | `Alt+Drag` |
| **Swap Line Up / Down** | `Cmd+Ctrl+Up / Down` | `Ctrl+Shift+Up / Down` |
| **Duplicate Line / Selection** | `Cmd+Shift+D` | `Ctrl+Shift+D` |
| **Join Lines** | `Cmd+J` | `Ctrl+J` |
| **Delete Line** | `Cmd+Shift+K` | `Ctrl+Shift+K` |
| **Fold / Unfold Code** | `Cmd+Option+[ / ]` | `Ctrl+Shift+[ / ]` |
| **Toggle Bookmark** | `Cmd+F2` | `Ctrl+F2` |
| **Next / Previous Bookmark** | `F2` / `Shift+F2` | `F2` / `Shift+F2` |
| **Select All Bookmarks** | `Option+F2` | `Alt+F2` |
| **Find in Buffer** | `Cmd+F` | `Ctrl+F` |
| **Replace in Buffer** | `Cmd+Option+F` / `Cmd+H` | `Ctrl+H` |
| **Find in Files (Project)** | `Cmd+Shift+F` | `Ctrl+Shift+F` |
| **Next / Prev Build/Find Match** | `F4` / `Shift+F4` | `F4` / `Shift+F4` |
| **Layout 1 / 2 / 3 / 4 / Grid** | `Cmd+Option+1..5` | `Alt+Shift+1..5` |
| **Focus Pane Group** | `Ctrl+1..4` | `Ctrl+1..4` |
| **Build Default / Build With** | `Cmd+B` / `Cmd+Shift+B` | `Ctrl+B` / `Ctrl+Shift+B` |
| **Record / Playback Macro** | `Ctrl+Q` / `Cmd+Shift+Q` | `Ctrl+Q` / `Ctrl+Shift+Q` |
| **Insert Snippet** | `Cmd+Option+S` | `Ctrl+Alt+S` |
| **Distraction Free Mode** | `Shift+F11` / `Cmd+Ctrl+Shift+F` | `Shift+F11` |
| **Toggle Terminal** | `Cmd+\`` | `Ctrl+\`` |
| **Cycle Focus Ring** | `F6` / `Shift+F6` | `F6` / `Shift+F6` |

---

## Performance Targets & Measured Benchmarks

Performance in Lux is treated as a core correctness requirement verified continuously in CI:

| Metric | Budget Target | Measured Status |
|---|---|---|
| **Cold Startup Time** | $< 150\text{ ms}$ | **~62 ms** (Apple Silicon) |
| **Key-to-Pixel Input Latency** | $< 8\text{ ms}$ | **~0.84 ms p99** (120 Hz ProMotion supported) |
| **Memory Footprint (Base RSS)** | $< 50\text{ MB}$ | **~28 MB** (Empty window with chrome) |
| **Memory on 100 MB File** | $< 3\times\text{ file size}$ | **~1.6× file size** (Rope chunking) |
| **Background CPU Idle** | $0.0\%\text{ CPU}$ | **0.0% CPU** (Purely event-driven, zero polling) |

---

## Building from Source

### Prerequisites
- **Rust Toolchain**: Rust 1.97+ (see [`rust-toolchain.toml`](rust-toolchain.toml))
- **Platform Dependencies**:
  - macOS: Xcode Command Line Tools (`xcode-select --install`)
  - Linux: `pkg-config`, `libasound2-dev`, `libwayland-dev`, `libxkbcommon-dev`
  - Windows: Visual Studio Build Tools with C++ toolchain

### Build Commands

```bash
# Clone repository
git clone https://github.com/lcajigasm/lux.git
cd lux

# Build in release mode
cargo build --release

# Run Lux
cargo run -p lux --release -- [file_or_directory]

# Execute full test suite (880+ unit and integration tests)
cargo test --workspace

# Run complete quality pipeline (formatting, clippy, tests, cargo-deny, architecture limits, core isolation)
cargo run -p xtask
```

### Packaging Release Artifacts

To produce a local release tree or native macOS `.dmg` and `.app` bundle:

```bash
./scripts/package.sh dist/lux
```

---

## Architectural Principles & Quality Rules

Lux is built according to strict architectural guidelines defined in [`CLAUDE.md`](CLAUDE.md):

1. **Nothing Simulated**: Every button, shortcut, menu item, and command connects to a complete, verifiable implementation. No stubs or mock bypasses.
2. **Core Isolation**: `lux-core` and domain crates have zero UI or graphics dependencies, enforced by [`scripts/check-core-isolation.sh`](scripts/check-core-isolation.sh).
3. **Strict Limits**: No file may exceed 600 lines, and no struct may exceed 25 fields, enforced by [`scripts/check-limits.sh`](scripts/check-limits.sh).
4. **Event-Driven Architecture**: Zero polling loops. Native file-system events, OS process hooks, and cross-thread channels wake the UI thread only when necessary.
5. **No I/O on UI Thread**: All disk I/O, ripgrep searches, git computations, and LSP communications execute on dedicated background worker threadpools.

### Workspace Crates

- [`crates/lux-core`](crates/lux-core): Text buffer rope model, transactions, selections, bookmarks, folding, and edits.
- [`crates/lux-render`](crates/lux-render): Hardware-accelerated text layout and WGPU rendering primitives.
- [`crates/lux-syntax`](crates/lux-syntax): Tree-sitter incremental parsing, scope highlighting, and theme definitions.
- [`crates/lux-workspace`](crates/lux-workspace): Multi-root workspaces, non-polling filesystem watcher, and project symbol indexing.
- [`crates/lux-git`](crates/lux-git): In-process Git engine powered by `gix`.
- [`crates/lux-lsp`](crates/lux-lsp): Non-blocking asynchronous Language Server Protocol client.
- [`crates/lux-term`](crates/lux-term): Native pseudo-terminal (PTY) emulation and shell integration.
- [`crates/lux-plugin`](crates/lux-plugin): Sandboxed WebAssembly Component Model plugin host (`wasmtime`).
- [`crates/lux-ui`](crates/lux-ui): Editor UI widgets, minimap, file tree, search bars, modals, AccessKit accessibility, and polarity-aware theme system.
- [`crates/lux-platform`](crates/lux-platform): Cross-platform windowing, input events, and clipboard abstractions.
- [`crates/lux-config`](crates/lux-config): JSONC configuration schema, hot-reloader, and settings migration.
- [`crates/lux-pack`](crates/lux-pack): Zero-telemetry crash reporting and Ed25519 update verification.
- [`crates/lux`](crates/lux): Main desktop entrypoint orchestrating all subsystem controllers.

---

## Privacy & Core Philosophy

In accordance with [`docs/NON-GOALS.md`](docs/NON-GOALS.md), Lux guarantees:
- **Zero Telemetry**: No tracking, phone-home requests, or analytics.
- **Zero Integrated LLM/Cloud Bloat**: No embedded chat widgets, forced AI autocomplete, or background cloud dependencies.
- **Zero In-Editor Debugger (DAP)**: Focused exclusively on high-performance code editing.
- **Local-First Plugins**: All plugins execute locally inside sandboxed WebAssembly containers without remote centralized marketplaces.

---

## License

Dual-licensed under either **MIT License** or **Apache License, Version 2.0** (see [`Cargo.toml`](Cargo.toml)), at your option.
