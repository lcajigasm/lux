//! Incremental document synchronization: `didOpen`/`didChange`/`didSave`/
//! `didClose`, sending `textDocument/didChange` as the ranges that actually
//! changed -- not the whole document -- whenever the server negotiated
//! incremental sync, with a correct full-document fallback otherwise.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex as StdMutex};

use async_lsp::LanguageServer;
use async_lsp::lsp_types::{
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DidSaveTextDocumentParams, Range, ServerCapabilities, TextDocumentContentChangeEvent,
    TextDocumentIdentifier, TextDocumentItem, TextDocumentSyncCapability, TextDocumentSyncKind,
    TextDocumentSyncSaveOptions, Url, VersionedTextDocumentIdentifier,
};

use ropey::Rope;

use crate::session::ServerSession;
pub use text::CharEdit;
use text::apply_text_edit;

/// A single edit to apply to an open document: replace `range` with
/// `new_text`. `range` uses UTF-16 code unit columns, per the LSP spec's
/// default position encoding.
#[derive(Debug, Clone)]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
}

impl From<async_lsp::lsp_types::TextEdit> for TextEdit {
    fn from(edit: async_lsp::lsp_types::TextEdit) -> Self {
        Self {
            range: edit.range,
            new_text: edit.new_text,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("workspace edit targets an obsolete version of {0}")]
    StaleVersion(Url),
    #[error("workspace edit contains invalid or overlapping ranges in {0}")]
    InvalidRange(Url),
    #[error("language server is not connected")]
    NotConnected,
    #[error("document {0} is not open")]
    NotOpen(Url),
    #[error("failed to notify the language server: {0}")]
    Notify(#[from] async_lsp::Error),
}

pub(crate) type Documents = Arc<StdMutex<HashMap<Url, OpenDocument>>>;

pub(crate) struct OpenDocument {
    language_id: String,
    pub(crate) version: i32,
    text: Rope,
}

/// Tracks one session's open documents and speaks `didOpen`/`didChange`/
/// `didSave`/`didClose` to it. Survives a crash restart: once the
/// underlying [`ServerSession`] reconnects, every still-open document is
/// replayed as a fresh `didOpen` (the new server process has no memory of
/// the old one's state).
pub struct DocumentSync {
    session: Arc<ServerSession>,
    documents: Documents,
}

impl DocumentSync {
    pub fn new(session: Arc<ServerSession>) -> Arc<Self> {
        Arc::new(Self {
            documents: Arc::clone(&session.documents),
            session,
        })
    }

    /// Send `didOpen` and start tracking `uri` for subsequent `didChange`.
    pub fn open(
        &self,
        uri: Url,
        language_id: impl Into<String>,
        text: String,
    ) -> Result<(), SyncError> {
        let language_id = language_id.into();
        let mut documents = self.documents.lock().expect("documents poisoned");
        let mut socket = self.session.socket().ok_or(SyncError::NotConnected)?;
        socket.did_open(DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri: uri.clone(),
                language_id: language_id.clone(),
                version: 0,
                text: text.clone(),
            },
        })?;
        documents.insert(
            uri,
            OpenDocument {
                language_id,
                version: 0,
                text: Rope::from_str(&text),
            },
        );
        Ok(())
    }

    /// Apply `edits` locally and send them on as `didChange`: one
    /// incremental range per edit when the server negotiated
    /// [`TextDocumentSyncKind::INCREMENTAL`], or the whole resulting
    /// document in a single change event for [`TextDocumentSyncKind::FULL`].
    pub fn change(&self, uri: &Url, mut edits: Vec<TextEdit>) -> Result<(), SyncError> {
        if edits.is_empty() {
            return Ok(());
        }
        sort_edits_for_application(&mut edits);
        let mut documents = self.documents.lock().expect("documents poisoned");
        let mut socket = self.session.socket().ok_or(SyncError::NotConnected)?;
        let sync_kind = self.negotiated_change_kind();
        let params = {
            let doc = documents
                .get_mut(uri)
                .ok_or_else(|| SyncError::NotOpen(uri.clone()))?;
            for edit in &edits {
                apply_text_edit(&mut doc.text, edit);
            }
            doc.version += 1;
            DidChangeTextDocumentParams {
                text_document: VersionedTextDocumentIdentifier {
                    uri: uri.clone(),
                    version: doc.version,
                },
                content_changes: content_changes_for(sync_kind, &edits, &doc.text),
            }
        };
        socket.did_change(params)?;
        Ok(())
    }

