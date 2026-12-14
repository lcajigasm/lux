//! Auto-completion state, trigger detection, and offline buffer-word fallback (L-02).
//!
//! Tracks completion request generation (for staleness rejection), pending
//! request status, and Replace vs Insert mode (Sublime LSP parity). Prefix and
//! word bounds are always derived directly from the live buffer so cursor
//! motion, undo, and edits can never leave completion offsets out of sync.

use std::collections::HashMap;
use std::sync::Arc;

use lux_core::buffer::Buffer;
use lux_lsp::ServerSession;
use lux_lsp::async_lsp::lsp_types::{CompletionItem, CompletionItemKind};

/// Minimum identifier characters required to auto-trigger completion.
pub(crate) const AUTO_MIN_CHARS: usize = 1;

/// Maximum number of buffer-word candidates returned for offline fallback.
const MAX_BUFFER_WORDS: usize = 50;

/// How accepting a completion handles text immediately after the cursor
/// (Sublime LSP / VS Code `InsertReplaceEdit` parity).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum CompletionMode {
    /// Replace the full identifier under the cursor (Sublime LSP default).
    #[default]
    Replace,
    /// Replace only the prefix before the cursor, preserving any trailing suffix.
    Insert,
}

impl CompletionMode {
    pub(crate) fn from_setting(value: &str) -> Self {
        match value {
            "insert" => Self::Insert,
            _ => Self::Replace,
        }
    }

    pub(crate) fn toggle(self) -> Self {
        match self {
            Self::Replace => Self::Insert,
            Self::Insert => Self::Replace,
        }
    }
}

/// Completion request tracking across keystrokes.
#[derive(Debug, Clone, Default)]
pub(crate) struct AutoCompleteState {
    generation: u64,
    pub(crate) request_pending: bool,
    pending_anchor: Option<usize>,
    mode: CompletionMode,
}

