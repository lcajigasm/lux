# 0026. Expand bundled developer fonts with Geist Mono, Monaspace Neon, and Intel One Mono

## Status

Accepted, 2026-12-07. Amends [ADR 0020](0020-bundled-developer-fonts.md).

## Context

[ADR 0020](0020-bundled-developer-fonts.md) bundled five classic OFL developer
fonts (`JetBrains Mono`, `Fira Code`, `IBM Plex Mono`, `Source Code Pro`, and
`Cascadia Code`) totaling ~1.55 MB uncompressed. That ADR states that adding
a new family requires an amending ADR documenting its source, license, and
size impact.

Modern macOS and cross-platform developer setups frequently standardize on
three newer SIL OFL 1.1 programming families that complement the original
five:

- **Geist Mono** (Vercel): a Swiss neo-grotesque coding face designed for
  high-DPI macOS displays and crisp UI/code alignment.
- **Monaspace Neon** (GitHub Next): a neo-grotesque coding face featuring
  OpenType `calt` texture healing and `liga` shaping.
- **Intel One Mono** (Intel): an expressive monospace face engineered with
  low-vision and developer ergonomics researchers for unambiguous glyph
  differentiation (`0O`, `1lI`, punctuation).

## Decision

Add one static Regular face for each of the three families under `fonts/`,
unmodified from each project's official GitHub release asset:

| Family | Version | Release asset | File | Size | Shaping (`calt`/`liga`) |
|---|---|---|---|---|---|
| Geist Mono | 1.9.2 | `vercel/geist-font` `v1.9.2` `geist-font-v1.9.2.zip` | `GeistMono-Regular.ttf` | 149 KB | none |
| Monaspace Neon | 1.400 | `githubnext/monaspace` `v1.400` `monaspace-static-v1.400.zip` | `MonaspaceNeon-Regular.otf` | 355 KB | yes (`calt` texture healing) |
| Intel One Mono | 1.5.0 | `intel/intel-one-mono` `V1.5.0` `intel-one-mono-ttf.zip` | `IntelOneMono-Regular.ttf` | 149 KB | none on `->`/`!=`/`=>` |

All three carry SIL Open Font License 1.1 (`OFL.txt` in each directory),
recorded with source URLs and archive SHA-256 digests in `fonts/NOTICE.md`,
shipped-file digests in `fonts/SHA256SUMS`, and tracked in
`docs/DEPENDENCIES.md`.

**Size budget.** The three new static faces add 652 KB uncompressed (~350 KB
inside the compressed universal DMG), bringing the total bundled font tree to
~2.2 MB uncompressed (~1.3 MB compressed). Distribution bundle size remains
well under the 40 MB budget.

**Defaults and loading.** Unchanged from ADR 0020: `"system"` remains the
default `editor.fontFamily`, only the active family is read from disk (off the
UI thread after startup), and `FAMILY_OPTIONS` exposes all eight bundled
families on macOS and Linux (where `scripts/install-fonts.sh` packages them).

## Consequences

- `editor.fontFamily` in Settings and `settings.json` now offers 8 bundled
  developer families (`JetBrains Mono`, `Fira Code`, `Geist Mono`,
  `Monaspace Neon`, `IBM Plex Mono`, `Source Code Pro`, `Cascadia Code`,
  `Intel One Mono`) plus `system` (and `SF Mono` / `Menlo` on macOS).
- `crates/lux/src/font/bundled_tests.rs` verifies registration, ASCII shaping,
  ligature toggling, `install-fonts.sh` packaging, and `OFL.txt` licensing
  for all eight families.
