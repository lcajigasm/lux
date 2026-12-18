# Install Lux

Version covered: **1.10.0**. macOS is the only fully tested platform; see
[STATUS.md](../../STATUS.md). Website: [https://lcajigasm.github.io/lux/](https://lcajigasm.github.io/lux/).

## macOS (recommended)

### Homebrew Cask

Tracks the latest signed and notarized universal release:

```bash
brew install --cask lcajigasm/tap/lux
```

After a release, the [tap workflow](https://github.com/lcajigasm/homebrew-tap/actions/workflows/update.yml)
checks the signed DMG before updating the cask. Run `brew update`, then
compare the version in `brew info --cask lcajigasm/tap/lux` with
`brew list --cask --versions lux` and the latest stable GitHub release.
If the cask still lists an earlier version, check the workflow before upgrading.

### DMG

Download `lux-macos-universal.dmg` from
[GitHub Releases](https://github.com/lcajigasm/lux/releases/latest).

- Universal Binary (`arm64` + `x86_64`)
- Bundle id `dev.lux.editor`
- Developer ID signed, hardened runtime, Apple notarized
- Eight bundled OFL fonts and twenty themes
- CLI at `Contents/SharedSupport/bin/lux`; run **Install 'lux' Command** from
  the Command Palette or Tools menu to put `lux` on `PATH` (`lux .` opens the
  current folder). See [macos-parity.md](../../macos-parity.md).

## Upgrade or roll back on macOS

Save your work, quit Lux and copy `~/.config/lux/` to a separate backup.
For a Homebrew installation run `brew upgrade --cask lcajigasm/tap/lux`.
For a manual installation download the signed DMG for the desired version
from [Releases](https://github.com/lcajigasm/lux/releases) and verify its
SHA-256 against that release. Keep a copy of the old app before replacing it.
To roll back a manual installation, quit Lux and restore the old app. Test
with a copy of your project before restoring any incompatible settings.
Open Settings with **⌘,** to choose a keymap. Reinstall the CLI from the
command palette if the application path changed.

## Linux

CI publishes `lux-linux-x86_64` and `lux-linux-amd64.deb`. Runtime needs include
`libfontconfig1`, `libegl1`, `xkbcommon`, and X11 or Wayland.

Linux is not fully behavior-tested; treat desktop use as best-effort until
STATUS marks it otherwise.

Verify downloads with `SHA256SUMS` from the same release.

## Windows

No CI-published MSI in the usual release set. Build locally with
`scripts/package-msi.ps1`. Windows desktop behavior is not fully tested.

## Build from source

### Prerequisites

- Rust **1.97+** ([`rust-toolchain.toml`](../../../rust-toolchain.toml))
- macOS: Xcode Command Line Tools (`xcode-select --install`)
- Linux: `pkg-config`, `libasound2-dev`, `libwayland-dev`, `libxkbcommon-dev`
- Windows: Visual Studio Build Tools with a C++ toolchain

### Commands

```bash
git clone https://github.com/lcajigasm/lux.git
cd lux
cargo build --release
cargo run -p lux --release -- [file_or_directory]
cargo test --workspace
cargo run -p xtask
```

Local release tree / macOS package:

```bash
./scripts/package.sh dist/lux
```

## Related

- [STATUS.md](../../STATUS.md) — what works per platform
- [Keyboard shortcuts](shortcuts.md)
- [Settings](settings.md)
