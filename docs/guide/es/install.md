# Instalar Lux

Versión cubierta: **1.10.0**. macOS es la única plataforma plenamente
probada; ver [STATUS.md](../../STATUS.md). Sitio web:
[https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/).

## macOS (recomendado)

### Cask de Homebrew

Sigue la última release universal firmada y notarizada:

```bash
brew install --cask lcajigasm/tap/lux
```

Tras cada publicación, el [flujo del tap](https://github.com/lcajigasm/homebrew-tap/actions/workflows/update.yml)
comprueba el DMG firmado antes de actualizar el cask. Ejecuta `brew update`
y compara la versión de `brew info --cask lcajigasm/tap/lux` con la instalada
según `brew list --cask --versions lux` y la última versión estable de GitHub.
Si el cask sigue mostrando una versión anterior, revisa el flujo antes de actualizar.

### DMG

Descarga `lux-macos-universal.dmg` desde
[GitHub Releases](https://github.com/lcajigasm/lux/releases/latest).

- Binario Universal (`arm64` + `x86_64`)
- Bundle id `dev.lux.editor`
- Firmado con Developer ID, hardened runtime y notarizado por Apple
- Ocho fuentes OFL empaquetadas y veinte temas
- CLI en `Contents/SharedSupport/bin/lux`; ejecuta **Install 'lux' Command**
  desde la paleta de comandos o el menú Tools para poner `lux` en el `PATH`
  (`lux .` abre la carpeta actual). Ver
  [macos-parity.md](../../macos-parity.md).

## Actualizar o volver a una versión anterior en macOS

Guarda el trabajo, cierra Lux y haz una copia de `~/.config/lux/`.
Si usas Homebrew ejecuta `brew upgrade --cask lcajigasm/tap/lux`.
Para una instalación manual descarga el DMG firmado de la versión elegida en
[Releases](https://github.com/lcajigasm/lux/releases) y comprueba su SHA-256.
Conserva una copia de la aplicación anterior antes de sustituirla. Para volver
a esa versión, cierra Lux y restaura la copia. Prueba con un duplicado del
proyecto antes de recuperar los ajustes incompatibles. Usa **⌘,** para elegir
los atajos. Si cambió la ruta de la aplicación, vuelve a instalar el comando
`lux` desde la paleta.

## Linux

CI publica `lux-linux-x86_64` y `lux-linux-amd64.deb`. Dependencias típicas:
`libfontconfig1`, `libegl1`, `xkbcommon`, y X11 o Wayland.

Linux no está plenamente probado en comportamiento; trátalo como mejor esfuerzo
hasta que STATUS indique lo contrario.

Verifica las descargas con `SHA256SUMS` de la misma release.

## Windows

No hay MSI habitual publicado por CI. Compila en local con
`scripts/package-msi.ps1`. El comportamiento del escritorio en Windows no está
plenamente probado.

## Compilar desde el código

### Requisitos

- Rust **1.97+** ([`rust-toolchain.toml`](../../../rust-toolchain.toml))
- macOS: Xcode Command Line Tools (`xcode-select --install`)
- Linux: `pkg-config`, `libasound2-dev`, `libwayland-dev`, `libxkbcommon-dev`
- Windows: Visual Studio Build Tools con toolchain C++

### Comandos

```bash
git clone https://github.com/lcajigasm/lux.git
cd lux
cargo build --release
cargo run -p lux --release -- [file_or_directory]
cargo test --workspace
cargo run -p xtask
```

Árbol de release local / paquete macOS:

```bash
./scripts/package.sh dist/lux
```

## Relacionado

- [STATUS.md](../../STATUS.md) — qué funciona por plataforma
- [Atajos de teclado](shortcuts.md)
- [Ajustes](settings.md)
