# Instalar Lux

Versión cubierta: **1.8.4**. macOS es la única plataforma plenamente
probada; ver [STATUS.md](../../STATUS.md). Sitio web:
[https://lcajigasm.github.io/lux/es/](https://lcajigasm.github.io/lux/es/).

## macOS (recomendado)

### Cask de Homebrew

Sigue la última release universal firmada y notarizada:

```bash
brew install --cask lcajigasm/tap/lux
```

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