    /// Apply a set of edits to *multiple* already-open documents as one
    /// atomic unit: either every targeted file's edits land (and are sent
    /// to the server) or, if any target document is not currently open,
    /// none are -- nothing is mutated until every target has been
    /// confirmed open. Used by `code_actions` to apply a `WorkspaceEdit`
    /// transactionally, including edits spanning several files.
    pub fn apply_all(&self, edits_by_uri: &BTreeMap<Url, Vec<TextEdit>>) -> Result<(), SyncError> {
        self.apply_versioned(edits_by_uri, &BTreeMap::new())
    }

    pub(crate) fn apply_versioned(
        &self,
        edits_by_uri: &BTreeMap<Url, Vec<TextEdit>>,
        versions: &BTreeMap<Url, Vec<i32>>,
    ) -> Result<(), SyncError> {
        if edits_by_uri.values().all(Vec::is_empty) {
            return Ok(());
        }
        let mut documents = self.documents.lock().expect("documents poisoned");
        let mut socket = self.session.socket().ok_or(SyncError::NotConnected)?;
        let sync_kind = self.negotiated_change_kind();

        // Sorted once up front so both the local fold below and the
        // `content_changes` sent to the server use the exact same,
        // position-safe order (see `sort_edits_for_application`).
        let mut sorted_edits: BTreeMap<&Url, Vec<TextEdit>> = BTreeMap::new();
        for (uri, edits) in edits_by_uri {
            if edits.is_empty() {
                continue;
            }
            let mut edits = edits.clone();
            sort_edits_for_application(&mut edits);
            sorted_edits.insert(uri, edits);
        }

        // Phase 1: validate every target is open and compute its new text
        // -- no mutation yet, so a single missing document aborts the
        // whole call before anything changes.
        let mut computed = Vec::with_capacity(sorted_edits.len());
        for (&uri, edits) in &sorted_edits {
            let doc = documents
                .get(uri)
                .ok_or_else(|| SyncError::NotOpen(uri.clone()))?;
            if versions
                .get(uri)
                .is_some_and(|expected| expected.iter().any(|&v| v != doc.version))
            {
                return Err(SyncError::StaleVersion(uri.clone()));
            }
            let current = &doc.text;
            if !validation::valid_ranges(current, edits) {
                return Err(SyncError::InvalidRange(uri.clone()));
            }
            let mut new_text = current.clone();
            for edit in edits {
                apply_text_edit(&mut new_text, edit);
            }
            computed.push((uri.clone(), new_text));
        }

        // Phase 2: commit -- every entry is guaranteed present, since
        // phase 1 already checked.
        for (uri, new_text) in computed {
            let doc = documents.get_mut(&uri).expect("checked open in phase 1");
            doc.text = new_text;
            doc.version += 1;
            let params = DidChangeTextDocumentParams {
                text_document: VersionedTextDocumentIdentifier {
                    uri: uri.clone(),
                    version: doc.version,
                },
                content_changes: content_changes_for(sync_kind, &sorted_edits[&uri], &doc.text),
            };
            let _ = socket.did_change(params);
        }
        Ok(())
    }

    /// Current server-side version of a synchronized open document.
    pub fn version(&self, uri: &Url) -> Option<i32> {
        self.documents
            .lock()
            .expect("documents poisoned")
            .get(uri)
            .map(|d| d.version)
    }

    /// The current known text of an open document, if any -- e.g. to
    /// confirm a `code_actions::apply` actually landed.
    pub fn text(&self, uri: &Url) -> Option<String> {
        self.documents
            .lock()
            .expect("documents poisoned")
            .get(uri)
            .map(|doc| doc.text.to_string())
    }

