//! Independent, revision-bound editor annotations. All server work and
//! UTF-16 conversions run on the language server runtime.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use lux_core::buffer::Buffer;
use lux_lsp::async_lsp::lsp_types::{
    OneOf, Position, Range, SemanticTokensFullOptions, SemanticTokensServerCapabilities,
};
use lux_lsp::{
    Deferred, InlayHintEntry, InlayHints, ResolvedToken, SemanticTokensClient, Signature,
};
use lux_platform::PlatformContext;
use ropey::Rope;

use super::{LspEvent, LspState};

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
struct Flags {
    signature: bool,
    hints: bool,
    tokens: bool,
}

#[derive(Default)]
pub(crate) struct State {
    flags: Flags,
    document: Option<(u64, u32, usize)>,
    caret: Option<usize>,
    visible: Option<std::ops::Range<usize>>,
    signature_job: Option<Deferred>,
    hints_job: Option<Deferred>,
    tokens_job: Option<Deferred>,
    pub(crate) signature: Option<String>,
    pub(crate) hints: BTreeMap<usize, String>,
    tokens: Vec<Span>,
    generations: [u64; 3],
}

pub(crate) struct Span {
    start: usize,
    end: usize,
    scope: &'static str,
}

pub(crate) enum Reply {
    Signature(u64, Option<String>),
    Hints(u64, BTreeMap<usize, String>),
    Tokens(u64, Vec<Span>),
}

impl State {
    pub(crate) fn configure(&mut self, settings: &serde_json::Value) {
        let flags = Flags {
            signature: settings["experimental.signatureHelp"] == true,
            hints: settings["experimental.inlayHints"] == true,
            tokens: settings["experimental.semanticTokens"] == true,
        };
        if flags != self.flags {
            self.reset();
            self.flags = flags;
        }
    }

    fn reset(&mut self) {
        *self = Self {
            flags: self.flags,
            generations: self.generations.map(|n| n.wrapping_add(1)),
            ..Default::default()
        };
    }

    pub(crate) fn dismiss(&mut self) -> bool {
        self.generations[0] = self.generations[0].wrapping_add(1);
        self.signature_job = None;
        self.signature.take().is_some()
    }

    pub(crate) fn receive(&mut self, reply: Reply) -> bool {
        match reply {
            Reply::Signature(id, text) if self.generations[0] == id => self.signature = text,
            Reply::Hints(id, labels) if self.generations[1] == id => self.hints = labels,
            Reply::Tokens(id, spans) if self.generations[2] == id => self.tokens = spans,
            _ => return false,
        }
        true
    }

    pub(crate) fn scope(&self, byte: usize) -> Option<&'static str> {
        let i = self.tokens.partition_point(|span| span.end <= byte);
        self.tokens
            .get(i)
            .filter(|span| span.start <= byte)
            .map(|span| span.scope)
    }
}

