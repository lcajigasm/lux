//! Draft one replacement per source line. Search results stay immutable.
use super::*;
use crate::field::QueryField;
use std::collections::{BTreeMap, HashSet};

fn content(hit: &SearchMatch) -> &str {
    hit.line.trim_end_matches(['\r', '\n'])
}

impl ProjectSearchState {
    pub(crate) fn begin_excerpts(&mut self) {
        if !self.excerpts_enabled
            || self.is_replace
            || self.stream.is_some()
            || self.matches.is_empty()
        {
            return;
        }
        let selected = self.matches[self.selected_index].clone();
        let mut seen = HashSet::new();
        self.matches
            .retain(|hit| seen.insert((hit.path.clone(), hit.line_number)));
        self.is_replace = true;
        self.focused_field = SearchField::Replace;
        self.drafts = Some(BTreeMap::new());
        let index = self
            .matches
            .iter()
            .position(|m| m.path == selected.path && m.line_number == selected.line_number)
            .unwrap();
        self.select_excerpt(index);
    }

    pub(crate) fn select_excerpt(&mut self, index: usize) {
        let Some(drafts) = &self.drafts else {
            return;
        };
        self.selected_index = index;
        self.replace_query = QueryField::from_text(
            drafts
                .get(&index)
                .map_or_else(|| content(&self.matches[index]), String::as_str),
        );
        self.replace_query.select_all();
    }

    pub(super) fn record_draft(&mut self) -> bool {
        let Some(drafts) = &mut self.drafts else {
            return false;
        };
        let text = self.replace_query.as_str();
        if text == content(&self.matches[self.selected_index]) {
            drafts.remove(&self.selected_index);
        } else {
            drafts.insert(self.selected_index, text.into());
        }
        true
    }
    pub(crate) fn changes(&self) -> Vec<crate::lsp::workspace::Excerpt> {
        self.drafts
            .iter()
            .flatten()
            .map(|(&idx, text)| {
                let hit = &self.matches[idx];
                crate::lsp::workspace::Excerpt {
                    path: hit.path.clone(),
                    line: hit.line_number,
                    before: content(hit).into(),
                    after: text.clone(),
                }
            })
            .collect()
    }
}

pub(super) fn handle(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    event: &KeyEvent,
    root: &Path,
) -> bool {
    let state = app.ui.project_search.as_mut().unwrap();
    if state.drafts.is_none() {
        if state.excerpts_enabled && !state.is_replace && event.key == Key::Named(NamedKey::F(2)) {
            state.begin_excerpts();
            return true;
        }
        return false;
    }
    match event.key {
        Key::Named(NamedKey::Enter) => {
            let changes = state.changes();
            if !changes.is_empty() {
                app.ui.project_search = None;
                crate::lsp::workspace::review_excerpts(app, ctx, root.to_owned(), changes);
            }
        }
        Key::Named(NamedKey::ArrowDown | NamedKey::Tab) => {
            state.select_excerpt((state.selected_index + 1).min(state.matches.len() - 1))
        }
        Key::Named(NamedKey::ArrowUp) => {
            state.select_excerpt(state.selected_index.saturating_sub(1))
        }
        Key::Character(_) if app.modifiers.alt => {}
        _ => return false,
    }
    true
}
