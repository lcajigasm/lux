# Edición

Guía de edición de alto nivel para Lux **1.10.0**. Las capacidades siguientes
están verificadas en **macOS** salvo indicación. [STATUS.md](../../STATUS.md)
manda; no asumas paridad en Linux / Windows. Las cadenas de la UI aún no están
localizadas (el catálogo i18n solo existe).

Sitio web: [https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/).

## Multicursor y selecciones

- Añadir siguiente (`Cmd+D` / `Ctrl+D`), omitir (`Cmd+K, Cmd+D`), seleccionar
  todas (`Ctrl+Cmd+G` / `Alt+F3`)
- Dividir selección en líneas; selección en columna / rectangular (arrastre con
  `Option`/`Alt`)
- Expandir a línea / ámbito; suite estilo Sublime de caja y siguiente
  coincidencia
- Portapapeles multicursor paralelo (la línea *i* se pega en el cursor *i*)

## Goto y paleta de comandos

- **Goto Anything** (`Cmd+P` / `Ctrl+P`): archivos, `:line[:col]`, `@symbol`,
  `#term`
- **Ir a símbolo en el proyecto** (`Cmd+Shift+R`)
- **Paleta de comandos** (`Cmd+Shift+P`): lista difusa de comandos
- Un overlay modal a la vez; ediciones del campo y clics no llegan al editor

## Buscar y reemplazar

- Buscar / reemplazar en el búfer (`Cmd+F`, `Cmd+H` / `Cmd+Option+F`)
- Buscar en archivos con ripgrep (`Cmd+Shift+F`); saltar con `F4` /
  `Shift+F4`
- Reemplazo de proyecto con vista previa / confirmación (macOS)

## Splits y vistas

Diseños: simple, 2/3 columnas, 2/3 filas, rejilla 2×2 (`Cmd+Option+1..5` en
macOS). Enfoca grupos con `Ctrl+1..4`; mueve pestañas con `Ctrl+Shift+1..4`.
Hay vistas clonadas entre splits.

## Git

Abre la paleta de comandos con **Cmd+Shift+P** en macOS.

- **Git: Compare Buffer with HEAD Side by Side** abre dos vistas alineadas.
  La derecha incluye cambios sin guardar. Repite el comando para actualizar.
- **Git: Blame Current Line** muestra el autor, el SHA corto y el asunto
  junto al cursor. Si la línea ha cambiado, la identifica como pendiente.
- Guarda el archivo antes de preparar un bloque. Retirarlo de la preparación
  solo modifica el índice.
- **Git: Amend Last Commit** sustituye el último commit con los cambios
  preparados y el nuevo mensaje. Revisa y confirma de nuevo o pulsa Esc.

Usa Git fuera de Lux para ejecutar hooks, trabajar con directorios de hooks
personalizados y operar con remotos. Puedes deshacer la resolución de un
bloque de texto. Si el índice mantiene rutas en conflicto, termina la
resolución en Git, incluidos renombrados, eliminaciones y archivos binarios.

## LSP

Cliente de language server con gestión de ciclo de vida y panel de Problems.
Verificado con rust-analyzer, clangd y gopls.

### Versión de desarrollo

- **F12** abre una definición. Filtra por ruta cuando haya varios resultados.
  **Mayús+F12** muestra las referencias y **Opción+F12** vuelve al punto anterior.
- El autocompletado filtra las sugerencias al escribir y usa palabras del archivo sin conexión.
- Lux sincroniza solo los cambios si el servidor lo admite y, si no, envía el texto completo.
- El formato se deshace en un paso. Escribir antes de recibir la respuesta la invalida.
- Activa `experimental.workspaceEdits` para renombrar símbolos o revisar la
  primera corrección de texto. Guarda los archivos y usa un solo panel.
  Revisa con las flechas. Escape cancela e Intro modifica las pestañas sin
  guardarlas. Mantén todas abiertas para deshacer la operación completa.
- Usa **Snippets: Import File…** para importar fragmentos de VS Code o Sublime.
  Las construcciones incompatibles cancelan la importación.
- En el reemplazo de proyecto, revisa los cambios antes de pulsar Intro.
  Escape cancela. Guarda los archivos afectados antes de sustituir texto.

## Terminal y build

Terminal PTY real (`Cmd+\``), scrollback, sesiones con nombre, detección de
enlaces de error de build y panel de tareas cancelable. Build con `Cmd+B` /
`Cmd+Shift+B`.

## Plugins

Activa `experimental.plugins` para instalar ejemplos locales y probar el recuento
de líneas con permiso explícito. Consulta la [guía de plugins](../../EXPERIMENTAL-PLUGINS.md).

## Relacionado

- [Atajos de teclado](shortcuts.md)
- [Ajustes](settings.md)
- [STATUS.md](../../STATUS.md)
