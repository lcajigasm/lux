//! Keymaps as data (Phase 5 deliverable 2, narrowed scope): a chord/binding
//! model shared by all three shipped presets (Sublime Text, VS Code,
//! JetBrains — see `presets.rs`), per-platform resolution (`mac`/`win`/
//! `linux` overrides, mirroring VS Code's own real `keybindings.json`
//! shape), chord chaining (`ChordSequence`, exercised by two of VS Code's
//! real default two-chord bindings), and conflict detection with a visible
//! diagnostic (`conflicts.rs`).
//!
//! The desktop input layer evaluates conditions using the same boolean
//! expression engine as the command palette. Static conflict checks compare
//! identical conditions. The shortcut inspector resolves live overlaps.

pub mod binding;
pub mod chord;
pub mod conflicts;
pub mod presets;

pub use binding::{KeyBinding, Keymap, Platform};
pub use chord::{Chord, ChordParseError, ChordSequence};
pub use conflicts::{Conflict, conflicts};
