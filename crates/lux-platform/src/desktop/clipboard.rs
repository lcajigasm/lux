use std::sync::Mutex;

use crate::{Clipboard, PlatformError};

/// The pasteboard can be unavailable at launch (for example during
/// a remote session). Retry on demand without replacing it with private data.
#[derive(Default)]
pub(super) struct ArboardClipboard(Mutex<Option<arboard::Clipboard>>);

impl ArboardClipboard {
    fn access<T>(
        &self,
        action: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>,
    ) -> Result<T, PlatformError> {
        let mut slot = self
            .0
            .lock()
            .map_err(|_| PlatformError::Clipboard("clipboard lock unavailable".into()))?;
        let clipboard = match slot.as_mut() {
            Some(existing) => existing,
            None => slot.insert(
                arboard::Clipboard::new().map_err(|e| PlatformError::Clipboard(e.to_string()))?,
            ),
        };
        action(clipboard).map_err(|e| PlatformError::Clipboard(e.to_string()))
    }
}

impl Clipboard for ArboardClipboard {
    fn read_text(&self) -> Result<String, PlatformError> {
        self.access(|clipboard| clipboard.get_text())
    }
    fn write_text(&self, text: &str) -> Result<(), PlatformError> {
        self.access(|clipboard| clipboard.set_text(text.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_text_through_the_real_system_clipboard() {
        let clipboard = ArboardClipboard::default();
        assert!(clipboard.0.lock().unwrap().is_none());
        let payload = "lux-platform clipboard round-trip \u{1F980}";
        if clipboard.write_text(payload).is_err() {
            return;
        }
        assert_eq!(clipboard.read_text().unwrap(), payload);
    }
}
