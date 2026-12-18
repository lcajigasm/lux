//! Keep the Problems list grouped by file and severity. F8 follows source
//! order in the active file, independently of the panel's presentation.
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position as CorePosition;
use lux_core::selection::Selection;

use super::{DiagnosticItem, DiagnosticSeverity, LspState, Url, completion_accept, lsp_position};
use crate::app::App;

impl LspState {
    pub(crate) fn update_problems(&mut self, url: Url, mut items: Vec<DiagnosticItem>) {
        self.all_diagnostics.retain(|(file, _)| *file != url);
        if !items.is_empty() {
            items.sort_by_key(|item| {
                (
                    item.severity.unwrap_or(DiagnosticSeverity::ERROR),
                    item.range.start,
                )
            });
            self.all_diagnostics.push((url, items));
            self.all_diagnostics
                .sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        }
        let count = self
            .all_diagnostics
            .iter()
            .map(|(_, rows)| rows.len())
            .sum::<usize>();
        self.problems.selected_index = self.problems.selected_index.min(count.saturating_sub(1));
    }
}

pub(crate) fn jump_to_next_diagnostic(app: &mut App) -> bool {
    cycle(app, true)
}

pub(crate) fn jump_to_prev_diagnostic(app: &mut App) -> bool {
    cycle(app, false)
}

fn cycle(app: &mut App, forward: bool) -> bool {
    let current = lsp_position(&app.buffer, app.cursors.primary().head);
    let diagnostics = &app.ui.lsp.diagnostics;
    let choice = if forward {
        diagnostics
            .iter()
            .min_by_key(|d| (d.range.start <= current, d.range.start))
    } else {
        diagnostics
            .iter()
            .max_by_key(|d| (d.range.start < current, d.range.start))
    };
    let Some(item) = choice.cloned() else {
        return false;
    };
    let lsp = &mut app.ui.lsp;
    if let Some(i) = lsp
        .all_diagnostics
        .iter()
        .flat_map(|(url, items)| items.iter().map(move |d| (url, d)))
        .position(|(url, d)| {
            Some(url) == lsp.current_url.as_ref()
                && d.range == item.range
                && d.message == item.message
        })
    {
        lsp.problems.selected_index = i;
    }
    select(app, item);
    true
}

pub(crate) fn open_selected(app: &mut App) -> bool {
    let lsp = &app.ui.lsp;
    let Some((url, item)) = lsp
        .all_diagnostics
        .iter()
        .flat_map(|(url, items)| items.iter().map(move |d| (url, d)))
        .nth(lsp.problems.selected_index)
    else {
        return false;
    };
    let Ok(path) = url.to_file_path() else {
        return false;
    };
    let item = item.clone();
    super::jump_to_location(app, None, &path, item.range.start.line as usize);
    if app.documents.path.as_ref() != Some(&path) {
        return false;
    }
    select(app, item);
    crate::focus::focus_editor(app);
    true
}

fn select(app: &mut App, item: DiagnosticItem) {
    let decode = |pos| {
        CorePosition::from_char(
            &app.buffer,
            completion_accept::lsp_position_to_char(&app.buffer, pos),
        )
    };
    let start = decode(item.range.start);
    let end = decode(item.range.end);
    // Keep the head at the start so the next F8 can find another problem
    // inside this range or on the same line.
    app.cursors = MultiCursor::new(Selection::new(end.max(start), start));
    app.reset_goal_columns();
    app.viewport.scroll_y = (start.line as f32 * app.editor_view.metrics().line_height
        - 0.4 * app.viewport.height)
        .max(0.0);
    app.documents.message = Some(format!("Problem: {}", item.message));
    app.scheduler.invalidate_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use lux_lsp::async_lsp::lsp_types::{Position, Range};

    fn item(column: u32, severity: DiagnosticSeverity) -> DiagnosticItem {
        DiagnosticItem {
            range: Range::new(Position::new(0, column), Position::new(0, column + 1)),
            severity: Some(severity),
            message: "problem".to_owned(),
        }
    }

    #[test]
    fn problems_group_by_path_then_severity_and_remove_fixed_files() {
        let mut state = LspState::new();
        let a = Url::parse("file:///a.c").unwrap();
        let b = Url::parse("file:///b.c").unwrap();
        state.update_problems(b.clone(), vec![item(1, DiagnosticSeverity::ERROR)]);
        state.update_problems(
            a.clone(),
            vec![
                item(1, DiagnosticSeverity::WARNING),
                item(8, DiagnosticSeverity::ERROR),
            ],
        );
        assert_eq!(state.all_diagnostics[0].0, a);
        assert_eq!(state.all_diagnostics[0].1[0].range.start.character, 8);
        state.problems.selected_index = 2;
        state.update_problems(a, Vec::new());
        assert_eq!(state.problems.selected_index, 0);
        assert_eq!(state.all_diagnostics[0].0, b);
        state.update_problems(b, Vec::new());
        assert!(state.all_diagnostics.is_empty());
    }

    #[test]
    fn f8_selects_same_line_utf16_ranges_and_wraps() {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.buffer = lux_core::buffer::Buffer::from_bytes("😀abc".as_bytes()).unwrap();
        app.ui.lsp.diagnostics = vec![
            item(4, DiagnosticSeverity::ERROR),
            item(2, DiagnosticSeverity::WARNING),
        ];
        assert!(jump_to_next_diagnostic(&mut app));
        assert_eq!(app.cursors.primary().head.char, 1);
        assert_eq!(app.cursors.primary().anchor.char, 2);
        assert!(jump_to_next_diagnostic(&mut app));
        assert_eq!(app.cursors.primary().head.char, 3);
        assert!(jump_to_next_diagnostic(&mut app));
        assert_eq!(app.cursors.primary().head.char, 1);
        assert!(jump_to_prev_diagnostic(&mut app));
        assert_eq!(app.cursors.primary().head.char, 3);
    }
}
