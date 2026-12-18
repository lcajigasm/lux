# Ajustes

Configuración de Lux **1.10.0**. Verificada en macOS; ver
[STATUS.md](../../STATUS.md).

## Abrir ajustes

- Atajo: `Cmd+,` (macOS) / `Ctrl+,` (Windows / Linux)
- Paleta de comandos → Settings
- Archivo de usuario (típico): `~/.config/lux/settings.json` (JSONC)

## JSONC por capas

Lux aplica los ajustes en este orden. Si dos fuentes definen la misma
clave, prevalece la última. Selecciona una fila de Ajustes para comparar
el valor efectivo y su origen con el valor predeterminado.

1. Valores predeterminados y archivo JSONC del usuario.
2. Objeto `settings` del proyecto abierto.
3. `.lux/settings.json` en la raíz del proyecto que contiene el archivo.
4. `.lux/languages/rust.json` para Rust o el nombre del lenguaje en minúsculas.
5. Reglas de EditorConfig para la sangría y el guardado.

El proyecto solo puede configurar preferencias de edición y visualización.
Activa **Show Whitespace** para mostrar los espacios como puntos y las
tabulaciones como trazos. Las guías usan columnas positivas. Puedes usar
este ejemplo en los ajustes de la carpeta.

```jsonc
{
  "editor.wordWrap": true,
  "editor.showWhitespace": true,
  "editor.columnRulers": [80, 100]
}
```

## Presets de keymap

Elige acordes estilo Sublime, VS Code o JetBrains desde Ajustes. Ver
[shortcuts.md](shortcuts.md) para la tabla por defecto (orientada a Sublime).

## Importar y deshacer

Busca **Import** en Ajustes y elige VS Code o Sublime Text. Lux indica
cuántas claves ha importado y cuántas ha ignorado. **Undo Last Settings
Import** restaura el archivo JSONC anterior durante esta sesión. Si el
archivo ha cambiado después de la importación, Lux conserva los cambios.
Los archivos con errores de sintaxis se mantienen intactos.

## EditorConfig

Lux lee `indent_style`, `indent_size`, `tab_width`,
`trim_trailing_whitespace` e `insert_final_newline`. La sangría detectada
y las preferencias explícitas del documento tienen prioridad. Al abrir un
archivo se conservan la codificación y los saltos de línea detectados.

## Perfiles de terminal y tareas

En los ajustes de usuario, indica la ruta absoluta del ejecutable con
`"terminal.shell": "/bin/zsh"`. Se aplica a las sesiones nuevas. Un valor
vacío restaura el intérprete del sistema. Pega con ⌘V en macOS o con
Ctrl+Mayús+V en los demás sistemas. Para pegar varias líneas, el programa
debe admitir el pegado delimitado. Lux rechaza las secuencias de control
incrustadas y el contenido de más de 1 MiB.

Guarda tus tareas como archivos `.sublime-build` en la carpeta `builds/`
junto al archivo de ajustes. Usa `"tasks.defaultProfile": "Lint"` con el nombre
exacto de **Build With**, incluido el sufijo de la variante si procede.
Un valor vacío restaura la selección automática. La elección manual tiene
prioridad mientras sea aplicable. Si el perfil predeterminado falta o está
duplicado, la compilación se detiene. Revisa los comandos del proyecto
antes de ejecutarlos.

## Relacionado

- [Temas y fuentes](themes-fonts.md)
- [Edición](editing.md)
- [https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/)
