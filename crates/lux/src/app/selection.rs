//! Selection and cursor manipulation methods for App.

use lux_core::multicursor::MultiCursor;
use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_core::selection_ops;

use crate::app::App;

impl App {
    pub(crate) fn expand_to_word(&mut self) {
        let selections = self
            .cursors
            .cursors()
            .iter()
            .map(|s| selection_ops::expand_to_word(&self.buffer, *s))
            .collect();
        self.cursors = MultiCursor::from_cursors(selections);
        self.reset_goal_columns();
    }

    pub(crate) fn select_next_occurrence(&mut self) {
        if self.cursors.primary().is_empty() {
            let selections = crate::input::with_primary_last(&self.cursors)
                .into_iter()
                .map(|s| selection_ops::expand_to_word(&self.buffer, s))
                .collect();
            self.cursors = MultiCursor::from_cursors(selections);
        } else {
            self.cursors = selection_ops::select_next_occurrence(&self.buffer, &self.cursors);
        }
        self.reset_goal_columns();
        self.reveal_primary_cursor();
    }

    pub(crate) fn skip_current_occurrence(&mut self) {
        self.cursors = selection_ops::skip_current_occurrence(&self.buffer, &self.cursors);
        self.reset_goal_columns();
        self.reveal_primary_cursor();
    }

    pub(crate) fn select_all_occurrences(&mut self) {
        self.cursors = selection_ops::select_all_occurrences(&self.buffer, &self.cursors);
        self.reset_goal_columns();
        self.reveal_primary_cursor();
    }

    pub(crate) fn split_selection_into_lines(&mut self) {
        let mut new_cursors = Vec::new();
        for &selection in self.cursors.cursors() {
            let split = selection_ops::split_into_lines(&self.buffer, selection);
            new_cursors.extend_from_slice(split.cursors());
        }
        if !new_cursors.is_empty() {
            self.cursors = MultiCursor::from_cursors(new_cursors);
            self.reset_goal_columns();
            self.reveal_primary_cursor();
        }
    }

    pub(crate) fn add_cursor_above(&mut self) {
        let cursors = self.cursors.cursors();
        let min_line = cursors.iter().map(|c| c.head.line).min().unwrap_or(0);
        if min_line > 0 {
            let target_line = min_line - 1;
            let primary_col = self.cursors.primary().head.column;
            let new_pos = selection_ops::position_at_column(&self.buffer, target_line, primary_col);
            let mut all = cursors.to_vec();
            all.push(Selection::cursor(new_pos));
            self.cursors = MultiCursor::from_cursors(all);
            self.reset_goal_columns();
            self.reveal_primary_cursor();
        }
    }

    pub(crate) fn add_cursor_below(&mut self) {
        let cursors = self.cursors.cursors();
        let max_line = cursors.iter().map(|c| c.head.line).max().unwrap_or(0);
        let total_lines = self.buffer.len_lines();
        if max_line + 1 < total_lines {
            let target_line = max_line + 1;
            let primary_col = self.cursors.primary().head.column;
            let new_pos = selection_ops::position_at_column(&self.buffer, target_line, primary_col);
            let mut all = cursors.to_vec();
            all.push(Selection::cursor(new_pos));
            self.cursors = MultiCursor::from_cursors(all);
            self.reset_goal_columns();
            self.reveal_primary_cursor();
        }
    }

    pub(crate) fn expand_to_line(&mut self) {
        let selections = self
            .cursors
            .cursors()
            .iter()
            .map(|s| selection_ops::expand_to_line(&self.buffer, *s))
            .collect();
        self.cursors = MultiCursor::from_cursors(selections);
        self.reset_goal_columns();
        self.reveal_primary_cursor();
    }

    fn structure(&self) -> Option<lux_syntax::Structure> {
        self.syntax
            .as_ref()?
            .highlighter
            .structure(self.buffer.rope())
    }

    pub(crate) fn show_breadcrumbs(&mut self) {
        let message = self
            .structure()
            .map(|tree| tree.breadcrumbs(self.cursors.primary().head.byte))
            .filter(|names| !names.is_empty())
            .map_or_else(
                || "No enclosing symbol".to_owned(),
                |names| names.join(" › "),
            );
        self.documents.message = Some(message.clone());
        crate::accessibility::announce(self, message);
    }

