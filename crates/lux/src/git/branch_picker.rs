//! Local branch list. The status bar and `Git: Switch Branch` open it.
//! Enter on a name checks that branch out. Enter on the create row adds
//! a branch at the current commit and leaves the worktree as it is.
//!
//! `Git: Commit Staged Changes` opens the same card as a one-line prompt:
//! the field is the commit message and Enter commits the index.

use lux_platform::event::KeyEvent;
use lux_platform::{Key, NamedKey};

use crate::field::QueryField;

#[derive(Clone)]
pub(crate) struct BranchPicker {
    pub(crate) query: QueryField,
    names: Vec<String>,
    pub(crate) selected_index: usize,
    creating: bool,
    committing: bool,
    amend: bool,
    confirm_message: Option<String>,
}

enum Row {
    Create,
    Branch(String),
    Commit,
}

impl BranchPicker {
    pub(crate) fn new(names: Vec<String>, creating: bool) -> Self {
        Self {
            query: QueryField::new(),
            names,
            selected_index: 0,
            creating,
            committing: false,
            amend: false,
            confirm_message: None,
        }
    }

    /// The commit-message prompt: one row, no branch names.
    pub(crate) fn commit_prompt() -> Self {
        Self {
            committing: true,
            ..Self::new(Vec::new(), false)
        }
    }

    pub(crate) fn amend_prompt() -> Self {
        Self {
            amend: true,
            ..Self::commit_prompt()
        }
    }

    pub(crate) fn placeholder(&self) -> &'static str {
        if self.amend {
            "Replace HEAD with staged changes and a new message…"
        } else if self.committing {
            "Commit message for the staged changes…"
        } else {
            "Select or create a branch…"
        }
    }

    pub(crate) fn rows(&self) -> Vec<String> {
        self.rows_with_hits()
            .into_iter()
            .map(|(label, _)| label)
            .collect()
    }

    /// Rows with the byte ranges to draw as the match. Branch names are
    /// filtered by substring, so a name lights the substring it matched;
    /// the create row matched nothing and lights nothing.
    pub(crate) fn rows_with_hits(&self) -> Vec<(String, crate::overlay_list::Hits)> {
        let query = self.query.text().trim();
        self.row_kinds()
            .into_iter()
            .map(|row| match row {
                Row::Create => (self.create_label(), Vec::new()),
                Row::Commit => (self.commit_label(), Vec::new()),
                Row::Branch(name) => {
                    let hits = lux_search::fuzzy::substring_span(&name, query)
                        .into_iter()
                        .collect();
                    (name, hits)
                }
            })
            .collect()
    }

    fn row_kinds(&self) -> Vec<Row> {
        if self.committing {
            return vec![Row::Commit];
        }
        let query = self.query.text().trim();
        let mut rows = Vec::new();
        let exact = self.names.iter().any(|name| name == query);
        if self.creating || query.is_empty() || !exact {
            rows.push(Row::Create);
        }
        let folded = query.to_lowercase();
        for name in &self.names {
            if query.is_empty() || name.to_lowercase().contains(&folded) {
                rows.push(Row::Branch(name.clone()));
            }
        }
        rows
    }

    fn commit_label(&self) -> String {
        let message = self.query.text().trim();
        if message.is_empty() {
            "Type a commit message".into()
        } else if self.amend && self.confirm_message.as_deref() == Some(message) {
            format!("Confirm rewriting HEAD: {message} (Esc cancels)")
        } else if self.amend {
            format!("Review amendment: {message}")
        } else {
            format!("Commit staged changes: {message}")
        }
    }

    fn create_label(&self) -> String {
        let query = self.query.text().trim();
        if query.is_empty() {
            "Create new branch…".into()
        } else {
            format!("Create branch {query}")
        }
    }
}

