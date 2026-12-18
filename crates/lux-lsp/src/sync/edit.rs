//! Client edits sent to the server as they happen.
//!
//! The editor already knows each edit as "remove these chars, insert this
//! text", in the order it applied them. With incremental sync each one
//! becomes one ranged change event, in that order (the spec applies a
//! `didChange`'s events in sequence), so a keystroke sends the keystroke,
//! not the document.

use async_lsp::LanguageServer;
use async_lsp::lsp_types::{
    DidChangeTextDocumentParams, TextDocumentContentChangeEvent, TextDocumentSyncKind, Url,
    VersionedTextDocumentIdentifier,
};
use ropey::Rope;

use super::replace::full_text_change;
use super::text::{CharEdit, apply_char_edit, lsp_change};
use super::{DocumentSync, SyncError};

impl DocumentSync {
    /// Applies `edits` (in order, each in the text the previous one left)
    /// to the open document `uri` and sends them as one `didChange`.
    /// Returns the document's length in chars afterwards, so the caller can
    /// check the mirror still matches its own text.
    ///
    /// A server that negotiated [`TextDocumentSyncKind::FULL`] gets the
    /// whole text: that is what it asked for.
    pub fn edit(&self, uri: &Url, edits: &[CharEdit<'_>]) -> Result<usize, SyncError> {
        let mut documents = self.documents.lock().expect("documents poisoned");
        let incremental = self.negotiated_change_kind() == TextDocumentSyncKind::INCREMENTAL;
        let (params, len) = {
            let doc = documents
                .get_mut(uri)
                .ok_or_else(|| SyncError::NotOpen(uri.clone()))?;
            if edits.is_empty() {
                return Ok(doc.text.len_chars());
            }
            let changes = apply_char_edits(&mut doc.text, edits, incremental);
            doc.version += 1;
            let params = DidChangeTextDocumentParams {
                text_document: VersionedTextDocumentIdentifier {
                    uri: uri.clone(),
                    version: doc.version,
                },
                content_changes: changes,
            };
            (params, doc.text.len_chars())
        };
        // Edits during a disconnect remain in the mirror for didOpen replay.
        if let Some(mut socket) = self.session.socket() {
            socket.did_change(params)?;
        }
        Ok(len)
    }
}

/// Applies `edits` to `text` and returns the change events that bring a
/// server's copy along: one ranged event per edit, or the final text in one
/// event when the server is not `incremental`.
fn apply_char_edits(
    text: &mut Rope,
    edits: &[CharEdit<'_>],
    incremental: bool,
) -> Vec<TextDocumentContentChangeEvent> {
    let mut changes = Vec::with_capacity(if incremental { edits.len() } else { 1 });
    for edit in edits {
        if incremental {
            let (range, inserted) = lsp_change(text, edit);
            changes.push(TextDocumentContentChangeEvent {
                range: Some(range),
                range_length: None,
                text: inserted,
            });
        }
        apply_char_edit(text, edit);
    }
    if !incremental {
        changes.push(full_text_change(text.to_string()));
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::TextEdit;
    use crate::sync::text::apply_text_edit;

    /// What a server does with `changes`: each ranged event in order, a
    /// rangeless one replaces everything.
    fn server_side(text: &str, changes: &[TextDocumentContentChangeEvent]) -> String {
        let mut rope = Rope::from_str(text);
        for change in changes {
            match change.range {
                Some(range) => apply_text_edit(
                    &mut rope,
                    &TextEdit {
                        range,
                        new_text: change.text.clone(),
                    },
                ),
                None => rope = Rope::from_str(&change.text),
            }
        }
        rope.to_string()
    }

    #[test]
    fn random_edit_batches_leave_the_server_with_the_same_text() {
        const PIECES: [&str; 8] = ["", "a", "é", "😀", "\n", "\r\n", "fn x() {}\n", "ü\nz"];
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 33) as usize) % bound.max(1)
        };
        for incremental in [true, false] {
            let mut client = Rope::from_str("let a = 1;\r\nlet b = 'é';\n😀\n");
            for _ in 0..500 {
                let before = client.to_string();
                let mut owned = Vec::new();
                let mut scratch = client.clone();
                for _ in 0..1 + next(4) {
                    let start = next(scratch.len_chars() + 1);
                    let removed = next((scratch.len_chars() - start).min(4) + 1);
                    let inserted = PIECES[next(PIECES.len())];
                    let edit = CharEdit {
                        start,
                        removed,
                        inserted,
                    };
                    apply_char_edit(&mut scratch, &edit);
                    owned.push(edit);
                }
                let changes = apply_char_edits(&mut client, &owned, incremental);
                assert_eq!(client, scratch);
                assert_eq!(server_side(&before, &changes), client.to_string());
                if incremental {
                    assert!(changes.iter().all(|change| change.range.is_some()));
                } else {
                    assert_eq!(changes.len(), 1);
                }
            }
        }
    }

    #[test]
    fn a_keystroke_on_a_large_document_sends_only_the_keystroke() {
        let mut text = Rope::from_str(&"let value = compute(42);\n".repeat(100_000));
        let keystroke = [CharEdit {
            start: text.len_chars() / 2,
            removed: 0,
            inserted: "x",
        }];
        let (changes, bytes) =
            crate::counting_alloc::allocated_by(|| apply_char_edits(&mut text, &keystroke, true));
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].text, "x");
        // The rope copies the path to the edited leaf, nothing like the
        // 2.5 MB document.
        assert!(bytes < 16 * 1024, "allocated {bytes} bytes");
    }
}
