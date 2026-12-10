# Ideas parking lot

Good ideas that are out of scope for the current phase, or that fall under
`docs/NON-GOALS.md`, go here instead of into the codebase or the roadmap.
Nothing in this file is implemented until a phase is explicitly opened for it.
Adding an idea here is not a commitment.

Format: one entry per idea, with the date it was parked and why it is not
being done now.

## Parked

- **2026-12-09 — Full UI string localization.** `lux-ui` ships an English /
  Spanish catalog (`Locale::En` / `Locale::Es`), but `docs/STATUS.md` still
  marks i18n and RTL as not wired into painted UI strings. Landing the
  catalog end-to-end is product work, not a docs-only change. User-facing
  documentation already ships in both locales under `docs/guide/` and
  `site/es/`.
