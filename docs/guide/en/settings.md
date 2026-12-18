# Settings

Configuration for Lux **1.10.0**. Verified on macOS; see
[STATUS.md](../../STATUS.md).

## Open settings

- Shortcut: `Cmd+,` (macOS) / `Ctrl+,` (Windows / Linux)
- Command Palette → Settings
- User file (typical): `~/.config/lux/settings.json` (JSONC)

## Layered JSONC

Lux applies these settings in order. A later source wins when two sources
set the same key. Select a row in Settings to compare its effective value
and source with the built-in default.

1. Built-in defaults and the user JSONC file.
2. The open project's `settings` object.
3. `.lux/settings.json` in the workspace root containing the file.
4. `.lux/languages/rust.json` for Rust, or the lowercase language name.
5. Matching EditorConfig rules for indentation and save behavior.

Workspace overrides accept display and editing preferences only. To show
spaces as dots and tabs as short lines, enable **Show Whitespace**. Rulers
use positive columns. For example, put this in the folder settings file.

```jsonc
{
  "editor.wordWrap": true,
  "editor.showWhitespace": true,
  "editor.columnRulers": [80, 100]
}
```

## Keymap presets

Choose Sublime, VS Code, or JetBrains-style chords from Settings. See
[shortcuts.md](shortcuts.md) for the default (Sublime-oriented) table.

## Import and undo

Search Settings for **Import** and choose VS Code or Sublime Text.
Lux reports the number of imported and ignored keys. **Undo Last Settings
Import** restores the previous JSONC file in this session. Undo stops if
the file changed after import. A malformed settings file stays untouched.

## EditorConfig

Lux reads `indent_style`, `indent_size`, `tab_width`,
`trim_trailing_whitespace` and `insert_final_newline`. Existing detected
indentation and explicit per-buffer choices still take priority. Opening
a file retains its detected encoding and line endings.

## Terminal and task profiles

In your user settings, set `"terminal.shell": "/bin/zsh"` to choose an
absolute executable path for new sessions. Existing shells keep running.
An empty value restores the system shell. Paste with ⌘V on macOS or
Ctrl+Shift+V elsewhere. Multiline text requires a program that accepts
bracketed paste. Lux rejects embedded control sequences and pastes over 1 MiB.

Save named tasks as `.sublime-build` files in the `builds/` directory beside
your settings file. Set `"tasks.defaultProfile": "Lint"` to the exact name
shown in **Build With**, including the variant suffix if applicable.
An empty value restores automatic selection. A manual selection takes
precedence while it still applies. Missing or duplicate default names stop
the build. Check the project's commands before running them.

## Related

- [Themes & fonts](themes-fonts.md)
- [Editing](editing.md)
- [https://lcajigasm.github.io/lux/](https://lcajigasm.github.io/lux/)