    /// Send `didSave`, including the current text only if the server asked
    /// for it (`TextDocumentSyncOptions::save::include_text`).
    pub fn save(&self, uri: &Url) -> Result<(), SyncError> {
        let mut socket = self.session.socket().ok_or(SyncError::NotConnected)?;
        let want_text = self.save_wants_text();
        let text = {
            let documents = self.documents.lock().expect("documents poisoned");
            let doc = documents
                .get(uri)
                .ok_or_else(|| SyncError::NotOpen(uri.clone()))?;
            want_text.then(|| doc.text.to_string())
        };
        socket.did_save(DidSaveTextDocumentParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            text,
        })?;
        Ok(())
    }

    /// Send `didClose` and stop tracking `uri`.
    pub fn close(&self, uri: &Url) -> Result<(), SyncError> {
        // Closing during a restart must prevent a later replay.
        let mut documents = self.documents.lock().expect("documents poisoned");
        documents
            .remove(uri)
            .ok_or_else(|| SyncError::NotOpen(uri.clone()))?;
        let Some(mut socket) = self.session.socket() else {
            return Ok(());
        };
        socket.did_close(DidCloseTextDocumentParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
        })?;
        Ok(())
    }

    pub fn is_open(&self, uri: &Url) -> bool {
        self.documents
            .lock()
            .expect("documents poisoned")
            .contains_key(uri)
    }

    fn negotiated_change_kind(&self) -> TextDocumentSyncKind {
        change_kind_for(self.capabilities().as_ref())
    }

    fn save_wants_text(&self) -> bool {
        save_wants_text_for(self.capabilities().as_ref())
    }

    fn capabilities(&self) -> Option<ServerCapabilities> {
        self.session.watch().borrow().capabilities.clone()
    }
}

/// Queue the latest document states before exposing the new connection.
/// Keep versions monotonic across restarts to reject obsolete replies.
pub(crate) fn replay_open_documents(
    documents: &HashMap<Url, OpenDocument>,
    socket: &mut async_lsp::ServerSocket,
) {
    for (uri, doc) in documents {
        let _ = socket.did_open(DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri: uri.clone(),
                language_id: doc.language_id.clone(),
                version: doc.version,
                text: doc.text.to_string(),
            },
        });
    }
}

/// The `didChange` content-change shape to use, per the server's negotiated
/// `textDocument/didChange` capability. Defaults to `FULL` (always valid,
/// just less efficient) when the server didn't specify -- never guesses
/// `INCREMENTAL` without the server asking for it.
fn change_kind_for(capabilities: Option<&ServerCapabilities>) -> TextDocumentSyncKind {
    match capabilities.and_then(|c| c.text_document_sync.clone()) {
        Some(TextDocumentSyncCapability::Kind(kind)) => kind,
        Some(TextDocumentSyncCapability::Options(options)) => {
            options.change.unwrap_or(TextDocumentSyncKind::FULL)
        }
        None => TextDocumentSyncKind::FULL,
    }
}

/// Whether `didSave` should include the document's full text, per
/// `TextDocumentSyncOptions::save::include_text`.
fn save_wants_text_for(capabilities: Option<&ServerCapabilities>) -> bool {
    let Some(TextDocumentSyncCapability::Options(options)) =
        capabilities.and_then(|c| c.text_document_sync.clone())
    else {
        return false;
    };
    match options.save {
        Some(TextDocumentSyncSaveOptions::SaveOptions(save)) => save.include_text.unwrap_or(false),
        Some(TextDocumentSyncSaveOptions::Supported(_)) | None => false,
    }
}

/// LSP `TextEdit` ranges within one file are always relative to the
/// *original* document, never to a state some earlier edit in the same
/// batch already produced. Applying them in array order via naive
/// sequential folding is only safe if none of them shift line/column
/// positions -- which a rename touching the same file more than once
/// routinely does. Sorting by descending start position first (last edit
/// in the document applied first) keeps every not-yet-applied edit's
/// coordinates valid: at the moment it's applied, nothing at or before
/// its own range has been touched yet.
fn sort_edits_for_application(edits: &mut [TextEdit]) {
    // LSP inserts at the same offset must appear in array order.
    edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
    edits.reverse();
}