impl AutoCompleteState {
    /// Bumps and returns the monotonic request generation. Any earlier in-flight
    /// completion or resolve reply carrying a smaller generation is discarded.
    pub(crate) fn next_generation(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    pub(crate) fn mark_pending(&mut self, anchor_char: usize) {
        self.request_pending = true;
        self.pending_anchor = Some(anchor_char);
    }

    pub(crate) fn is_pending_for(&self, anchor_char: usize) -> bool {
        self.request_pending && self.pending_anchor == Some(anchor_char)
    }

    pub(crate) fn finish_request(&mut self, generation: u64) -> bool {
        if generation != self.generation {
            return false;
        }
        self.request_pending = false;
        self.pending_anchor = None;
        true
    }

    /// Cancels any active/pending completion session so late replies are ignored.
    pub(crate) fn on_cancel(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.request_pending = false;
        self.pending_anchor = None;
    }

    pub(crate) fn mode(&self) -> CompletionMode {
        self.mode
    }

    pub(crate) fn set_mode(&mut self, mode: CompletionMode) {
        self.mode = mode;
    }
}

/// Returns true for characters that belong to an identifier token.
pub(crate) fn is_identifier_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

/// Returns true if `ch` is advertised as a completion trigger character by
/// `session`'s `completionProvider` capabilities.
pub(crate) fn is_trigger_char(session: Option<&Arc<ServerSession>>, ch: char) -> bool {
    let Some(session) = session else {
        return false;
    };
    let state = session.watch();
    let borrowed = state.borrow();
    let Some(triggers) = borrowed
        .capabilities
        .as_ref()
        .and_then(|c| c.completion_provider.as_ref())
        .and_then(|cp| cp.trigger_characters.as_ref())
    else {
        return false;
    };
    let mut buf = [0u8; 4];
    let needle = ch.encode_utf8(&mut buf);
    triggers.iter().any(|t| t == needle)
}

/// Scans backward from `cursor_char` over identifier characters, returning
/// `(prefix_start_char, prefix_text)`.
pub(crate) fn word_prefix_at(buffer: &Buffer, cursor_char: usize) -> (usize, String) {
    let rope = buffer.rope();
    let cursor = cursor_char.min(rope.len_chars());
    let mut start = cursor;
    while start > 0 && is_identifier_char(rope.char(start - 1)) {
        start -= 1;
    }
    let prefix = if start < cursor {
        rope.slice(start..cursor).to_string()
    } else {
        String::new()
    };
    (start, prefix)
}

/// Returns `(word_start_char, word_end_char)` for the identifier surrounding
/// `cursor_char` (scanning both backward and forward).
pub(crate) fn word_bounds_at(buffer: &Buffer, cursor_char: usize) -> (usize, usize) {
    let rope = buffer.rope();
    let len = rope.len_chars();
    let cursor = cursor_char.min(len);
    let mut start = cursor;
    while start > 0 && is_identifier_char(rope.char(start - 1)) {
        start -= 1;
    }
    let mut end = cursor;
    while end < len && is_identifier_char(rope.char(end)) {
        end += 1;
    }
    (start, end)
}

/// Generates offline completions from unique identifier words in `buffer`.
///
/// Preserves original casing, excludes the incomplete token currently being
/// typed at `cursor_char` (unless that exact word also appears elsewhere in the
/// buffer), and ranks matches by proximity to the cursor.
pub(crate) fn buffer_word_completion(
    buffer: &Buffer,
    cursor_char: usize,
    prefix: &str,
) -> Vec<CompletionItem> {
    if buffer.is_huge_file_mode() {
        return Vec::new();
    }
    let (active_start, active_end) = word_bounds_at(buffer, cursor_char);
    let rope = buffer.rope();
    let mut words: HashMap<String, usize> = HashMap::new();

    let mut current = String::new();
    let mut token_start = 0usize;
    let mut char_idx = 0usize;

    for chunk in rope.chunks() {
        for ch in chunk.chars() {
            if is_identifier_char(ch) {
                if current.is_empty() {
                    token_start = char_idx;
                }
                current.push(ch);
            } else if !current.is_empty() {
                record_buffer_word(
                    &mut words,
                    &current,
                    token_start,
                    char_idx,
                    active_start,
                    active_end,
                    cursor_char,
                );
                current.clear();
            }
            char_idx += 1;
        }
    }
    if !current.is_empty() {
        record_buffer_word(
            &mut words,
            &current,
            token_start,
            char_idx,
            active_start,
            active_end,
            cursor_char,
        );
    }

    let mut candidates: Vec<(String, usize)> = words
        .into_iter()
        .filter(|(word, _)| word != prefix)
        .collect();

    if prefix.is_empty() {
        candidates.sort_by(|(wa, da), (wb, db)| da.cmp(db).then_with(|| wa.cmp(wb)));
        candidates.truncate(MAX_BUFFER_WORDS);
    } else {
        let ranked =
            lux_search::fuzzy::rank_by(prefix, candidates.iter(), |(word, _)| word.as_str());
        candidates = ranked
            .into_iter()
            .take(MAX_BUFFER_WORDS)
            .map(|r| r.item.clone())
            .collect();
    }

    candidates
        .into_iter()
        .map(|(word, _)| CompletionItem {
            label: word,
            kind: Some(CompletionItemKind::TEXT),
            detail: Some("word".to_string()),
            ..Default::default()
        })
        .collect()
}

fn record_buffer_word(
    words: &mut HashMap<String, usize>,
    word: &str,
    start: usize,
    end: usize,
    active_start: usize,
    active_end: usize,
    cursor_char: usize,
) {
    // Skip the single incomplete token currently under the cursor.
    if start == active_start && end == active_end {
        return;
    }
    if word.len() < 2 {
        return;
    }
    let dist = start.abs_diff(cursor_char);
    words
        .entry(word.to_string())
        .and_modify(|best| {
            if dist < *best {
                *best = dist;
            }
        })
        .or_insert(dist);
}