impl LspState {
    pub(crate) fn refresh_annotations(
        &mut self,
        ctx: &dyn PlatformContext,
        buffer: &Buffer,
        head: lux_core::position::Position,
        visible: std::ops::Range<usize>,
    ) {
        let flags = self.annotations.flags;
        if flags == Flags::default() {
            return;
        }
        let Some(binding) = self.current_url.as_ref().and_then(|u| self.bindings.get(u)) else {
            if self.annotations.document.is_some() {
                self.annotations.reset();
            }
            return;
        };
        let session = &binding.session;
        let watch = session.watch();
        let server = watch.borrow();
        let Some(caps) = server
            .capabilities
            .as_ref()
            .filter(|_| server.status == lux_lsp::ServerStatus::Running)
        else {
            self.annotations.reset();
            return;
        };
        let state = &mut self.annotations;
        let key = (
            buffer.revision(),
            server.restarts,
            Arc::as_ptr(session) as usize,
        );
        let changed = state.document != Some(key);
        if changed {
            state.reset();
            state.document = Some(key);
        }
        if !changed && state.caret == Some(head.char) && state.visible.as_ref() == Some(&visible) {
            return;
        }
        let sender = &self.sender;
        let publish = || {
            let tx = sender.clone();
            let wake = ctx.background_waker();
            move |reply| {
                if tx.send(LspEvent::Annotation(reply)).is_ok() {
                    wake();
                }
            }
        };
        let uri = &binding.server_url;
        if state.caret != Some(head.char) {
            state.dismiss();
            state.caret = Some(head.char);
            if flags.signature
                && caps.signature_help_provider.is_some()
                && visible.contains(&head.line)
            {
                let id = state.generations[0];
                let send = publish();
                let client = Signature::new(session.clone());
                let url = uri.clone();
                let position = super::lsp_position(buffer, head);
                state.signature_job =
                    Some(Deferred::schedule(Duration::from_millis(100), async move {
                        let text = client
                            .signature_help(&url, position)
                            .await
                            .ok()
                            .flatten()
                            .as_ref()
                            .and_then(signature_label);
                        send(Reply::Signature(id, text));
                    }));
            }
        }
        if state.visible.as_ref() != Some(&visible) {
            state.hints.clear();
            state.generations[1] = state.generations[1].wrapping_add(1);
            state.visible = Some(visible.clone());
            state.hints_job = None;
            if flags.hints
                && matches!(
                    caps.inlay_hint_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                )
                && !visible.is_empty()
            {
                let id = state.generations[1];
                let send = publish();
                let client = InlayHints::new(session.clone());
                let url = uri.clone();
                let end = if visible.end >= buffer.len_lines() {
                    let last = buffer.len_lines() - 1;
                    let rope = buffer.rope();
                    let utf16 =
                        rope.len_utf16_cu() - rope.char_to_utf16_cu(rope.line_to_char(last));
                    Position::new(last as u32, utf16 as u32)
                } else {
                    Position::new(visible.end as u32, 0)
                };
                let range = Range::new(Position::new(visible.start as u32, 0), end);
                state.hints_job =
                    Some(Deferred::schedule(Duration::from_millis(160), async move {
                        let hints = client.inlay_hints(&url, range).await.unwrap_or_default();
                        send(Reply::Hints(id, labels(hints, visible)));
                    }));
            }
        }
        if changed
            && flags.tokens
            && buffer.len_bytes() <= 2 * 1024 * 1024
            && caps
                .semantic_tokens_provider
                .as_ref()
                .is_some_and(full_tokens)
        {
            let id = state.generations[2];
            let send = publish();
            let client = SemanticTokensClient::new(session.clone());
            let url = uri.clone();
            let rope = buffer.rope().clone();
            state.tokens_job = Some(Deferred::schedule(Duration::from_millis(250), async move {
                let tokens = client.full(&url).await.unwrap_or_default();
                send(Reply::Tokens(id, spans(&rope, tokens)));
            }));
        }
    }
}

fn full_tokens(provider: &SemanticTokensServerCapabilities) -> bool {
    let options = match provider {
        SemanticTokensServerCapabilities::SemanticTokensOptions(o) => o,
        SemanticTokensServerCapabilities::SemanticTokensRegistrationOptions(o) => {
            &o.semantic_tokens_options
        }
    };
    matches!(
        options.full,
        Some(SemanticTokensFullOptions::Bool(true) | SemanticTokensFullOptions::Delta { .. })
    )
}

fn signature_label(help: &lux_lsp::async_lsp::lsp_types::SignatureHelp) -> Option<String> {
    let sig = lux_lsp::active_signature(help)?;
    let label = sig
        .label
        .lines()
        .next()?
        .chars()
        .take(180)
        .collect::<String>();
    Some(match lux_lsp::active_parameter_label(help, sig) {
        Some(parameter) => format!(
            "{}  ·  {label}",
            parameter.chars().take(60).collect::<String>()
        ),
        None => label,
    })
}

fn labels(hints: Vec<InlayHintEntry>, visible: std::ops::Range<usize>) -> BTreeMap<usize, String> {
    let mut output = BTreeMap::<usize, String>::new();
    for hint in hints {
        let line = hint.position.line as usize;
        if !visible.contains(&line) || hint.text.trim().is_empty() {
            continue;
        }
        let row = output.entry(line).or_default();
        if row.len() >= 180 {
            continue;
        }
        if !row.is_empty() {
            row.push_str("  ·  ");
        }
        row.push_str(&format!(
            "{} {}",
            hint.position.character.saturating_add(1),
            hint.text
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(60)
                .collect::<String>()
        ));
    }
    output
}

