//! Reduced-motion preference: when set, the UI must not blink or animate.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Motion {
    pub reduced: bool,
}

impl Motion {
    /// A steady caret stays in its visible phase even on redraws that
    /// scrolling, typing or another pane triggered between blink deadlines.
    pub fn caret_elapsed(self, elapsed: std::time::Duration) -> std::time::Duration {
        if self.reduced {
            std::time::Duration::ZERO
        } else {
            elapsed
        }
    }

    pub fn cursor_blinks(self) -> bool {
        !self.reduced
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_motion_disables_cursor_blink() {
        assert!(Motion { reduced: false }.cursor_blinks());
        assert!(!Motion { reduced: true }.cursor_blinks());
        let elapsed = std::time::Duration::from_millis(650);
        assert_eq!(Motion { reduced: false }.caret_elapsed(elapsed), elapsed);
        assert_eq!(
            Motion { reduced: true }.caret_elapsed(elapsed),
            std::time::Duration::ZERO
        );
    }
}