/// Build the `didChange` content-change list for `edits`: one range per
/// edit for [`TextDocumentSyncKind::INCREMENTAL`], or the whole
/// `full_text_after` in a single event for anything else (including
/// `FULL`, the safe default).
fn content_changes_for(
    sync_kind: TextDocumentSyncKind,
    edits: &[TextEdit],
    full_text_after: &Rope,
) -> Vec<TextDocumentContentChangeEvent> {
    if sync_kind != TextDocumentSyncKind::INCREMENTAL {
        vec![replace::full_text_change(full_text_after.to_string())]
    } else {
        edits
            .iter()
            .cloned()
            .map(|edit| TextDocumentContentChangeEvent {
                range: Some(edit.range),
                range_length: None,
                text: edit.new_text,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_lsp::lsp_types::Position;

    fn pos(line: u32, character: u32) -> Position {
        Position { line, character }
    }

    fn range(start: Position, end: Position) -> Range {
        Range { start, end }
    }

    fn apply_edits_in_order(text: &str, edits: &mut [TextEdit]) -> String {
        sort_edits_for_application(edits);
        let mut result = Rope::from_str(text);
        for edit in edits.iter() {
            apply_text_edit(&mut result, edit);
        }
        result.to_string()
    }

    #[test]
    fn multiple_edits_on_one_line_apply_correctly_even_when_an_earlier_one_shifts_length() {
        // Two occurrences of "x" on the same line, as a rename touching the
        // same file more than once would produce. Renaming the *first* "x"
        // to the longer "index" shifts every later column on the line;
        // applying edits last-in-document-first (rather than naive array
        // order) is what keeps the second edit's original coordinates
        // valid.
        let text = "let x = x + 1;\n";
        let mut edits = vec![
            TextEdit {
                range: range(pos(0, 4), pos(0, 5)),
                new_text: "index".into(),
            },
            TextEdit {
                range: range(pos(0, 8), pos(0, 9)),
                new_text: "index".into(),
            },
        ];
        assert_eq!(
            apply_edits_in_order(text, &mut edits),
            "let index = index + 1;\n"
        );
    }

    #[test]
    fn edit_order_in_the_input_array_does_not_change_the_result() {
        // Same two edits as above, listed in the opposite array order --
        // `sort_edits_for_application` normalizes this, so the outcome
        // must be identical either way.
        let text = "let x = x + 1;\n";
        let mut edits = vec![
            TextEdit {
                range: range(pos(0, 8), pos(0, 9)),
                new_text: "index".into(),
            },
            TextEdit {
                range: range(pos(0, 4), pos(0, 5)),
                new_text: "index".into(),
            },
        ];
        assert_eq!(
            apply_edits_in_order(text, &mut edits),
            "let index = index + 1;\n"
        );
    }

    fn sync_options(
        change: Option<TextDocumentSyncKind>,
        save: Option<TextDocumentSyncSaveOptions>,
    ) -> ServerCapabilities {
        ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncCapability::Options(
                async_lsp::lsp_types::TextDocumentSyncOptions {
                    open_close: Some(true),
                    change,
                    save,
                    ..Default::default()
                },
            )),
            ..Default::default()
        }
    }

    #[test]
    fn reads_incremental_from_a_bare_kind_capability() {
        let caps = ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncCapability::Kind(
                TextDocumentSyncKind::INCREMENTAL,
            )),
            ..Default::default()
        };
        assert_eq!(
            change_kind_for(Some(&caps)),
            TextDocumentSyncKind::INCREMENTAL
        );
    }

    #[test]
    fn reads_incremental_from_sync_options() {
        let caps = sync_options(Some(TextDocumentSyncKind::INCREMENTAL), None);
        assert_eq!(
            change_kind_for(Some(&caps)),
            TextDocumentSyncKind::INCREMENTAL
        );
    }

    #[test]
    fn defaults_to_full_when_unspecified() {
        assert_eq!(change_kind_for(None), TextDocumentSyncKind::FULL);
        let caps = sync_options(None, None);
        assert_eq!(change_kind_for(Some(&caps)), TextDocumentSyncKind::FULL);
    }

    #[test]
    fn save_text_follows_include_text_flag() {
        assert!(!save_wants_text_for(None));
        let no_flag = sync_options(None, Some(TextDocumentSyncSaveOptions::Supported(true)));
        assert!(!save_wants_text_for(Some(&no_flag)));
        let wants_text = sync_options(
            None,
            Some(TextDocumentSyncSaveOptions::SaveOptions(
                async_lsp::lsp_types::SaveOptions {
                    include_text: Some(true),
                },
            )),
        );
        assert!(save_wants_text_for(Some(&wants_text)));
    }
}

mod edit;
mod replace;
mod text;
mod validation;

/// End-to-end tests against a real `rust-analyzer` -- see `sync/real_server.rs`.
#[cfg(test)]
mod real_server;
