# Verification for the development branch

The base is 1.9.0 (d09cae7). The results below distinguish Rust tests that
drive the desktop App from tests that require a native window. A successful
App test does not measure a frame on a physical display.

| Area | Verification | Remaining limits |
|---|---|---|
| File opening | Sparse 1 GiB input, growing and replaced files, invalid Unicode, UTF-16 boundary, long line, Save As, conflict views and search | Read-only from 10 MiB, refused over 128 MiB or a decoded line over 1 MiB |
| Formatting | Desktop state and real clangd round trip including undo and redo | Rust server fixture requires rust-analyzer |
| Synchronization and navigation | Protocol subprocess and real clangd tests, duplicate paths, return history and cancelled previews | Language servers vary in their support for definitions |
| Experimental edits | gopls renamed a Go symbol in two files with one initially closed. Cancel, undo, redo and original disk bytes were checked. clangd supplied a quick fix | One pane, clean files, first text-only fix. Linked undo needs all participants open. Explicit save is separate |
| Project replacement | A forced conflict on the second file restores the first while preserving the external edit. Dirty targets rejected | A concurrent external edit during rollback is reported rather than overwritten |
| Editing | Desktop input tests for marks, case, sorting, find cancellation, chords, reduced motion and snippet imports. Editor geometry tests cover rulers, wrapping and whitespace | OS-level accelerators may take priority |
| Settings | Layer provenance, path changes, JSONC preservation, undo of imports and stale-write refusal | Reinstall and rollback still require signed release packages |
| Language tools | Grammar goldens, incremental parity, malformed fences, structural selection, on-demand breadcrumbs, diagnostics and server restart | Injections bounded to 256 KiB. Server executable and root overrides must come from user settings |
| Git | Repository and index tests plus desktop staging, amend, identity, conflicts, binary handling, blame and diff tests | Active hooks block in-app commits. Remote error text is tested locally. No new transport |
| Terminal | Unix PTY, Vim, paste, resize, scrollback, task cancellation, build rerun and relative diagnostic locations | Windows process-tree cancellation requires separate validation |
| Plugins | Component fuel, memory, permission denial and local lifecycle tests | [Versioned interface](EXPERIMENTAL-PLUGINS.md) is deliberately small |
| Release | Offline advisory database 79da0be, cargo-deny licenses, bans and sources. Public documentation validator and performance parser tests | No claim of fresh-machine signature, notarization or device validation |

## Reproduce

Run the repository gate and file limits from the repository root.
For the optional server tests use a writable home directory, installed
language servers and Go build cache. Tests launch real child processes.

```sh
./scripts/pre-push.sh
./scripts/check-limits.sh
cargo test --locked -p lux-lsp --test workspace_edit
cargo test --locked -p lux-lsp --test document_sync -- --include-ignored
cargo test --locked -p lux --bin lux -- --ignored clangd_ gopls_ --test-threads=1
python3 scripts/check-public-docs.py
python3 scripts/test_perf_reference.py
```

The [performance runner](../scripts/perf-reference.sh) needs an unlocked
Mac, Accessibility permission and OS process statistics. See
[budgets](PERFORMANCE.md), [desktop verification](DESKTOP-VERIFICATION.md)
and [device matrix](MOBILE.md). Record the input fixtures, hardware, refresh
rate, raw samples, variance and failed runs. Compare only equivalent endpoints.

## Local run on Apple Silicon

The full locked workspace run with four test threads reported 2,286 passed,
29 failed and 44 ignored. All 29 failing test names also failed on an
unmodified checkout of d09cae7 in the same environment. They involve
local sockets, filesystem notifications and Trash. A 50,000-line indexing
budget missed during a concurrent release build, then passed in isolation
and again in the full run. Keep that budget enabled.

After that run, acceptance gained a second worker-side check for changed
files. All three excerpt and workspace regression tests and the six desktop
clangd and gopls tests passed after this change. The latter are ignored in
the ordinary run. The separate rust-analyzer fixtures still need an installed
server. The pre-push gate remains red.

The locked release build before that last change measured 18,274,864 bytes
with gzip -9 on arm64. This is a local executable, not a universal package.
The build used Homebrew Rust 1.100.1 and a temporary directory source built
from the local Cargo cache because registry downloads were unavailable.
Archive integrity was not independently verified. Repeat with the pinned
toolchain and a clean registry before distribution.

The first window attempt failed during system clipboard initialization.
After deferring clipboard access, the snapshot retry timed out without an
image. System Events and process inspection were unavailable. No native
window, assistive technology or physical display result is credited here.

## 1.10.0 candidate, 2026-12-18

The local CLI printed `lux 1.10.0`. The workspace manifest, 17 local
lockfile packages and both Info.plist version strings agree. The six
desktop clangd and gopls tests passed. This candidate has no published
tag or verified signed DMG.

The default macOS gate stopped at the desktop suite with 1,009 passed,
12 failed and 9 ignored. The failed names matched the previous run.

| Native operation | Host evidence | Additional verification |
|---|---|---|
| FSEvents, seven desktop failures | External edits and new files did not wake the editor | All seven passed with the optional kqueue feature. It has a per-path descriptor cost and stays off by default. |
| Named Unix socket, two failures | An independent AF_UNIX bind returned EPERM in three writable directories | Connected Unix socket tests cover delivery and an immediate close while handling a wait request. They do not test named binding or stale socket recovery. |
| Trash, three desktop failures | NSFileManager denied access on throwaway test files, including with a private test home | The two file-tree tests also failed. Preserve the source on denial. Never substitute permanent deletion. |

The full optional kqueue run reported 2,311 passes, eight failures and
44 ignored tests. In addition to the seven socket and Trash failures
across crates, a settings reload timed out. After the atomic-save fix,
all five configuration watcher tests passed in five consecutive runs
with repeated replacements. The earlier full result remains recorded
separately from these targeted checks.

For the additional watcher coverage, run the following from the worktree.

```sh
cargo test --locked -p lux -p lux-workspace -p lux-config \
  --features lux-workspace/macos-kqueue -- watcher:: watch:: \
  an_external_edit a_new_untracked editing_the_user_build \
  a_workspace_is_scanned connected_tests
```

The standard gate must pass on a Mac with access to native notifications,
named Unix sockets and Trash. The release PR title is `chore: release 1.10.0`.
After maintainer merge, the release workflow checks the signed universal
image, notarization, Gatekeeper and the bundled CLI. After the tap's
Update job, run `bash scripts/verify-homebrew-release.sh` on macOS with
GitHub CLI access. It checks the latest public tag, cask URL and version,
the downloaded DMG against both published hashes and the Apple checks.
A successful shell syntax check does not verify a published artifact.
