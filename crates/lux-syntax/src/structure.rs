//! Navigation from the last successful background parse, tied to its source.
use ropey::Rope;
use std::ops::Range;
use tree_sitter::Tree;

#[derive(Clone)]
pub struct Structure {
    tree: Tree,
    source: Rope,
}

impl Structure {
    pub(crate) fn new(tree: Tree, source: Rope) -> Self {
        Self { tree, source }
    }

    pub(crate) fn matches(&self, source: &Rope) -> bool {
        self.source.is_instance(source)
    }

    /// The smallest strictly larger named node, in UTF-8 bytes.
    #[must_use]
    pub fn expand(&self, range: Range<usize>) -> Option<Range<usize>> {
        if range.end < range.start || range.end > self.source.len_bytes() {
            return None;
        }
        let mut node = self
            .tree
            .root_node()
            .named_descendant_for_byte_range(range.start, range.end)?;
        loop {
            let span = node.byte_range();
            if node.is_named()
                && !node.is_error()
                && !node.is_missing()
                && span.start <= range.start
                && span.end >= range.end
                && span != range
            {
                return Some(span);
            }
            node = node.parent()?;
        }
    }

    #[must_use]
    pub fn symbols(&self) -> Vec<crate::DocumentSymbol> {
        crate::symbols::tree_symbols(&self.tree, &self.source.to_string())
    }

    #[must_use]
    pub fn breadcrumbs(&self, byte: usize) -> Vec<String> {
        let mut names = Vec::new();
        let mut current = self
            .tree
            .root_node()
            .named_descendant_for_byte_range(byte, byte);
        while let Some(node) = current {
            if crate::symbols::classify_node(node.kind()).is_some() {
                let name = node
                    .child_by_field_name("name")
                    .or_else(|| node.child_by_field_name("type"));
                if let Some(name) = name.filter(|name| name.byte_range().len() <= 512) {
                    names.push(self.source.byte_slice(name.byte_range()).to_string());
                }
            }
            current = node.parent();
        }
        names.reverse();
        names
    }
}
