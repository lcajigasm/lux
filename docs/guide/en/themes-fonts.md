# Themes and fonts

Lux **1.10.0** ships **20** color themes and **8** bundled developer fonts.
Theme and font UI is verified on macOS ([STATUS.md](../../STATUS.md)).
Details: [THEMES.md](../../THEMES.md).

## Color themes

Open the **Color Theme** picker from the Command Palette. Arrow keys preview;
Enter writes `workbench.colorTheme`; Escape restores the previous theme without
saving.

Built-in flagship themes:

- **Lux Dark** (default named theme when not following the system)
- **Lux Light**
- **Lux High Contrast**

Plus 17 bundled schemes: Monokai, Mariana, Breakers, Celeste, One Dark,
Dracula, Solarized Dark, Solarized Light, Nord, Gruvbox, Tokyo Night,
Catppuccin, Catppuccin Latte, GitHub Dark, GitHub Light, Ayu, Rosé Pine.

### System appearance

Set `"workbench.colorTheme": "system"` to follow macOS Dark / Light appearance
(maps to Lux Dark / Lux Light). A named theme from the picker stops following
the OS.

### Settings key

```jsonc
{
  "workbench.colorTheme": "system" // or "lux-dark", "Monokai", …
}
```

Drop a `.sublime-color-scheme` into the user `themes/` directory to add or
override a name. See [THEMES.md](../../THEMES.md).

## Fonts

Eight SIL OFL 1.1 monospace families ship in the app (no separate install):

| Family | Notes |
|---|---|
| JetBrains Mono | `calt` ligatures |
| Fira Code | `calt` ligatures |
| Geist Mono | Swiss neo-grotesque |
| Monaspace Neon | `calt` texture healing |
| IBM Plex Mono | |
| Source Code Pro | |
| Cascadia Code | `calt` ligatures |
| Intel One Mono | Low-vision / legibility focus |

`system` uses the platform default (`SF Mono` / `Menlo` on macOS) and loads
only the active family, off the UI thread. Pick fonts in Settings (`Cmd+,`)
with a live ligature preview.

### Settings key

```jsonc
{
  "editor.fontFamily": "JetBrains Mono" // or "system", "Fira Code", …
}
```

## Related

- [Settings](settings.md)
- [STATUS.md](../../STATUS.md)
- [https://lcajigasm.github.io/lux/](https://lcajigasm.github.io/lux/)
