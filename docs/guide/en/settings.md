# Settings

Configuration for Lux **1.8.4**. Verified on macOS; see
[STATUS.md](../../STATUS.md).

## Open settings

- Shortcut: `Cmd+,` (macOS) / `Ctrl+,` (Windows / Linux)
- Command Palette → Settings
- User file (typical): `~/.config/lux/settings.json` (JSONC)

## Layered JSONC

Lux merges five layers with clear precedence (project / folder overrides win
over user defaults). Hot-reload applies after save. Schema-aware completion
works in the settings file.

Useful keys:

```jsonc
{
  "workbench.colorTheme": "system",
  "editor.fontFamily": "JetBrains Mono"
}
```

## Keymap presets

Choose Sublime, VS Code, or JetBrains-style chords from Settings. See
[shortcuts.md](shortcuts.md) for the default (Sublime-oriented) table.

## Importers

Import user settings from **VS Code** or **Sublime Text** via the Settings UI
/ commands. Review the result; not every foreign key maps 1:1.

## EditorConfig and Git attributes

Lux honors `.editorconfig` and relevant `.gitattributes` for indent, EOL, and
encoding-related behavior when present in the workspace.

## Related

- [Themes & fonts](themes-fonts.md)
- [Editing](editing.md)
- [https://lcajigasm.github.io/lux/](https://lcajigasm.github.io/lux/)
