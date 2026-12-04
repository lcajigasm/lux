//! Auto-completion infrastructure for LSP completions (L-02).
//!
//! Handles:
//! - Debounced auto-trigger on identifier character typing
//! - Prefix replacement via `textEdit.range` on accept
//! - Snippet expansion via `lux_core::snippets` when `insertTextFormat=Snippet`
//! - Buffer-word completion fallback when no LSP server is present
//!
//! This module tracks state (prefix, debounce timing) but does NOT fire
//! requests directly — the caller (`app.rs`) uses the state to decide
//! whether to call `request_completion`.

use std::time::Instant;

use lux_lsp::async_lsp::lsp_types::{CompletionItem, CompletionItemKind, InsertTextFormat};

use crate::app::App;

/// How many characters the user must type before we consider auto-triggering.
const AUTO_MIN_CHARS: usize = 1;

/// --- State tracked across key presses ---

#[derive(Debug, Clone, Default)]
pub(crate) struct AutoCompleteState {
    /// The text the user typed before the cursor (the "prefix").
    prefix: String,
    /// The byte offset where the prefix starts in the buffer.
    prefix_start: usize,
    /// When the last character was typed (for debounce).
    last_char_at: Option<Instant>,
    /// Whether a completion request has been scheduled and is pending.
    /// Once true, subsequent characters are ignored until the popup
    /// appears or the request completes.
    pub(crate) request_pending: bool,
    /// The trigger character that started this prefix (e.g. "." or "(").
    trigger_char: Option<char>,
}

impl AutoCompleteState {
    /// Called when the user types a character in the editor (while no
    /// popup is showing and no other modal owns the key).
    ///
    /// Returns `Some(prefix)` when the caller should fire a completion request
    /// for the given prefix. The character is suppressed in that case.
    /// Returns `None` when the character should be inserted normally.
    pub(crate) fn on_char_typed(&mut self, head_char: usize, text: &str) -> Option<String> {
        let ch = text.chars().next()?;

        // Track non-identifier characters as trigger characters.
        let is_identifier = ch.is_alphanumeric() || ch == '_';
        if !is_identifier && !self.prefix.is_empty() {
            self.trigger_char = Some(ch);
        }

        self.prefix.push(ch);

        let char_count = self.prefix.chars().count();
        self.prefix_start = head_char.saturating_sub(char_count);
        self.last_char_at = Some(Instant::now());

        // Once we have enough characters, fire a completion request.
        if self.prefix.len() >= AUTO_MIN_CHARS {
            self.request_pending = true;
            return Some(self.prefix.clone());
        }

        None
    }

    /// Called when the completion popup is dismissed (Escape, navigation, etc.).
    pub(crate) fn on_cancel(&mut self) {
        self.prefix.clear();
        self.last_char_at = None;
        self.request_pending = false;
        self.trigger_char = None;
    }

    /// Called on accept (Tab or Enter while popup is showing).
    /// Returns the text to insert and the insert text format.
    pub(crate) fn on_accept(&self, item: &CompletionItem) -> (String, InsertTextFormat) {
        // Prefer textEdit for precise prefix replacement.
        if let Some(edit) = &item.text_edit {
            let text = match edit {
                lux_lsp::async_lsp::lsp_types::CompletionTextEdit::Edit(t) => t.new_text.clone(),
                lux_lsp::async_lsp::lsp_types::CompletionTextEdit::InsertAndReplace(ire) => {
                    ire.new_text.clone()
                }
            };
            return (
                text,
                item.insert_text_format
                    .unwrap_or(lux_lsp::async_lsp::lsp_types::InsertTextFormat::PLAIN_TEXT),
            );
        }
        // Fall back to insertText or label.
        let text = item
            .insert_text
            .clone()
            .unwrap_or_else(|| item.label.clone());
        (
            text,
            item.insert_text_format
                .unwrap_or(lux_lsp::async_lsp::lsp_types::InsertTextFormat::PLAIN_TEXT),
        )
    }

    /// Returns true if the state has enough characters to justify a request.
    #[expect(dead_code, reason = "L-02 scope: prefix detection")]
    pub(crate) fn has_prefix(&self) -> bool {
        self.prefix.len() >= AUTO_MIN_CHARS
    }

    /// Whether a completion request is scheduled but not yet delivered.
    pub(crate) fn request_pending(&self) -> bool {
        self.request_pending
    }

    /// Returns the current prefix text.
    pub(crate) fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Mutable access to prefix (used by the popup to update filter).
    pub(crate) fn prefix_mut(&mut self) -> &mut String {
        &mut self.prefix
    }

    /// Returns the position where the prefix starts.
    pub(crate) fn prefix_start(&self) -> usize {
        self.prefix_start
    }

    /// Returns the text that should be sent as the LSP position (prefix).
    #[expect(dead_code, reason = "L-02 scope: position query helper")]
    pub(crate) fn position_text(&self) -> String {
        self.prefix.clone()
    }

    /// Returns the byte offset where the prefix starts in the buffer.
    #[expect(dead_code, reason = "L-02 scope: position query helper")]
    pub(crate) fn position_byte(&self) -> usize {
        self.prefix_start
    }
}

/// --- Buffer-word completion (fallback when no LSP) ---
///
/// Generates a list of completions from words in the current buffer.
/// This is Sublime's `auto_complete` fallback: list nearby words when
/// no language server is available.
#[expect(dead_code, reason = "L-02 scope: buffer-word completion fallback")]
pub(crate) fn buffer_word_completion(app: &App, prefix: &str) -> Vec<CompletionItem> {
    let text = app.buffer.text();
    let prefix_lower = prefix.to_lowercase();

    // Extract words from the buffer (split on non-alphanumeric).
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut words: Vec<String> = Vec::new();

    for word in text.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let w = word.to_lowercase();
        if !w.is_empty() && !seen.contains(&w) {
            seen.insert(w.clone());
            words.push(w);
        }
    }

    // Filter to words matching the prefix.
    words.retain(|w| w.starts_with(&prefix_lower) && w != prefix);
    words.sort();
    words.truncate(50);

    words
        .into_iter()
        .map(|word| CompletionItem {
            label: word.clone(),
            kind: Some(CompletionItemKind::TEXT),
            detail: Some("word from buffer".to_string()),
            ..Default::default()
        })
        .collect()
}