fn spans(rope: &Rope, tokens: Vec<ResolvedToken>) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut last_end = 0;
    for token in tokens {
        let scope = match token.token_type.as_str() {
            "class" | "namespace" | "enum" | "struct" | "interface" | "typeParameter" | "type" => {
                "type"
            }
            "method" | "function" | "macro" => "function",
            "parameter" => "parameter",
            "variable" => "variable",
            "property" => "property",
            "enumMember" => "constant",
            _ => continue,
        };
        let line = token.line as usize;
        if line >= rope.len_lines() || token.length == 0 {
            continue;
        }
        let start = rope.char_to_utf16_cu(rope.line_to_char(line)) + token.start_char as usize;
        let end = start + token.length as usize;
        let limit = rope.char_to_utf16_cu(rope.line_to_char(line + 1));
        if end > limit {
            continue;
        }
        let a = rope.utf16_cu_to_char(start);
        let b = rope.utf16_cu_to_char(end);
        if rope.char_to_utf16_cu(a) != start || rope.char_to_utf16_cu(b) != end {
            continue;
        }
        let start = rope.char_to_byte(a);
        let end = rope.char_to_byte(b);
        if start < last_end {
            continue;
        }
        spans.push(Span { start, end, scope });
        last_end = end;
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn independent_flags_and_document_switch_reject_late_annotations() {
        let mut state = State::default();
        assert_eq!(state.flags, Flags::default());
        state.configure(&json!({"experimental.signatureHelp": true}));
        assert!(state.flags.signature && !state.flags.tokens && !state.flags.hints);
        let [sig, hints, tokens] = state.generations;
        assert!(state.receive(Reply::Signature(sig, Some("f(x)".into()))));
        state.configure(&json!({"experimental.inlayHints": true}));
        assert!(state.flags.hints && !state.flags.signature && !state.flags.tokens);
        assert!(state.signature.is_none());
        assert!(!state.receive(Reply::Signature(sig, Some("late".into()))));
        assert!(!state.receive(Reply::Hints(hints, BTreeMap::new())));
        assert!(!state.receive(Reply::Tokens(tokens, vec![])));
        state.configure(&json!({"experimental.semanticTokens": true}));
        assert!(state.flags.tokens && !state.flags.signature && !state.flags.hints);
    }

    #[test]
    fn semantic_ink_is_byte_exact_and_ignores_invalid_utf16() {
        let rope = Rope::from_str("😀fmt(stuff)\r\n");
        let token = |start_char, length, kind: &str| ResolvedToken {
            line: 0,
            start_char,
            length,
            token_type: kind.into(),
            modifiers: vec![],
        };
        let state = State {
            tokens: spans(
                &rope,
                vec![
                    token(1, 1, "method"),
                    token(2, 3, "method"),
                    token(6, 5, "property"),
                    token(99, 1, "enum"),
                ],
            ),
            ..Default::default()
        };
        assert_eq!(state.scope(0), None);
        assert_eq!(state.scope(4), Some("function"));
        assert_eq!(state.scope(7), None);
        assert_eq!(state.scope(8), Some("property"));
        assert_eq!(state.scope(13), None);
    }

    #[test]
    fn hints_are_bounded_by_visible_rows_and_cannot_inject_lines() {
        let hint = |line, text: &str| InlayHintEntry {
            position: Position::new(line, 1),
            kind: None,
            text: text.into(),
        };
        let labels = labels(
            vec![
                hint(0, "hidden"),
                hint(1, ": i32\n"),
                hint(1, "y:"),
                hint(2, "hidden"),
            ],
            1..2,
        );
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[&1], "2 : i32  ·  2 y:");
    }

    #[test]
    fn signature_param_offsets_account_for_surrogate_pairs() {
        let help = serde_json::from_value(json!({
            "signatures": [{"label": "😀(x, y)", "parameters": [{"label": [3,4]}, {"label": [6,7]}]}],
            "activeParameter": 1
        })).unwrap();
        assert_eq!(signature_label(&help).as_deref(), Some("y  ·  😀(x, y)"));
    }
}
