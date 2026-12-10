# Ajustes

Configuración de Lux **1.8.4**. Verificada en macOS; ver
[STATUS.md](../../STATUS.md).

## Abrir ajustes

- Atajo: `Cmd+,` (macOS) / `Ctrl+,` (Windows / Linux)
- Paleta de comandos → Settings
- Archivo de usuario (típico): `~/.config/lux/settings.json` (JSONC)

## JSONC por capas

Lux fusiona cinco capas con precedencia clara (proyecto / carpeta ganan sobre
los valores de usuario). El hot-reload aplica al guardar. Hay autocompletado
consciente del esquema en el archivo de ajustes.

Claves útiles:

```jsonc
{
  "workbench.colorTheme": "system",
  "editor.fontFamily": "JetBrains Mono"
}
```

## Presets de keymap

Elige acordes estilo Sublime, VS Code o JetBrains desde Ajustes. Ver
[shortcuts.md](shortcuts.md) para la tabla por defecto (orientada a Sublime).

## Importadores

Importa ajustes de usuario desde **VS Code** o **Sublime Text** vía la UI /
comandos de Ajustes. Revisa el resultado; no toda clave ajena se mapea 1:1.

## EditorConfig y atributos de Git

Lux respeta `.editorconfig` y `.gitattributes` relevantes para indentación,
EOL y encoding cuando existen en el workspace.

## Relacionado

- [Temas y fuentes](themes-fonts.md)
- [Edición](editing.md)
- [https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/)
