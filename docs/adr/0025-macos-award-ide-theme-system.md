# 0025. macOS-award × IDE theme redesign, polarity-aware chrome, and Lux Dark default

## Status

Accepted, 2026-12-07. Supersedes the default theme choice (`monokai`) and
amends decision 1 of [ADR 0024](0024-macos-chrome-and-one-chrome-rule.md)
(light-mode chrome derivation). Decisions 2–7 of ADR 0024 and decisions 1–2
of [ADR 0023](0023-ui-redesign-and-codicons.md) stand.

## Context

Auditing all 20 themes shipped in Lux (7 built-in presets and 14 bundled
`.sublime-color-scheme` files) against modern macOS design craft (App Store
Mac App of the Year winners **Things 3**, **Essayist**, **Adobe Lightroom**,
**Photomator**, **Craft**, **Fantastical** and Apple Design Award standouts
such as **Play**, **Bear**, **Ulysses**, **Pixelmator Pro**, and **Panic
Nova**, alongside macOS Sequoia/Tahoe HIG) and modern developer IDE color
ergonomics (Zed, VS Code, JetBrains, Ghostty, OKLCH perceptual uniformity,
and APCA contrast) surfaced structural problems:

1. **Outdated default visual identity.** Lux defaulted to 2006 Monokai
   (`#272822` murky olive with `#F92672` neon magenta accent failing WCAG AA
   at `3.93:1`), while Lux's own signature `Lux Dark` theme borrowed its
   syntax table from Tokyo Night and used a translucent amber selection
   that flattened to dark brown over the editor and cards.
2. **Inverted light-mode elevation.** `derived_chrome` moved light surfaces
   monotonically toward black (`panel` darker than the page, `panel_input`
   cards darker still), painting dingy grey settings cards and Spotlight
   pickers on a lighter backdrop — the exact opposite of macOS System
   Settings, Things 3, Craft, and Essayist, where luminous paper cards float
   over softly recessed tinted backdrops.
3. **Syntax contrast and perceptual imbalance.** Across the 20 themes,
   multiple core tokens failed WCAG AA (Catppuccin Latte `2.31:1`, Solarized
   Light `2.93:1`, Celeste `3.03:1`, Rose Pine `3.38:1`, Mariana `3.62:1`,
   Monokai `3.93:1`), comments dropped to near-invisible contrast (One Dark
   `2.32:1`, Nord `2.43:1`, Solarized Light `2.48:1`, Tokyo Night `2.76:1`),
   selections in built-in themes fell below the `1.30:1` floor (Lux Light
   `1.23:1`, Breakers `1.13:1`, Celeste `1.13:1`), Solarized Dark body text
   scored APCA `Lc 39.5`, and punctuation shouted in bright cyan or purple.
4. **Hardcoded renderer colors.** The integrated terminal painted hardcoded
   light-grey ink (`[0.88, 0.88, 0.92]`) invisible on light themes, matching
   bracket underlines hardcoded amber, and the theme picker's fourth swatch
   painted raw translucent selection alpha instead of the keyword hue.

## Decision

1. **Promote redesigned `Lux Dark` as the flagship default theme.**
   `workbench.colorTheme` defaults to `"lux-dark"` (`Theme::LUX_DARK`), paired
   with its warm-alabaster daylight twin `Lux Light` (`system` tracks OS dark
   and light between the two) and WCAG AAA `Lux High Contrast`.
   - `Lux Dark` (`#14161D` obsidian slate, `#E4E7F0` moonlight ink, `#E8AF48`
     warm Lux amber-gold accent, `#2E374C` twilight sapphire selection) owns a
     bespoke, OKLCH-uniform (`ΔL = 0.094`) syntax palette where every core
     token exceeds `7.0:1` contrast.
   - `Lux Light` (`#F7F6F2` warm museum alabaster, `#1D2028` deep charcoal ink,
     `#A45704` burnished amber-bronze accent, `#B8D0EC` native macOS sky
     selection) unifies `lux-ui` and `lux-syntax` backgrounds and achieves
     `ΔL = 0.059` with every core token `>= 4.9:1`.
2. **Polarity-aware macOS chrome derivation (`derived_chrome`).**
   - **Dark mode**: surfaces step cleanly upward in lightness off the canvas
     (`panel` +40‰, `sidebar` +60‰, `panel_input` cards +100‰, `panel_row`
     +155‰, `border` +120‰).
   - **Light mode**: navigation and backdrops recess softly (`sidebar` -42‰,
     `panel` -52‰, `panel_row` -95‰, `border` -130‰), while floating cards
     and grouped settings cards (`panel_input`) elevate 850‰ toward crisp
     white (`#FFFFFF`).
   - Focused active tabs render as elevated luminous capsules with a whisper
     border in light mode and lifted rimmed capsules in dark mode.
3. **Redesigned quality gates across all 20 themes.** Every built-in and
   bundled theme preserves its recognizable heritage while passing enforced
   automated invariants:
   - Body contrast `>= 9.5:1` WCAG (`APCA |Lc| >= 75`)
   - Every core syntax token `>= 4.5:1` WCAG AA, tight OKLCH lightness band
     (`ΔL <= 0.165`)
   - Calmed structural punctuation/delimiters and legible comments (`>= 3.8:1`)
     and muted chrome (`>= 4.0:1`)
   - Accessible UI accent (`>= 4.5:1` on canvas)
   - Selection clearing `>= 1.45:1` over the editor canvas and `>= 1.30:1`
     over `line_highlight` without fading on load
4. **Theme-faithful chrome renderers.** The integrated terminal reads
   `theme.foreground`, `label_ink`, `hint_ink`, and `theme.accent`; bracket
   match underlines read `theme.accent`; and both theme pickers display the
   same four swatches (`background`, `foreground`, `accent`, `keyword`).

## Consequences

- Opening Lux out of the box presents an intentional, cohesive macOS-grade
  editor identity rather than an inherited 2006 palette.
- Every one of Lux's 20 themes — dark and light — passes WCAG AA on body
  text, accents, core syntax tokens, and all floating UI controls, and renders
  legibly in the integrated terminal.
- `scripts/theme_pixels.py` mirrors the polarity-aware `derived_chrome` rule
  and updated built-in palettes.
