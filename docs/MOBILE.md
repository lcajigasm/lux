# Mobile acceptance matrix

The [Swift host](../host-ios/LuxViewController.swift) and
[Kotlin host](../host-android/LuxActivity.kt) are integration sources.
Neither host establishes device support. See [ADR 0004](adr/0004-platform-trait-and-mobile-backends.md)
and [ADR 0006](adr/0006-mobile-capability-profile.md).

| Capability | iPhone | iPad | Android | Required device evidence |
|---|---|---|---|---|
| Touch selection | Pending | Pending | Pending | Extend both handles through a wrapped emoji and RTL text, replace and undo |
| Hardware keyboard | Pending | Pending | Pending | Add a selection, navigate a split, cancel composition and disconnect the keyboard |
| File access | Pending | Pending | Pending | Cancel the picker, reopen after restart, revoke access and verify no overwrite |
| Resume | Pending | Pending | Pending | Suspend after an unsaved edit, rotate, restore text, caret and scroll after process death |
| Syntax and Git | Pending | Pending | Pending | Edit a conflicted file in an authorized folder and inspect the real diff |
| Terminal and LSP UI | Excluded | Excluded | Excluded | Confirm absence from menus, palette and keyboard bindings |

Record device model, OS, build SHA, input method, provider and recovery outcome
per row. On Apple devices exercise security-scoped resources. On Android test
both temporary and persisted document permissions. Verify saved bytes from
a second application and keep a copy of the pre-test fixture.
