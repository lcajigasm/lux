# 0023. Unified UI design system, bundled Codicons, and complete theme palettes

## Status

Accepted, 2026-12-05. Amends [ADR 0020](0020-bundled-developer-fonts.md) to add
a bundled vector icon font for UI chrome.

## Context

Lux's early UI chrome used ad-hoc geometric quads for icons (rectangles for
files, stacked bars for disclosure arrows, diagonal pixel dots for close
buttons), mixed the editor monospace font with the system UI font across
surfaces (sidebar, status bar, search bar, popups, and dialogs drew UI labels
with the monospace editor face), and shipped incomplete `.sublime-color-scheme`
chrome tokens where several themes collapsed borders, inputs, and panels onto
the same color (and light themes clamped `derived_chrome` to pure white).

## Decision

1. **Bundled vector icon font.** Embed Microsoft Codicons (`@vscode/codicons`
   0.0.36, `codicon.ttf`, 78 KB, MIT license) at
   `crates/lux/assets/codicons/codicon.ttf` alongside its `LICENSE`. Icons
   rasterize on demand into the existing GPU `GlyphAtlas` via `swash`, with
   zero disk I/O on the UI thread and full HiDPI sharpness.
2. **Unified UI typography and primitives.** All chrome surfaces (tabs,
   sidebar, status bar, search bar, overlays, settings, context menus, LSP,
   Git, conflict bar, project search, and dialogs) paint through
   `render/ui_primitives.rs` using the system UI sans-serif font, consistent
   rounded bordered controls, elevated drop-shadow menus, keyboard shortcut
   keycap pills, and theme-adapted semantic colors.
3. **Complete theme palettes.** Every built-in theme in `lux-ui` and every
   bundled `.sublime-color-scheme` in `themes/` defines distinct, WCAG-checked
   chrome surfaces (sidebar, tab bar, inactive tab, status bar, panel, input,
   selected row, border, gutter, line highlight) and complete 40-scope syntax
   highlighting rules. `derived_chrome` adapts to both light and dark editor
   backgrounds.
