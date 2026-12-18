# Lux

<p align="center">
  <strong>El editor de código nativo ultrarrápido y sin relleno, escrito en Rust.</strong><br>
  Velocidad y memoria muscular de Sublime Text 3. Seguridad moderna de Rust y acabado nativo en macOS.
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <strong>Español</strong> ·
  <a href="https://lcajigasm.github.io/lux/es/">Sitio (ES)</a> ·
  <a href="docs/guide/es/">Guías</a>
</p>

<p align="center">
  <a href="https://lcajigasm.github.io/lux/"><img src="https://img.shields.io/badge/website-lcajigasm.github.io%2Flux-e8af48.svg" alt="Sitio web"></a>
  <a href="https://github.com/lcajigasm/lux/releases/latest"><img src="https://img.shields.io/github/v/release/lcajigasm/lux?color=brightgreen&label=release" alt="Release"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="Licencia"></a>
  <a href="https://github.com/lcajigasm/lux/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/lcajigasm/lux/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-2024%20edition-orange.svg" alt="Rust 2024"></a>
  <a href="README.md#privacy"><img src="https://img.shields.io/badge/telemetry-zero-blueviolet.svg" alt="Cero telemetría"></a>
</p>

---

## Resumen

Lux es un editor de código nativo escrito en Rust. Abre un proyecto,
busca archivos con **⌘P** y añade coincidencias a la selección con **⌘D**.
Consulta la [wiki](https://github.com/lcajigasm/lux/wiki) y la
[hoja de ruta](TODO.md).

La fuente de verdad de lo que funciona, por plataforma, es
[docs/STATUS.md](docs/STATUS.md). Hoy **macOS** es la única plataforma
completamente verificada. Linux y Windows compilan, pero sin la misma
cobertura de pruebas de comportamiento.

🌐 **Sitio y documentación:** [https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/)  
Guías de usuario: [docs/guide/es/](docs/guide/es/) · English: [README.md](README.md)

Compila a código nativo con renderizado WGPU. Incluye Git en proceso
(`gix`), terminal PTY (`portable-pty`), cliente LSP no bloqueante, resaltado
incremental con tree-sitter y plugins WebAssembly aislados (`wasmtime`).

Plataformas objetivo, en orden: **macOS**, **Windows**, **Linux**, luego
**iPadOS/iOS**, luego **Android**.

Todas las capturas de este README y del sitio son PNG Retina (`@2x`) reales
tomadas del binario `lux` compilado.

![Espacio de trabajo Lux Dark editando Rust con barra lateral flotante y pestañas cápsula](docs/screenshots/editor.png)

![Espacio Lux Light con lienzo de papel alabastro y chrome elevado](docs/screenshots/editor-light.png)

![Selector de temas Spotlight con 20 temas rediseñados](docs/screenshots/theme-picker.png)

![Paleta de comandos con Codicons y teclas de atajo](docs/screenshots/palette.png)

![Diseño en dos columnas con viewports y minimapas independientes](docs/screenshots/split.png)

---

## Descargas

Lux es un editor macOS primero. Los paquetes Linux también se construyen y
publican en CI; Windows se empaqueta desde el código con
`scripts/package-msi.ps1`.

### Instalar en macOS (recomendado)

```bash
brew install --cask lcajigasm/tap/lux
```

O descarga `lux-macos-universal.dmg` desde
[GitHub Releases](https://github.com/lcajigasm/lux/releases/latest):

- Contiene `Lux.app` (bundle id `dev.lux.editor`), binario **Universal**
  (Apple Silicon `arm64` + Intel `x86_64`), **8 fuentes OFL** y **20 temas**.
- Firmado con **Developer ID**, hardened runtime y **notarizado por Apple**.
- Incluye el CLI `lux` (`Contents/SharedSupport/bin/lux`); usa
  `Install 'lux' Command` en la paleta o el menú Tools para enlazarlo al
  `PATH` (`lux .` abre la carpeta actual). Ver
  [docs/macos-parity.md](docs/macos-parity.md).

### Artefactos de release

| Artefacto | Plataforma |
|---|---|
| `lux-macos-universal.dmg` | Disco macOS universal firmado y notarizado |
| `lux-linux-x86_64`, `lux-linux-amd64.deb` | Binario y paquete Debian `x86_64` |
| `SHA256SUMS` | Digests SHA-256 de cada artefacto |
| `lux-windows-x86_64.msi` | Fuera de CI vía `scripts/package-msi.ps1` |

Cobertura actual: [docs/ROADMAP.md](docs/ROADMAP.md) y
[docs/STATUS.md](docs/STATUS.md).

---

## Destacados

### Temas y chrome nativo
- **20 temas** ([ADR 0025](docs/adr/0025-macos-award-ide-theme-system.md)):
  **Lux Dark**, **Lux Light**, **Lux High Contrast**, más Monokai, Mariana,
  Breakers, Celeste, One Dark, Dracula, Solarized Dark/Light, Nord, Gruvbox,
  Tokyo Night, Catppuccin / Latte, GitHub Dark/Light, Ayu y Rosé Pine.
- Contraste OKLCH/APCA/WCAG; `"workbench.colorTheme": "system"` sigue la
  apariencia de macOS.
- Chrome macOS ([ADR 0023](docs/adr/0023-ui-redesign-and-codicons.md),
  [ADR 0024](docs/adr/0024-macos-chrome-and-one-chrome-rule.md)): sidebar
  flotante, pestañas cápsula, pickers estilo Spotlight, Settings agrupados,
  Codicons.
- Modo sin distracciones (`Shift+F11` / `Cmd+Ctrl+Shift+F`).

### 8 fuentes de desarrollador empaquetadas
JetBrains Mono, Fira Code, Geist Mono, Monaspace Neon, IBM Plex Mono,
Source Code Pro, Cascadia Code, Intel One Mono — más `system`
(SF Mono / Menlo). Selección en Settings (`Cmd+,`) con vista previa de
ligaduras. Solo se carga la fuente activa, fuera del hilo de UI.

### Edición estilo Sublime
Multicursor (`Cmd+D`, omitir con `Cmd+K, Cmd+D`, todas las ocurrencias,
columna con Option+arrastre), plegado, auto-pares, limpieza de espacios al
guardar, snippets y macros. Detalle: [docs/guide/es/editing.md](docs/guide/es/editing.md).

### Navegación y búsqueda
Goto Anything (`Cmd+P`), paleta (`Cmd+Shift+P`), buscar/reemplazar,
buscar en proyecto con ripgrep, marcadores, layouts multipanel.

### Herramientas
- **Git en proceso** (`gix`): gutter, stage/unstage/commit, blame, historial,
  conflictos de contenido.
- **LSP** (`lux-lsp`): diagnóstico, completado, hover, ir a definición /
  referencias — parcial según [STATUS](docs/STATUS.md).
- **Terminal PTY**, sistema de build, plugins WASM experimentales
  (`experimental.plugins`).

Atajos completos: [docs/guide/es/shortcuts.md](docs/guide/es/shortcuts.md).

---

## Rendimiento y límites

En macOS el objetivo es mostrar el primer fotograma interactivo en menos de
150 ms y actualizar el píxel tras una pulsación en menos de 8 ms en el percentil 99.
Consulta las [mediciones por equipo](docs/PERFORMANCE.md).

Puedes deshacer el formateo en un paso. Lux abre en modo de solo lectura
los archivos de 10 a 128 MiB y rechaza los de mayor tamaño, los binarios
detectados y las líneas de más de 1 MiB.

Para renombrar símbolos en varios archivos, activa `experimental.workspaceEdits`.
Guarda primero los archivos afectados, revisa los cambios en un solo panel
y mantén las pestañas abiertas para deshacer la operación en conjunto.

## Compilar desde el código

Requisitos: Rust 1.97+ ([`rust-toolchain.toml`](rust-toolchain.toml)),
herramientas de plataforma (Xcode CLT / deps Linux / VS Build Tools).

```bash
git clone https://github.com/lcajigasm/lux.git
cd lux
cargo build --release
cargo run -p lux --release -- [archivo_o_carpeta]
cargo test --workspace
cargo run -p xtask
```

Empaquetado local: `./scripts/package.sh dist/lux`.

---

## Principios

Ver [`CLAUDE.md`](CLAUDE.md): nada simulado, aislamiento de `lux-core`,
límites de tamaño, arquitectura dirigida por eventos, sin I/O en el hilo
de UI. Fuera de alcance: [docs/NON-GOALS.md](docs/NON-GOALS.md)
(telemetría, IA embebida, depurador DAP, marketplace remoto, etc.).

Mapa de cajas: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).  
Índice de docs: [docs/README.md](docs/README.md).

---

## Licencia

Doble licencia **MIT** o **Apache 2.0** (ver [`Cargo.toml`](Cargo.toml)),
a tu elección.
