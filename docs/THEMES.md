# Bundled color themes

Twenty themes ship with Lux. `Lux Dark` is the flagship default when a named
theme is chosen; `"workbench.colorTheme": "system"` (the macOS-oriented
default) switches automatically between `Lux Dark` and its daylight twin
`Lux Light`. `Lux High Contrast` is also built in. Lux ships four modernized
Sublime classics (`Monokai`, `Mariana`, `Breakers`, `Celeste`) and thirteen
redesigned community `.sublime-color-scheme` palettes in `themes/`, parsed
by `color_scheme::parse_scheme`.

User-facing theme and font guide: [guide/en/themes-fonts.md](guide/en/themes-fonts.md)
· [guide/es/themes-fonts.md](guide/es/themes-fonts.md).

Every theme in Lux — built-in and bundled — is engineered under the
macOS-award × IDE color system ([ADR 0025](adr/0025-macos-award-ide-theme-system.md)):

- **Body readability**: WCAG `>= 9.5:1` and APCA `|Lc| >= 75` on anti-halation
  tinted obsidian darks and glare-softened paper lights.
- **Perceptually uniform syntax**: every core syntax token clears WCAG AA
  (`>= 4.5:1`) within a tight OKLCH lightness band (`ΔL <= 0.165`).
- **Quiet scaffolding, legible context**: punctuation and delimiters recede,
  while comments (`>= 3.8:1`) and muted chrome (`>= 4.0:1`) remain readable.
- **Accessible accent & clear selections**: accents clear `>= 4.5:1` on the
  canvas; selections clear `>= 1.45:1` on the canvas and `>= 1.30:1` on
  `line_highlight`.

A drop-in file in the user config `themes/` directory is loaded the same way
and overrides a bundled name.

The palette has one `Color Theme` command. It opens the theme picker. Arrow
keys preview the highlighted theme on the open editor. Escape restores the
theme that was active when the picker opened and does not write
`settings.json`. Enter confirms it and writes `workbench.colorTheme`. Both
the theme picker and the Settings color-theme menu draw four chips per theme:
background, foreground, accent, and the keyword color.

## Chrome

A theme is three colors as far as the chrome goes: `background`, `foreground`,
and `accent`. Every surface around the editor comes from
`lux_ui::theme::derived_chrome` (ADR 0024, amended by ADR 0025):

- **Dark themes**: surfaces step smoothly upward in lightness from the canvas
  (`panel` +40‰, `sidebar` +60‰, floating cards `panel_input` +100‰,
  hover/selection `panel_row` +155‰, hairlines `border` +120‰).
- **Light themes**: navigation and backdrops recess softly (`sidebar` -42‰,
  `panel` -52‰, `panel_row` -95‰, hairlines `border` -130‰), while floating
  cards and grouped settings cards (`panel_input`) elevate 850‰ toward crisp
  white (`#FFFFFF`).

Bundled schemes name no chrome surface. A file in the user `themes/`
directory may still set `sidebar`, `tab_bar`, `tab_inactive`, `status_bar`,
`panel`, `panel_input`, `panel_row`, `border`, or `gutter`.

## Sources & Heritage

All 14 bundled `.sublime-color-scheme` files are original Lux adaptations
inspired by the MIT-licensed color families below, re-tuned in OKLCH/APCA for
macOS chrome harmony and strict WCAG AA compliance:

| Theme | File | Inspiration | Copyright | License |
| --- | --- | --- | --- | --- |
| Monokai | `themes/Monokai.sublime-color-scheme` | [VS Code theme-monokai](https://github.com/microsoft/vscode/tree/main/extensions/theme-monokai) | Microsoft Corporation | MIT. See `themes/NOTICE.md`. |
| One Dark | `themes/One Dark.sublime-color-scheme` | [atom/one-dark-syntax](https://github.com/atom/one-dark-syntax) | Copyright (c) 2014 GitHub Inc. | MIT |
| Dracula | `themes/Dracula.sublime-color-scheme` | [dracula/dracula-theme](https://github.com/dracula/dracula-theme) | Copyright (c) 2018 Dracula Theme | MIT |
| Solarized Dark, Solarized Light | `themes/Solarized Dark.sublime-color-scheme`, `themes/Solarized Light.sublime-color-scheme` | [altercation/solarized](https://github.com/altercation/solarized) | Copyright (c) 2011 Ethan Schoonover | MIT |
| Nord | `themes/Nord.sublime-color-scheme` | [nordtheme/nord](https://github.com/nordtheme/nord) | Copyright (c) Sven Greb | MIT |
| Gruvbox | `themes/Gruvbox.sublime-color-scheme` | [morhetz/gruvbox](https://github.com/morhetz/gruvbox) | Copyright (c) 2014 Pavel Pertsev | MIT |
| Tokyo Night | `themes/Tokyo Night.sublime-color-scheme` | [enkia/tokyo-night-vscode](https://github.com/enkia/tokyo-night-vscode) | Copyright (c) enkia | MIT |
| Catppuccin, Catppuccin Latte | `themes/Catppuccin.sublime-color-scheme`, `themes/Catppuccin Latte.sublime-color-scheme` | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) Mocha and Latte | Copyright (c) 2021 Catppuccin | MIT |
| GitHub Dark, GitHub Light | `themes/GitHub Dark.sublime-color-scheme`, `themes/GitHub Light.sublime-color-scheme` | [primer/github-vscode-theme](https://github.com/primer/github-vscode-theme) | Copyright (c) GitHub, Inc. | MIT |
| Ayu | `themes/Ayu.sublime-color-scheme` | [ayu-theme/ayu-colors](https://github.com/ayu-theme/ayu-colors) dark | Copyright (c) Dempfi | MIT |
| Rose Pine | `themes/Rose Pine.sublime-color-scheme` | [rose-pine/rose-pine](https://github.com/rose-pine/rose-pine) | Copyright (c) 2021 Rosé Pine | MIT |

## Selection

`bundled_selections_clear_the_editor` and
`bundled_selections_clear_the_current_line_highlight` composite
`globals.selection` over both `globals.background` (requiring `>= 1.45:1`)
and `globals.line_highlight` (requiring `>= 1.30:1`,
`lux_ui::SELECTION_CONTRAST_MIN`). Every built-in and bundled theme clears
both gates out of the box.

Monokai Pro is proprietary and is not included. The 2006 `Monokai.tmTheme`
has no license that allows redistribution, so it is not vendored.