pub(crate) fn handle_branch_picker_key(app: &mut crate::app::App, event: &KeyEvent) -> bool {
    let Some(picker) = app.ui.git.branch_picker.as_ref() else {
        return false;
    };
    let total = picker.rows().len();
    match &event.key {
        Key::Named(NamedKey::Escape) => {
            close(app);
            true
        }
        Key::Named(NamedKey::ArrowDown) => {
            if let Some(picker) = app.ui.git.branch_picker.as_mut()
                && total > 0
            {
                picker.selected_index = (picker.selected_index + 1).min(total - 1);
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::ArrowUp) => {
            if let Some(picker) = app.ui.git.branch_picker.as_mut() {
                picker.selected_index = picker.selected_index.saturating_sub(1);
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Backspace) => {
            if let Some(picker) = app.ui.git.branch_picker.as_mut() {
                picker.query.pop();
                picker.selected_index = 0;
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) => {
            confirm(app);
            true
        }
        Key::Character(text) if !app.modifiers.meta && !app.modifiers.control => {
            let text = event.text.as_deref().unwrap_or(text);
            if !text.chars().any(char::is_control)
                && let Some(picker) = app.ui.git.branch_picker.as_mut()
            {
                picker.query.push_str(text);
                picker.selected_index = 0;
            }
            app.scheduler.invalidate_all();
            true
        }
        _ => false,
    }
}

pub(crate) fn handle_branch_picker_click(
    app: &mut crate::app::App,
    mouse_x: f32,
    mouse_y: f32,
) -> bool {
    let Some(picker) = app.ui.git.branch_picker.as_ref() else {
        return false;
    };
    let rows = picker.rows();
    let card = list_frame(app, picker.selected_index, rows.len());
    let inside = mouse_x >= card.left
        && mouse_x <= card.left + card.width
        && mouse_y >= card.top
        && mouse_y <= card.top + card.height;
    if !inside {
        close(app);
        return true;
    }
    if mouse_y >= card.rows_top && card.row_height > 0.0 {
        let display = ((mouse_y - card.rows_top) / card.row_height) as usize;
        let index = card.origin + display;
        if display < card.visible && index < rows.len() {
            if let Some(picker) = app.ui.git.branch_picker.as_mut() {
                picker.selected_index = index;
            }
            confirm(app);
        }
    }
    true
}

pub(crate) fn handle_branch_picker_hover(
    app: &mut crate::app::App,
    mouse_x: f32,
    mouse_y: f32,
) -> bool {
    let (total, selected) = {
        let Some(picker) = app.ui.git.branch_picker.as_ref() else {
            return false;
        };
        (picker.rows().len(), picker.selected_index)
    };
    let card = list_frame(app, selected, total);
    let Some(index) = card.row_at(total, mouse_x, mouse_y) else {
        return false;
    };
    if index < total && index != selected {
        if let Some(picker) = app.ui.git.branch_picker.as_mut() {
            picker.selected_index = index;
        }
        app.scheduler.invalidate_all();
        return true;
    }
    false
}

pub(crate) fn scroll_branch_picker(
    app: &mut crate::app::App,
    delta: lux_platform::ScrollDelta,
) -> bool {
    let Some(picker) = app.ui.git.branch_picker.as_ref() else {
        return false;
    };
    let total = picker.rows().len();
    let steps = crate::overlay_list::wheel_steps(7, delta, app.scale_factor);
    if steps == 0 || total == 0 {
        return true;
    }
    if let Some(picker) = app.ui.git.branch_picker.as_mut() {
        picker.selected_index = picker
            .selected_index
            .saturating_add_signed(steps)
            .min(total - 1);
    }
    app.scheduler.invalidate_all();
    true
}

fn list_frame(
    app: &crate::app::App,
    selected: usize,
    total: usize,
) -> crate::overlay_list::ListFrame {
    let metrics = crate::modal::ModalMetrics::from_app(app);
    crate::overlay_list::centered_frame(
        metrics.vp_width,
        metrics.vp_height,
        metrics.tab_bar_height,
        metrics.status_bar,
        metrics.scale,
        total,
        selected,
    )
}

fn close(app: &mut crate::app::App) {
    app.ui.git.branch_picker = None;
    crate::focus::focus_editor(app);
    app.scheduler.invalidate_all();
}

enum Choice {
    Create(String),
    Switch(String),
    Commit(String),
}

fn confirm(app: &mut crate::app::App) {
    let choice = {
        let Some(picker) = app.ui.git.branch_picker.as_ref() else {
            return;
        };
        let rows = picker.row_kinds();
        let row = rows.get(picker.selected_index);
        match row {
            Some(Row::Commit) => {
                let message = picker.query.text().trim().to_string();
                Some(Choice::Commit(message))
            }
            Some(Row::Branch(name)) => Some(Choice::Switch(name.clone())),
            Some(Row::Create) => {
                let name = picker.query.text().trim().to_string();
                if name.is_empty() {
                    None
                } else {
                    Some(Choice::Create(name))
                }
            }
            None => None,
        }
    };
    if matches!(&choice, Some(Choice::Commit(message)) if message.is_empty()) {
        // Keep the prompt open: an empty message is never committed.
        app.ui.announcement = Some("Type a commit message".into());
        app.scheduler.invalidate_all();
        return;
    }
    let amend = app.ui.git.branch_picker.as_ref().is_some_and(|p| p.amend);
    if amend
        && let Some(Choice::Commit(message)) = &choice
        && let Some(picker) = app.ui.git.branch_picker.as_mut()
        && picker.confirm_message.as_ref() != Some(message)
    {
        picker.confirm_message = Some(message.clone());
        app.scheduler.invalidate_all();
        return;
    }
    app.ui.git.branch_picker = None;
    crate::focus::focus_editor(app);
    match choice {
        Some(Choice::Create(name)) => super::job::request_create_branch(app, name),
        Some(Choice::Switch(name)) => super::job::request_switch_branch(app, name),
        Some(Choice::Commit(message)) => super::job::request_commit(app, message, amend),
        None => {
            app.ui.announcement = Some("Type a branch name".into());
            app.scheduler.invalidate_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BranchPicker;

    #[test]
    fn commit_prompt_has_one_row_that_echoes_the_message() {
        let mut picker = BranchPicker::commit_prompt();
        assert_eq!(picker.rows(), vec!["Type a commit message".to_string()]);
        picker.query.push_str("Fix the gutter");
        assert_eq!(
            picker.rows(),
            vec!["Commit staged changes: Fix the gutter".to_string()]
        );
        assert_eq!(
            picker.placeholder(),
            "Commit message for the staged changes…"
        );
    }

    #[test]
    fn branch_picker_keeps_its_branch_placeholder() {
        let picker = BranchPicker::new(vec!["main".into()], false);
        assert_eq!(picker.placeholder(), "Select or create a branch…");
        assert!(picker.rows().contains(&"main".to_string()));
    }

    #[test]
    fn enter_on_an_empty_commit_message_keeps_the_prompt_open() {
        let mut app = crate::app::App::new(
            include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec(),
        );
        super::super::open_commit_prompt(&mut app);
        super::confirm(&mut app);
        assert!(app.ui.git.branch_picker.is_some());
        assert_eq!(
            app.ui.announcement.as_deref(),
            Some("Type a commit message")
        );
    }
}
