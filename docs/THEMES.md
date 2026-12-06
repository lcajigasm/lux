# Bundled color themes

Monokai stays the default (`workbench.colorTheme` is `monokai`). The other
files in `themes/` are the same `.sublime-color-scheme` format, parsed by
`color_scheme::parse_scheme`. Each file uses Lux's short scope names. The
hex values are the published palette of the project named below, not a
copy of that project's theme JSON.

A drop-in file in the user config `themes/` directory is loaded the same
way and overrides a bundled name.

The palette has one `Color Theme` command. It opens the theme picker.
Arrow keys preview the highlighted theme on the open editor. Escape
restores the theme that was active when the picker opened and does not
write `settings.json`. Enter confirms it and writes
`workbench.colorTheme`. The Settings color-theme menu is the same list.
Each bundled name in that menu draws four chips: background, foreground,
accent, and the keyword color.

## Chrome

A theme is three colors as far as the chrome goes: `background`,
`foreground` and `accent`. Every surface around the editor comes from
`lux_ui::theme::derived_chrome` (ADR 0024). The bundled files name no
surface. A file in the user `themes/` directory may still set `sidebar`,
`tab_bar`, `tab_inactive`, `status_bar`, `panel`, `panel_input`,
`panel_row`, `border` or `gutter`.

## Sources

| Theme | File | Source | Copyright | License |
| --- | --- | --- | --- | --- |
| Monokai | `themes/Monokai.sublime-color-scheme` | [VS Code theme-monokai](https://github.com/microsoft/vscode/tree/main/extensions/theme-monokai) | Microsoft Corporation | MIT. See `themes/NOTICE.md`. |
| One Dark | `themes/One Dark.sublime-color-scheme` | [atom/one-dark-syntax](https://github.com/atom/one-dark-syntax) `styles/colors.less` | Copyright (c) 2014 GitHub Inc. | MIT |
| Dracula | `themes/Dracula.sublime-color-scheme` | [dracula/dracula-theme](https://github.com/dracula/dracula-theme) | Copyright (c) 2018 Dracula Theme | MIT |
| Solarized Dark, Solarized Light | `themes/Solarized Dark.sublime-color-scheme`, `themes/Solarized Light.sublime-color-scheme` | [altercation/solarized](https://github.com/altercation/solarized) | Copyright (c) 2011 Ethan Schoonover | MIT |
| Nord | `themes/Nord.sublime-color-scheme` | [nordtheme/nord](https://github.com/nordtheme/nord) | Copyright (c) Sven Greb | MIT |
| Gruvbox | `themes/Gruvbox.sublime-color-scheme` | [morhetz/gruvbox](https://github.com/morhetz/gruvbox) | Copyright (c) 2014 Pavel Pertsev | MIT |
| Tokyo Night | `themes/Tokyo Night.sublime-color-scheme` | [enkia/tokyo-night-vscode](https://github.com/enkia/tokyo-night-vscode) | Copyright (c) enkia | MIT |
| Catppuccin, Catppuccin Latte | `themes/Catppuccin.sublime-color-scheme`, `themes/Catppuccin Latte.sublime-color-scheme` | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) Mocha and Latte | Copyright (c) 2021 Catppuccin | MIT |
| GitHub Dark, GitHub Light | `themes/GitHub Dark.sublime-color-scheme`, `themes/GitHub Light.sublime-color-scheme` | [primer/github-vscode-theme](https://github.com/primer/github-vscode-theme) | Copyright (c) GitHub, Inc. | MIT |
| Ayu | `themes/Ayu.sublime-color-scheme` | [ayu-theme/ayu-colors](https://github.com/ayu-theme/ayu-colors) dark | Copyright (c) Dempfi | MIT |
| Rose Pine | `themes/Rose Pine.sublime-color-scheme` | [rose-pine/rose-pine](https://github.com/rose-pine/rose-pine) | Copyright (c) 2021 Rosé Pine | MIT |

Catppuccin Latte is the light palette of the same MIT project as the
Catppuccin (Mocha) file. Rose Pine is included because it is a widely used
editor theme and its repository is MIT.

## Selection

`bundled_selections_clear_the_editor` composites `globals.selection` over
`globals.background` and requires WCAG contrast of at least 1.30:1
(`lux_ui::SELECTION_CONTRAST_MIN`). Sublime Monokai `#49483E` on `#272822`
is 1.61. The same RGB with alpha `88` paints 1.28 and fails the gate.
VS Code Monokai `editor.selectionBackground` `#878b9180` paints about 2.13.
Monokai ships the opaque Sublime color. Gruvbox uses palette `bg2`
`#504945` instead of `bg1`, which sat on the editor the same way.
Solarized Dark `#1C4650` and Solarized Light `#D4CEBE` step off the
current-line well (`#073642` / `#eee8d5`) so the selection is a different
band from the line highlight.

Monokai Pro is proprietary and is not included. The 2006 `Monokai.tmTheme`
has no license that allows redistribution, so it is not vendored.
