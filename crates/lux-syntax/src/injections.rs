//! Bounded embedded grammars. Fences can contain HTML, which can contain
//! scripts and styles. No guest can recurse back into its host.
use crate::{Document, LanguageId, Token};
use ropey::Rope;
use std::{borrow::Cow, cell::RefCell, collections::HashMap, ops::Range, time::Instant};
use tree_sitter::Node;

type Guests = HashMap<LanguageId, Document>;
#[derive(Default)]
pub(super) struct Cache(RefCell<Guests>);

pub(super) fn hosts<'a>(doc: &'a Document, range: &Range<usize>) -> Vec<Node<'a>> {
    if !matches!(doc.language(), LanguageId::Markdown | LanguageId::Html) {
        return Vec::new();
    }
    let Some(tree) = doc.tree() else {
        return Vec::new();
    };
    let mut stack = vec![tree.root_node()];
    let mut out = Vec::new();
    while let Some(node) = stack.pop() {
        if node.start_byte() >= range.end || node.end_byte() <= range.start {
            continue;
        }
        if matches!(
            node.kind(),
            "fenced_code_block" | "script_element" | "style_element"
        ) {
            out.push(node);
        } else {
            stack.extend(node.named_children(&mut node.walk()));
        }
    }
    out
}

fn guest<'a>(
    node: Node,
    text: &mut impl FnMut(Range<usize>) -> Cow<'a, str>,
) -> Option<(LanguageId, Range<usize>)> {
    let mut walk = node.walk();
    if node.kind() == "fenced_code_block" {
        if node
            .children(&mut walk)
            .filter(|child| child.kind() == "fenced_code_block_delimiter" && !child.is_missing())
            .count()
            != 2
        {
            return None;
        }
        let info = node
            .named_children(&mut walk)
            .find(|n| n.kind() == "info_string")?;
        if info.byte_range().len() > 256 {
            return None;
        }
        let tag = text(info.byte_range())
            .split_whitespace()
            .next()?
            .to_ascii_lowercase();
        let lang = LanguageId::from_extension(&tag).or_else(|| {
            LanguageId::ALL
                .iter()
                .copied()
                .find(|lang| lang.name().eq_ignore_ascii_case(&tag))
        })?;
        if lang == LanguageId::Markdown {
            return None;
        }
        let content = node
            .named_children(&mut walk)
            .find(|n| n.kind() == "code_fence_content")?;
        return Some((lang, content.byte_range()));
    }
    let content = node
        .named_children(&mut walk)
        .find(|n| n.kind() == "raw_text")?;
    let mut lang = if node.kind() == "style_element" {
        LanguageId::Css
    } else {
        LanguageId::JavaScript
    };
    let start = node.named_child(0)?;
    for attr in start
        .named_children(&mut walk)
        .filter(|n| n.kind() == "attribute")
    {
        let name = attr.named_child(0)?;
        if name.byte_range().len() != 4 || !text(name.byte_range()).eq_ignore_ascii_case("type") {
            continue;
        }
        let value = attr.named_child(1)?;
        if value.byte_range().len() > 80 {
            return None;
        }
        match text(value.byte_range())
            .trim_matches(['"', '\''])
            .to_ascii_lowercase()
            .as_str()
        {
            "application/json" | "application/ld+json" => lang = LanguageId::Json,
            "module" | "text/javascript" | "application/javascript" | "text/css" | "" => {}
            _ => return None,
        }
    }
    Some((lang, content.byte_range()))
}

impl Document {
    pub(super) fn inject<'a>(
        &self,
        range: &Range<usize>,
        mut text: impl FnMut(Range<usize>) -> Cow<'a, str>,
        tokens: &mut Vec<Token>,
        deadline: Option<Instant>,
    ) -> Option<()> {
        for node in hosts(self, range) {
            let Some((lang, span)) = guest(node, &mut text) else {
                continue;
            };
            if span.len() > 256 * 1024 || span.end <= range.start || range.end <= span.start {
                continue;
            }
            let mut guests = self.injections.0.borrow_mut();
            if guests.len() >= 8 && !guests.contains_key(&lang) {
                guests.clear()
            }
            let doc = guests.entry(lang).or_insert_with(|| Document::new(lang));
            let rope = Rope::from_str(&text(span.clone()));
            let remaining = match deadline {
                Some(limit) => Some(limit.checked_duration_since(Instant::now())?),
                None => None,
            };
            doc.parser.reset();
            doc.tree = crate::parse_rope_with_timeout(&mut doc.parser, &rope, None, remaining);
            doc.tree.as_ref()?;
            let local =
                range.start.saturating_sub(span.start)..range.end.min(span.end) - span.start;
            let guest_tokens = doc.highlight_range_rope_until(&rope, local, deadline)?;
            tokens.extend(guest_tokens.into_iter().map(|mut token| {
                token.start_byte += span.start;
                token.end_byte += span.start;
                token
            }));
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_script_and_styles_preserve_utf8_offsets() {
        let text = "Résumé\n\n```html\n<script>const café = 123;</script><style>body { color: red; }</style>\n```\n";
        let mut doc = Document::new(LanguageId::Markdown);
        doc.set_text(text);
        let tokens = doc.highlight(text);
        assert_eq!(tokens, doc.highlight_rope(&Rope::from_str(text)));
        for word in ["const", "123", "color"] {
            assert!(
                tokens
                    .iter()
                    .any(|t| &text[t.start_byte..t.end_byte] == word),
                "{word}: {tokens:?}"
            );
        }
    }
    #[test]
    fn unknown_recursive_and_unclosed_fences_keep_host_tokens() {
        let mut doc = Document::new(LanguageId::Markdown);
        for text in [
            "```unknown\nconst a = 1;\n```\n",
            "```js\nconst a = 1;\n",
            "```md\nconst a = 1;\n```\n",
        ] {
            doc.set_text(text);
            let tokens = doc.highlight(text);
            assert!(!tokens.is_empty());
            assert!(
                !tokens
                    .iter()
                    .any(|t| &text[t.start_byte..t.end_byte] == "const")
            );
        }
    }
}
