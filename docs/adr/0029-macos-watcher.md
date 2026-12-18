# 0029. Optional kqueue backend for small macOS workspaces

## Context

On a restricted macOS host FSEvents failed to deliver edits. A direct
EVFILT_VNODE probe on each writable temporary root received the writes.
The other failures involved permission to bind a named socket and use
system Trash. Changing the filesystem watcher cannot grant either.

## Decision

Keep FSEvents in normal builds. On a host without FSEvents, build with
`cargo build --locked -p lux --features lux-workspace/macos-kqueue`.
This Cargo feature selects notify's kqueue implementation, including for
config reloads in the same dependency graph. No periodic scan is added.

notify 8.2 can report only the first new child on a directory write. On
a create event the debouncer worker checks that directory for missing
siblings and registers each newly discovered file or folder before
reporting it. The regression test creates eight children in succession
and checks subsequent writes to all eight.

## Consequences

kqueue consumes file descriptors per watched path. Avoid it for large
trees and measure open descriptor counts before considering a default
change. The native pre-push gate still runs with default features.
A successful optional build cannot qualify a different build for release.
