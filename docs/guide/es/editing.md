# Edición

Guía de edición de alto nivel para Lux **1.8.4**. Las capacidades siguientes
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

Git en proceso (`gix`): marcas en el gutter, estado, diff lado a lado, stage /
unstage / commit / amend, historial, blame, ramas, stash y resolución de
conflictos de merge por contenido.

**Límite:** los conflictos de rename y delete/modify solo se detectan; no se
resuelven con comandos del editor.

## LSP

Cliente de language server con gestión de ciclo de vida y panel de Problems.
Verificado con rust-analyzer, clangd y gopls.

Límites honestos (ver STATUS):

- La sync de documentos es texto completo (`~`); sync por rangos pendiente
- El autocompletado es básico; el reemplazo de prefijo está incompleto
- La navegación a menudo solo usa el primer resultado
- Hover funciona en la app; firma e inlay hints están en gran parte headless
- Code actions y rename entre archivos: solo en el crate headless (no en UI)
- El formateo puede reemplazar el búfer fuera de la pila de undo

## Terminal y build

Terminal PTY real (`Cmd+\``), scrollback, sesiones con nombre, detección de
enlaces de error de build y panel de tareas cancelable. Build con `Cmd+B` /
`Cmd+Shift+B`.

## Plugins

Los plugins WASM usan un host wasmtime aislado. Todos los comandos `plugin.*`
quedan tras `experimental.plugins` (desactivado por defecto). El `Linker` de
Componentes aún está vacío para exportaciones ricas; los guests exportan de
hecho solo `run() -> u32`. No dependas de plugins en flujos de producción
todavía.

## Relacionado

- [Atajos de teclado](shortcuts.md)
- [Ajustes](settings.md)
- [STATUS.md](../../STATUS.md)
