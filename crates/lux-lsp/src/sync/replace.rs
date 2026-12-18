//! Whole-document replacement for [`DocumentSync`].
//!
//! A change event without a range carries the full new text. The LSP spec
//! accepts it whatever sync kind the server negotiated, so this is the safe
//! way to resynchronize a document after edits the client did not track as
//! ranges (undo, reload, a late session handshake).

use async_lsp::LanguageServer;
use async_lsp::lsp_types::{
    DidChangeTextDocumentParams, TextDocumentContentChangeEvent, Url,
    VersionedTextDocumentIdentifier,
};

use super::{DocumentSync, SyncError};

/// The change event that replaces a whole document with `text`.
pub(crate) fn full_text_change(text: String) -> TextDocumentContentChangeEvent {
    TextDocumentContentChangeEvent {
        range: None,
        range_length: None,
        text,
    }
}

impl DocumentSync {
    /// Replace the whole text of the open document `uri` and send it as one
    /// full-content `didChange`. Does nothing if the text is unchanged.
    pub fn replace_all(&self, uri: &Url, text: String) -> Result<(), SyncError> {
        let mut documents = self.documents.lock().expect("documents poisoned");
        let params = {
            let doc = documents
                .get_mut(uri)
                .ok_or_else(|| SyncError::NotOpen(uri.clone()))?;
            if doc.text == text.as_str() {
                return Ok(());
            }
            doc.text = ropey::Rope::from_str(&text);
            doc.version += 1;
            DidChangeTextDocumentParams {
                text_document: VersionedTextDocumentIdentifier {
                    uri: uri.clone(),
                    version: doc.version,
                },
                content_changes: vec![full_text_change(text)],
            }
        };
        // Edits during a disconnect remain in the mirror for didOpen replay.
        if let Some(mut socket) = self.session.socket() {
            socket.did_change(params)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::full_text_change;

    #[test]
    fn a_full_text_change_has_no_range() {
        let change = full_text_change("fn main() {}\n".into());
        assert!(change.range.is_none());
        assert!(change.range_length.is_none());
        assert_eq!(change.text, "fn main() {}\n");
    }
}
