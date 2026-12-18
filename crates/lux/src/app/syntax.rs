//! Incremental Tree-sitter syntax highlighting synchronization.
//!
//! Offloads syntax parsing to `BackgroundHighlighter` on a worker thread via
//! non-blocking channels, maintaining cached tokens and fold ranges on the UI
//! thread for immediate, 120 FPS latency.

use lux_core::buffer::Buffer;
use lux_core::edit::Edit;
use lux_core::folding::FoldRange;
use lux_syntax::{InputEdit, Point};
use ropey::Rope;

use super::App;
use super::types::SyntaxState;

/// The Tree-sitter `InputEdit`s for `edits`, which were just applied to
/// `buffer` in this order. Each is in the coordinates of the text as the
/// edits before it left it, which is what `Tree::edit` and the token shift
/// expect. Multi-cursor edits run from the last cursor to the first, so the
/// final text alone does not give those coordinates: the edits are undone
/// one by one on a copy of the rope (cheap, it shares its nodes) to recover
/// each intermediate text.
pub(crate) fn input_edits(buffer: &Buffer, edits: &[Edit]) -> Vec<InputEdit> {
    let mut rope = buffer.rope().clone();
    let mut input_edits: Vec<InputEdit> = edits
        .iter()
        .rev()
        .map(|edit| undo_into_input_edit(&mut rope, edit))
        .collect();
    input_edits.reverse();
    input_edits
}

/// Turns `edit` into an `InputEdit` given `rope`, the text right after it
/// applied, and leaves `rope` as the text right before.
fn undo_into_input_edit(rope: &mut Rope, edit: &Edit) -> InputEdit {
    match edit {
        Edit::Insert { char_idx, text } => {
            let start_byte = rope.char_to_byte(*char_idx);
            let new_end_byte = start_byte + text.len();
            let start_position = point(rope, start_byte);
            let new_end_position = point(rope, new_end_byte);
            rope.remove(*char_idx..*char_idx + text.chars().count());
            InputEdit {
                start_byte,
                old_end_byte: start_byte,
                new_end_byte,
                start_position,
                old_end_position: start_position,
                new_end_position,
            }
        }
        Edit::Delete { char_idx, text } => {
            let start_byte = rope.char_to_byte(*char_idx);
            let start_position = point(rope, start_byte);
            rope.insert(*char_idx, text);
            let old_end_byte = start_byte + text.len();
            InputEdit {
                start_byte,
                old_end_byte,
                new_end_byte: start_byte,
                start_position,
                old_end_position: point(rope, old_end_byte),
                new_end_position: start_position,
            }
        }
    }
}

fn point(rope: &Rope, byte: usize) -> Point {
    let row = rope.byte_to_line(byte);
    Point {
        row,
        column: byte - rope.line_to_byte(row),
    }
}

fn core_folds(folds: Vec<lux_syntax::folding::FoldRange>) -> Vec<FoldRange> {
    folds
        .into_iter()
        .map(|fold| FoldRange::new(fold.start_row, fold.end_row))
        .collect()
}

