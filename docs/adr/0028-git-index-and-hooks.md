# 0028. Keep Git writes local and preserve unresolved index entries

## Status

Proposed for review with the implementation.

## Context

Lux writes Git objects in process under [ADR 0010](0010-git-backend-gix.md).
A repository can require executable hooks, contain staged deletions whose
files still exist on disk, or hold multiple conflict stages for one path.
Replacing every stage with a single working copy can falsely signal resolution.

## Decision

- Build the next tree from the complete index, including staged deletions.
  Restore the HEAD entry when unstaging a tracked path. Leave the working
  file untouched. Refuse a missing index on a repository with an existing HEAD.
- Refuse staging, unstaging, committing and amending while the index has
  unresolved entries. Users can still edit conflict markers in the buffer
  and undo that edit. Finish the operation in Git.
- Do not execute repository scripts. Reject commit and amend when a custom
  hooks directory or executable commit hook is present. Explain how to run
  the required checks outside Lux. Rewriting HEAD needs a second confirmation.
- Do not place transport errors containing credentials or repository URLs
  in editor messages. Lux does not provide a network Git client.

## Consequences

The safe fallback is stricter than Git for unrelated staged changes during
a merge or unused custom hook directories. This decision avoids incorrectly
claiming a hook passed. The index and HEAD remain reviewable outside Lux.
Tests exercise real temporary repositories, including stage 1/2/3 entries,
CRLF hunks, staged deletes, missing identities and blocked hooks.
