//! Keep keyboard input and paste ordered without blocking the window on a full PTY.
use super::{Pty, PtyError};
use alacritty_terminal::term::TermMode;
use std::io::{self, Write};
use std::sync::{Arc, mpsc};

impl Pty {
    /// Queue a complete event. A busy child cannot stall the UI or consume
    /// unbounded memory. A full queue rejects the whole event.
    pub fn enqueue_input(&mut self, input: Vec<u8>) -> Result<(), PtyError> {
        if self.input.is_none() {
            let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(64);
            let writer = Arc::clone(&self.writer);
            std::thread::Builder::new()
                .name("lux-pty-input".into())
                .spawn(move || {
                    for bytes in rx {
                        let Ok(mut writer) = writer.lock() else { break };
                        if writer.write_all(&bytes).is_err() {
                            break;
                        }
                    }
                })?;
            self.input = Some(tx);
        }
        self.input
            .as_ref()
            .unwrap()
            .try_send(input)
            .map_err(|error| {
                PtyError::Io(match error {
                    mpsc::TrySendError::Full(_) => {
                        io::Error::new(io::ErrorKind::WouldBlock, "terminal input queue full")
                    }
                    mpsc::TrySendError::Disconnected(_) => {
                        io::Error::new(io::ErrorKind::BrokenPipe, "terminal input closed")
                    }
                })
            })
    }

    /// Forward Unicode clipboard text to the foreground program. Preserve
    /// multi-line pastes only when the program requested bracketed paste.
    pub fn paste(&mut self, text: &str) -> Result<(), PtyError> {
        let bracketed = self.term.lock().mode().contains(TermMode::BRACKETED_PASTE);
        self.enqueue_input(paste_bytes(text, bracketed)?)
    }
}

fn paste_bytes(text: &str, bracketed: bool) -> io::Result<Vec<u8>> {
    if text.len() > 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "terminal paste exceeds 1 MiB",
        ));
    }
    if text
        .chars()
        .any(|ch| ch.is_control() && !(bracketed && matches!(ch, '\r' | '\n' | '\t')))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "terminal rejected control characters or unbracketed multiline paste",
        ));
    }
    Ok(if bracketed {
        format!("\x1b[200~{text}\x1b[201~").into_bytes()
    } else {
        text.as_bytes().to_vec()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_survives_and_escaped_terminators_are_rejected() {
        assert_eq!(paste_bytes("あ🙂á", false).unwrap(), "あ🙂á".as_bytes());
        assert_eq!(
            paste_bytes("á\nβ", true).unwrap(),
            "\x1b[200~á\nβ\x1b[201~".as_bytes()
        );
        for text in ["a\x1b[201~b", "abc\0", "a\u{9b}201~", "a\u{7f}"] {
            assert!(paste_bytes(text, true).is_err());
        }
        assert!(paste_bytes("echo x\n", false).is_err());
        assert!(paste_bytes(&"x".repeat(1024 * 1024 + 1), false).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn paste_and_enter_arrive_in_order_at_a_real_pty() {
        use super::super::{CommandBuilder, PtyNotify, PtySize};
        let mut cmd = CommandBuilder::new("/bin/sh");
        cmd.args(["-c", "read -r value; printf 'received=%s\\n' \"$value\""]);
        let (tx, rx) = mpsc::channel();
        let mut pty = Pty::spawn_with(
            cmd,
            PtySize::default(),
            PtyNotify {
                output: None,
                exit: Some(Box::new(move |_| {
                    let _ = tx.send(());
                })),
            },
        )
        .unwrap();
        pty.paste("café λ").unwrap();
        pty.enqueue_input(vec![b'\r']).unwrap();
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        assert!(
            pty.snapshot().contains("received=café λ"),
            "{}",
            pty.snapshot()
        );
        pty.kill_and_wait().unwrap();
    }
}
