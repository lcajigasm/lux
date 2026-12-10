# Lux documentation

Canonical language for repository docs is **English**. Product locales are
**English** and **Spanish**; user-facing guides ship in both.

## Start here

| Audience | Document |
|---|---|
| What actually works | [STATUS.md](STATUS.md) |
| User guides (EN) | [guide/en/](guide/en/) |
| User guides (ES) | [guide/es/](guide/es/) |
| Architecture map | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Themes & chrome | [THEMES.md](THEMES.md) |
| Performance budgets | [PERFORMANCE.md](PERFORMANCE.md) |
| Git surfaces | [GIT.md](GIT.md) |
| Plugin host API | [plugins/API.md](plugins/API.md) |
| macOS product focus | [macos-parity.md](macos-parity.md) |
| Binding non-goals | [NON-GOALS.md](NON-GOALS.md) |
| Roadmap | [ROADMAP.md](ROADMAP.md) |
| Decisions (immutable) | [adr/](adr/) |
| Phase receipts (historical) | [receipts/](receipts/) |
| Website source | [`../site/`](../site/) (EN + [`es/`](../site/es/)) |

## Rules

1. **STATUS.md is the source of truth.** The README and website promise
   nothing STATUS does not confirm.
2. **Do not rewrite ADRs or receipts.** Supersede an ADR with a new one;
   leave receipts as evidence.
3. **Living docs stay English.** User guides under `guide/{en,es}/` are the
   bilingual exception for product locales.
4. **Screenshots are real captures** from the compiled binary
   (`scripts/screenshots.sh`), never mockups.