/// A token generation no other `SyntaxState` has had, so a new highlighter
/// (another language, a reopened document) never reuses an old one's stamp.
fn next_generation() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl App {
    fn clear_syntax(&mut self) {
        if let Some(id) = self.documents.active_buffer_id() {
            self.documents.view_cache.drop_syntax(id);
        }
        self.syntax = None;
    }

    fn store_syntax(&mut self, mut syntax: SyntaxState) {
        syntax.generation = next_generation();
        self.documents.view_cache.drop_syntax(syntax.buffer_id);
        self.syntax = Some(syntax);
    }

    /// Starts a highlighter for `lang` on the current buffer and waits for
    /// its first parse.
    fn start_highlighter(&mut self, lang: lux_syntax::LanguageId) {
        let rope = self.buffer.rope().clone();
        let highlighter = lux_syntax::BackgroundHighlighter::spawn(lang, self.ui.session.waker());
        highlighter.submit(lux_syntax::Job::SetRope { rope, version: 0 });
        let mut tokens = lux_syntax::TokenMirror::default();
        let mut fold_ranges = Vec::new();
        if let Some(res) = highlighter.recv() {
            for update in res.updates {
                tokens.apply(update);
            }
            fold_ranges = core_folds(res.fold_ranges.unwrap_or_default());
        }
        self.store_syntax(SyntaxState {
            buffer_id: self.documents.active_buffer_id().unwrap_or(0),
            highlighter,
            language: lang,
            theme: self.active_syntax_theme(),
            tokens,
            fold_ranges: fold_ranges.clone(),
            version: 0,
            generation: 0,
        });
        self.fold_state.set_foldable_ranges(fold_ranges);
    }

    /// Initializes syntax state and starts the background highlighter when a document is opened.
    pub(crate) fn update_syntax_on_open(&mut self) {
        if self.documents.path.is_none() && self.buffer.len_chars() == 0 && !self.history.can_undo()
        {
            self.documents.set_language(None);
            self.documents.saved_version = self.history.state_id();
            if let Some(entry) = self
                .documents
                .entries
                .iter_mut()
                .find(|entry| Some(entry.tab_id) == self.documents.active_tab)
            {
                entry.saved_version = self.documents.saved_version;
                entry.language = None;
            }
            self.clear_syntax();
            crate::settings::scope::start(self);
            return;
        }
        if self.buffer.is_huge_file_mode() {
            self.clear_syntax();
            crate::settings::scope::start(self);
            return;
        }
        let language = self.documents.language().or_else(|| {
            self.documents
                .path
                .as_deref()
                .and_then(|path| crate::document::detect_language(Some(path), &self.buffer))
        });
        if let Some(lang) = language {
            self.documents.set_language(Some(lang));
            self.start_highlighter(lang);
        } else {
            self.clear_syntax();
        }
        crate::settings::scope::start(self);
        self.refresh_foldable_ranges();
    }

    /// Sets the language mode explicitly (e.g. from the status bar or command palette).
    pub(crate) fn set_language_mode(&mut self, language: Option<lux_syntax::LanguageId>) {
        self.documents.set_language(language);
        crate::settings::scope::start(self);
        if self.buffer.is_huge_file_mode() {
            self.clear_syntax();
            return;
        }
        if let Some(lang) = language {
            self.start_highlighter(lang);
            let name = crate::status_bar::language_name(Some(lang));
            crate::accessibility::announce(self, format!("Language mode set to {name}"));
        } else {
            self.clear_syntax();
            crate::accessibility::announce(self, "Language mode set to Plain Text");
        }
        self.refresh_foldable_ranges();
        self.scheduler.invalidate_all();
        if let Some(gpu) = &self.gpu_window {
            gpu.window.request_redraw();
        }
    }

    /// Incremental syntax synchronization: sends only edit deltas and O(1) Rope snapshots
    /// to the worker thread without materializing the full text.
    pub(crate) fn sync_syntax_incremental(&mut self, edits: &[Edit]) {
        if self.buffer.is_huge_file_mode() {
            self.clear_syntax();
            return;
        }
        let Some(syntax) = &mut self.syntax else {
            return;
        };
        if edits.is_empty() {
            return;
        }

        syntax.version += 1;
        let version = syntax.version;

        let input_edits = input_edits(&self.buffer, edits);
        syntax.tokens.edit(version, input_edits.clone());

        syntax.highlighter.submit(lux_syntax::Job::Edit {
            edits: input_edits,
            rope: self.buffer.rope().clone(),
            version,
        });

        if let Some(path) = self.documents.path.clone()
            && (self.ui.settings.is_settings_path(&path) || self.ui.lsp.sync().is_some())
        {
            crate::lsp::sync_document_edits(self, &path, edits);
        }
    }

    /// Undoes one step and sends its edits to the highlighter and the
    /// language server. Returns whether there was a step to undo.
    pub(crate) fn undo_step(&mut self) -> bool {
        crate::lsp::workspace::step(self, false).unwrap_or_else(|| self.undo_local_step())
    }

    pub(crate) fn undo_local_step(&mut self) -> bool {
        if self.buffer.is_huge_file_mode() {
            return false;
        }
        let formatting = self.history.next_undo_is_formatting();
        let Some(selections) = self.history.undo(&mut self.buffer) else {
            return false;
        };
        self.cursors = lux_core::multicursor::MultiCursor::from_cursors(selections);
        if formatting {
            self.update_goal_columns();
        } else {
            self.reset_goal_columns();
        }
        let edits = self.history.undone_edits();
        self.sync_syntax_incremental(&edits);
        true
    }

    /// Redoes one step; see [`Self::undo_step`].
    pub(crate) fn redo_step(&mut self) -> bool {
        crate::lsp::workspace::step(self, true).unwrap_or_else(|| self.redo_local_step())
    }

    pub(crate) fn redo_local_step(&mut self) -> bool {
        if self.buffer.is_huge_file_mode() {
            return false;
        }
        let formatting = self.history.next_redo_is_formatting();
        let Some(selections) = self.history.redo(&mut self.buffer) else {
            return false;
        };
        self.cursors = lux_core::multicursor::MultiCursor::from_cursors(selections);
        if formatting {
            self.update_goal_columns();
        } else {
            self.reset_goal_columns();
        }
        let edits = self.history.redone_edits();
        self.sync_syntax_incremental(&edits);
        true
    }

    /// Polls the background highlighter for newly parsed results without blocking.
    pub(crate) fn poll_syntax_highlighter(&mut self) {
        let Some(syntax) = &mut self.syntax else {
            return;
        };
        let Some(res) = syntax.highlighter.try_recv() else {
            return;
        };
        if !res.updates.is_empty() {
            syntax.generation = next_generation();
        }
        for update in res.updates {
            if !syntax.tokens.apply(update) {
                // The list no longer matches what the worker patches; start
                // it over from the whole document.
                syntax.version += 1;
                syntax.highlighter.submit(lux_syntax::Job::SetRope {
                    rope: self.buffer.rope().clone(),
                    version: syntax.version,
                });
                break;
            }
        }
        if res.version >= syntax.version
            && let Some(folds) = res.fold_ranges
        {
            let ranges = core_folds(folds);
            syntax.fold_ranges = ranges.clone();
            self.fold_state.set_foldable_ranges(ranges);
        }
        self.scheduler.invalidate_all();
        if let Some(gpu) = &self.gpu_window {
            gpu.window.request_redraw();
        }
    }
}
