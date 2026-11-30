//! The UI thread's copy of the worker's tokens, kept current by patches
//! instead of a copy of the whole list after every edit (TODO B-02).
//!
//! The UI shifts its tokens by each edit as it submits it, so colors stay on
//! their text while the worker catches up. Shifting never removes a token
//! (one whose text was deleted becomes empty), so a token keeps its index
//! until a re-highlight replaces it. The worker reports each edit's
//! re-highlight as "tokens `a..b` of the list, shifted by this edit, became
//! these"; the mirror applies that to its own list at the same indices and
//! shifts the new tokens by the edits it submitted since. The result is
//! the worker's list shifted by those edits, exactly as if the worker had
//! sent all of it.

use std::collections::VecDeque;
use std::ops::{Deref, Range};

use tree_sitter::InputEdit;

use crate::{Token, shift_tokens};

/// How the worker's token list changed with one job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenUpdate {
    /// The whole list, after parsing from scratch.
    Full(Vec<Token>),
    /// The tokens at `removed` (indices into the previous list shifted by
    /// the job's edits) were replaced by `tokens`.
    Splice {
        removed: Range<usize>,
        tokens: Vec<Token>,
    },
}

/// A [`TokenUpdate`] and the version of the job that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedUpdate {
    pub version: usize,
    pub update: TokenUpdate,
}

/// The UI thread's token list: shifted by every submitted edit, patched by
/// every worker update.
#[derive(Debug, Clone, Default)]
pub struct TokenMirror {
    tokens: Vec<Token>,
    /// Edits submitted but not yet covered by an update, oldest first.
    pending: VecDeque<(usize, Vec<InputEdit>)>,
}

impl TokenMirror {
    /// Records `edits`, submitted to the worker as job `version`, and
    /// shifts the tokens by them.
    pub fn edit(&mut self, version: usize, edits: Vec<InputEdit>) {
        for edit in &edits {
            shift_tokens(&mut self.tokens, edit);
        }
        self.pending.push_back((version, edits));
    }

    /// Applies one update from the worker. Updates must be applied in the
    /// order the worker sent them. Returns false if a splice does not fit
    /// the list (it was changed some other way); the caller should then
    /// send the worker the whole document again.
    pub fn apply(&mut self, update: VersionedUpdate) -> bool {
        while self
            .pending
            .front()
            .is_some_and(|(version, _)| *version <= update.version)
        {
            self.pending.pop_front();
        }
        match update.update {
            TokenUpdate::Full(mut tokens) => {
                self.shift_by_pending(&mut tokens);
                self.tokens = tokens;
                true
            }
            TokenUpdate::Splice {
                removed,
                mut tokens,
            } => {
                if removed.start > removed.end || removed.end > self.tokens.len() {
                    return false;
                }
                self.shift_by_pending(&mut tokens);
                self.tokens.splice(removed, tokens);
                true
            }
        }
    }

    fn shift_by_pending(&self, tokens: &mut [Token]) {
        for (_, edits) in &self.pending {
            for edit in edits {
                shift_tokens(tokens, edit);
            }
        }
    }
}

impl Deref for TokenMirror {
    type Target = [Token];

    fn deref(&self) -> &[Token] {
        &self.tokens
    }
}
