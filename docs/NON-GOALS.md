# Non-goals

Lux is not an IDE and does not compete with VS Code on breadth. The following
remain out of scope, without exception, until an explicit post-v1 phase cycle
reopens them:

- Debugging / DAP / breakpoints / call stacks.
- Real-time collaboration, multi-user presence, follow mode.
- A hosted, signed, or remotely discoverable extension marketplace.
- Cloud settings sync, user accounts, login.
- Telemetry (not even opt-in; the subsystem does not exist).
- AI assistants, model-based autocomplete, integrated chat.
- Notebooks, data preview, database clients.
- Lux-specific refactorings beyond what the LSP exposes.
- Web / WASM-in-browser support.

These may be reopened later, each with its own phase cycle — never by quietly
landing UI for an unimplemented capability (golden rule #1).

This list is binding per golden rule #7 in `CLAUDE.md`. A good idea that falls
here goes in `docs/IDEAS.md`, not into the codebase.
