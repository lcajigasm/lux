# 0024. macOS chrome: a floating sidebar, capsule tabs, and one rule for every theme's surfaces

## Status

Accepted, 2026-12-06. Supersedes decision 3 of
[ADR 0023](0023-ui-redesign-and-codicons.md) (each theme names its own
chrome surfaces). Decisions 1 and 2 of ADR 0023 stand.

## Context

After ADR 0023 every theme carried ten hand-picked chrome colors. The
results did not agree with each other: some themes had a status bar lighter
than the page, others a tab well darker than it, and the selected settings
row was a grey slab pushed to 3:1 that ran under the category list. Tabs
were flat rectangles with an accent line. None of it followed how macOS
draws a window today: content edge to edge under its bars, a sidebar that
floats over it, capsule controls, grouped settings.

The git gutter pass also painted over the chrome: a changed line that was
only partly inside the editor drew its bar across the tab row and the
status bar.

## Decision

1. **One rule for chrome.** `lux_ui::theme::derived_chrome(background,
   foreground)` gives every surface: the tab row, the status bar and the
   gutter are the page; the sidebar and the cards are the page moved a
   few percent toward the text color; separators are the text color at a
   tenth. Built-in themes and bundled color schemes use it and name no
   surface themselves. A user's color scheme may still name one. Each
   theme keeps its own `line_highlight`, which is fitted to its selection.
2. **Floating sidebar.** The file tree is a rounded panel with a margin on
   every side and a soft shadow. It runs from the top of the window, so
   the window controls sit in its corner, down to the status bar.
3. **Capsule tabs.** The shown tab is a capsule on the bar, stronger in
   the strip that has the keyboard. Other tabs are bare titles. There is
   no accent line and no separator between tabs.
4. **The accent marks what the keyboard is on.** The selected row of the
   focused file tree and the selected settings category are filled with
   the accent, moved off the surface until it reads as a shape (3:1), with
   text chosen against that fill. A settings row carries a focus ring in
   the accent and is otherwise unchanged. Picker cards keep the theme's
   selection color (ADR 0023, #163).
5. **Grouped settings.** The settings are the lines of one rounded card,
   label on the left and control on the right, with a hairline between
   rows. Controls are capsules; a toggle has a white knob.
6. **Pickers.** The card has a larger radius and shadow, and the query is
   typed on the card itself with a hairline under it.
7. **The gutter pass is cut at the editor's edges.**

Metrics, in points: tab row 36, sidebar row 24, status bar 24, picker row
28, picker input 40, settings row 56.

## Consequences

- Twenty themes share one look, and a new scheme needs three colors.
- The renderer cannot refract what is behind a surface, so the sidebar is
  an opaque step off the page with a border and a shadow, not glass.
- `scripts/theme_pixels.py` mirrors the rule and the new geometry. The
  other macOS UI scenario scripts that read pixels at fixed coordinates
  (`monokai-text.sh`, `tab-view-audit.sh`, `sidebar-clip.sh` and the like)
  were written for the old metrics and are not updated here.
