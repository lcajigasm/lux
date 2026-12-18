# Code health review, 2026-12-18

The review sampled Rust modules near the 600-line limit and followed
explicit panic sites back to their inputs. Recheck sizes with
`./scripts/check-limits.sh`. To repeat the initial scan from the repository
root, run

```sh
find crates -path '*/src/*.rs' -exec wc -l {} + | sort -rn | head -30
rg -n 'allow\(dead_code\)|unreachable!|unimplemented!|panic!|\.(expect|unwrap)\(' crates -g '*.rs'
```

## Changes and regression checks

* Git conflict parsing and resolution moved out of the desktop Git controller.
  A stale click used saved line numbers after edits, which could exceed the
  rope length or replace newly typed text. Resolution now verifies the whole
  block first. A diff3 base is never accepted as part of the current side.
  Removing the unused platform argument also removed four panic stubs from
  the click test.
* The LSP supervisor accepted a relative working directory and then panicked
  while building a file URI after spawning the server. It now reports a
  failed session before executable discovery. A test checks the reason and
  absence of a PID.
* The desktop input module suppressed dead-code warnings for snippet
  expansion despite live call sites in both picker paths. The suppression
  was removed.

```sh
cargo test -p lux --bin lux -- git::conflicts git::tests:: snippet_tests
cargo test -p lux-lsp --lib session::tests
```

## Other reviewed paths

* The sidebar listing unwrap is in a synchronous test helper. The production
  sidebar gets listings from workers. The project-search key handler checks
  panel presence before borrowing it.
* The glyph atlas removes a key just selected from the same cache, and the
  input transaction looks up the primary selection in its own cursor set.
  Both rely on internal invariants.
* The PTY writer, font cache and LSP document table still assume unpoisoned
  locks. A prior panic in a lock holder can cause a second failure. No
  recovery strategy for partially mutated state was tested here.
* The probe escape helper repeats the same three character cases inside
  its outer match, so the fallback panic is unreachable with those cases.

This is a focused review. It does not cover every indexing operation,
foreign library, lock failure or native event path.