    pub(crate) fn expand_to_scope(&mut self) {
        let snapshot = self.structure();
        let selections = crate::input::with_primary_last(&self.cursors)
            .into_iter()
            .map(|s| {
                let Some(tree) = &snapshot else {
                    return selection_ops::expand_to_scope(&self.buffer, s);
                };
                let Some(span) = tree.expand(s.byte_range()) else {
                    return s;
                };
                let start = Position::from_byte(&self.buffer, span.start);
                let end = Position::from_byte(&self.buffer, span.end);
                if s.is_reversed() {
                    Selection::new(end, start)
                } else {
                    Selection::new(start, end)
                }
            })
            .collect();
        let next = MultiCursor::from_cursors(selections);
        if next == self.cursors {
            return;
        }
        let revision = self.buffer.revision();
        let history = &mut self.carets.scopes;
        if history
            .last()
            .is_some_and(|(version, _, after)| *version != revision || *after != self.cursors)
        {
            history.clear();
        }
        if history.len() >= 64 {
            history.remove(0);
        }
        history.push((revision, self.cursors.clone(), next.clone()));
        self.cursors = next;
        self.reset_goal_columns();
        self.reveal_primary_cursor();
    }

    pub(crate) fn shrink_to_scope(&mut self) {
        if let Some((revision, before, after)) = self.carets.scopes.pop()
            && revision == self.buffer.revision()
            && self.cursors == after
        {
            self.cursors = before;
            self.reset_goal_columns();
            self.reveal_primary_cursor();
        } else {
            self.carets.scopes.clear();
            self.documents.message = Some("No previous scope selection".to_owned());
        }
    }

    pub(crate) fn expand_to_tag(&mut self) {
        let selections = self
            .cursors
            .cursors()
            .iter()
            .map(|s| selection_ops::expand_to_tag(&self.buffer, *s))
            .collect();
        self.cursors = MultiCursor::from_cursors(selections);
        self.reset_goal_columns();
        self.reveal_primary_cursor();
    }
}

#[cfg(test)]
mod structure_tests {
    use super::*;
    #[test]
    fn missing_parser_uses_delimiters_and_restores_caret() {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.buffer = lux_core::buffer::Buffer::from_bytes(b"var x = \"hello world\";").unwrap();
        let pos = Position::from_byte(&app.buffer, 11);
        app.cursors = MultiCursor::new(Selection::cursor(pos));
        assert!(app.structure().is_none());
        app.expand_to_scope();
        assert_eq!(
            app.buffer.text_range(app.cursors.primary().char_range()),
            "hello world"
        );
        app.shrink_to_scope();
        assert_eq!(app.cursors.primary().byte_range(), 11..11);
    }

    #[test]
    fn structural_selection_round_trip_and_path() {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        let src = "mod util { fn add() { let x = 1; } }";
        app.buffer = lux_core::buffer::Buffer::from_bytes(src.as_bytes()).unwrap();
        app.set_language_mode(Some(lux_syntax::LanguageId::Rust));
        let pos = Position::from_byte(&app.buffer, src.find("add").unwrap() + 1);
        app.cursors = MultiCursor::new(Selection::cursor(pos));
        let initial = app.cursors.clone();
        app.show_breadcrumbs();
        assert_eq!(app.documents.message.as_deref(), Some("util › add"));
        app.expand_to_scope();
        assert_eq!(&src[app.cursors.primary().byte_range()], "add");
        app.expand_to_scope();
        assert_eq!(
            &src[app.cursors.primary().byte_range()],
            "fn add() { let x = 1; }"
        );
        app.shrink_to_scope();
        app.shrink_to_scope();
        assert_eq!(app.cursors, initial);
        app.expand_to_scope();
        let selected = app.cursors.clone();
        app.buffer = lux_core::buffer::Buffer::from_bytes(src.as_bytes()).unwrap();
        app.shrink_to_scope();
        assert_eq!(app.cursors, selected);
        assert!(app.structure().is_none());
    }
}
