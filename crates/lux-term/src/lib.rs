//! Real PTY-backed terminal emulation core. Desktop only — this capability
//! does not exist on iOS/iPadOS (no child processes there, ADR 0006).

mod child;
mod links;
mod pty;
mod scrollback;
mod sessions;
mod tasks;
#[cfg(test)]
mod vt;

pub use alacritty_terminal::event::Event;
pub use child::ExitNotice;
pub use links::{SourceLocation, detect_links};
pub use portable_pty::{CommandBuilder, ExitStatus, PtySize};
pub use pty::{Pty, PtyError, PtyNotify, TerminalCell};

/// Called from a PTY reader thread after output reaches a grid.
pub type OutputWaker = std::sync::Arc<dyn Fn() + Send + Sync>;
pub use scrollback::{
    Column, Line, Match, Point, RegexSearch, Scroll, ScrollbackPosition, SearchDirection,
    SelectionType,
};
pub use sessions::{ShellProfile, TerminalId, Terminals};
pub use tasks::{TaskId, TaskPanel};
