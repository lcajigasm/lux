# macOS parity

Lux's product focus is macOS. Linux and Windows stay available and are
secondary. This table compares the desktop shell with Sublime Text, VS Code,
and Zed. Per [STATUS.md](STATUS.md), **macOS is the only fully tested
platform**; shell features below are verified there unless noted.

| Capability | Sublime | VS Code | Zed | Lux | Verification |
|---|---|---|---|---|---|
| Standard Cmd shortcuts (save, find, palette, goto) | yes | yes | yes | Sublime keymap binds Cmd on macOS (`crates/lux-config/keymaps/sublime.jsonc`) | Verified on macOS (STATUS) |
| Native menu bar | yes | yes | yes | AppKit menu in `crates/lux/src/menu/macos.rs` | Verified on macOS (STATUS / desktop integration) |
| Cmd+P / Cmd+Shift+P | Cmd+P / Cmd+Shift+P | same | Cmd+P / Cmd+Shift+P | Goto Anything and the command palette | Verified on macOS (STATUS Navigation) |
| Multi-cursor | yes | yes | yes | In the shell (Cmd+D, column select) | Verified on macOS (STATUS Core editing) |
| Minimap | yes | yes, optional | optional | In the shell (`crates/lux/src/minimap.rs`), toggle from the view menu | Verified on macOS (STATUS Navigation) |
| Light / dark follows the system | yes | `window.autoDetectColorScheme` | yes | `workbench.colorTheme` default `system` maps a platform scheme to Lux Dark or Lux Light. A named theme wins | Verified on macOS; mapping unit-tested |
| SF Mono, then Menlo | SF Mono / Menlo | editor font, often Menlo | similar | Candidate list tries SF Mono paths, then Menlo, then Monaco | Verified on macOS; order unit-tested |
| Retina / HiDPI | yes | yes | yes | `NSHighResolutionCapable` and `scale_factor` on layout | Verified on macOS (Retina screenshots / STATUS Rendering) |
| Inertial trackpad scroll | yes | yes | yes | Precise wheel events are physical pixels on both axes. macOS momentum is more of those events | Verified on macOS; scroll math unit-tested |
| Tabs | yes | yes | yes | Tab strip in the shell | Verified on macOS (STATUS Navigation) |
| Open from Finder / `lux .` | yes | yes | yes | `lux .` opens the folder. `Info.plist` lists `public.folder` | `lux .` verified; Finder "Open With" still release-pipeline sensitive |
| Native window, traffic lights | yes | yes | yes | winit decorated window (close, minimize, zoom). No custom titlebar | Verified on macOS |

## What changed in this pass

These are the gaps a Linux VM can implement and test:

1. **SF Mono before Menlo.** The loader looks at `SFNSMono.ttf`,
   `Supplemental/SF-Mono-Regular.otf`, and `/Library/Fonts/SF-Mono-Regular.otf`
   before Menlo.
2. **System appearance.** `PlatformEvent::ColorSchemeChanged` and the
   window's current scheme select Lux Light or Lux Dark while the setting
   is `system` or `auto`. The new default setting is `system`. An explicit
   theme (including the theme picker) stops following the OS.
3. **Editor clear color.** Text subpixel compositing uses
   `chrome.theme.background` instead of a hardcoded Lux Dark color, including
   after a theme change and on resize.
4. **Trackpad scroll.** Pixel deltas move `scroll_x` and `scroll_y` in
   physical pixels (winit already converts macOS points, including the
   momentum phase). Line deltas still scale by `LINE_HEIGHT * scale_factor`.
5. **`lux .`.** A directory argument opens the workspace. The folder test
   checks the sidebar.

## Signing and notarization

Release packaging still depends on Apple tooling and secrets on a Mac runner:
Developer ID `codesign`, Apple `notarytool` / `stapler`, `spctl` and
`syspolicy_check` Gatekeeper verification, `hdiutil`, and the universal `lipo`
binary. Published universal DMGs are signed and notarized when the release
workflows succeed; local ad-hoc builds are for development only.

`scripts/package-macos.sh` builds the universal image when both
`aarch64-apple-darwin` and `x86_64-apple-darwin` standard libraries are
installed. Release workflows (`.github/workflows/release-pr.yml`,
`.github/workflows/release-macos.yml`, and `.github/workflows/release.yml` on
manual tag push) set `LUX_REQUIRE_SIGNING=1`, load the Developer ID certificate
and App Store Connect API key via `scripts/setup-macos-signing.sh`, sign both
`Lux.app` (with hardened runtime and secure timestamp) and the `.dmg`, notarize
and staple both, and run `scripts/verify-macos-dmg.sh` before publishing. Local
builds without `MACOS_SIGN_IDENTITY` stay ad-hoc signed for development.
