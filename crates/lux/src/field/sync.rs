//! Post-edit synchronization and inline caret navigation for focused `QueryField`s.

use lux_platform::event::KeyEvent;
use lux_platform::{ElementState, Key, NamedKey};

use crate::app::App;

/// Refreshes the active modal or search bar after its `QueryField` changed
/// (paste, cut, undo, redo, IME commit, forward delete, or space).
pub(crate) fn sync_after_edit(app: &mut App) {
    if let Some(palette) = app.ui.command_palette.as_mut() {
        palette.selected_index = 0;
        return;
    }
    if let Some(picker) = app.ui.git.branch_picker.as_mut() {
        picker.selected_index = 0;
        return;
    }
    if let Some(picker) = app.ui.language_picker.as_mut() {
        picker.selected_index = 0;
        return;
    }
    if let Some(list) = app.documents.strip.list.as_mut() {
        list.selected_index = 0;
        return;
    }
    if let Some(picker) = app.ui.build.picker.as_mut() {
        picker.selected = 0;
        return;
    }
    if let Some(picker) = app.ui.project.picker.as_mut() {
        picker.selected = 0;
        return;
    }
    if let Some(picker) = app.ui.theme_picker.as_mut() {
        picker.selected_index = 0;
        if let Some(candidate) = picker.current_candidate() {
            app.preview_theme(candidate);
        }
        return;
    }
    if let Some(picker) = app.ui.snippets.picker.as_mut() {
        picker.selected_index = 0;
        return;
    }
    if let Some(goto) = app.ui.goto_anything.as_mut() {
        goto.selected_index = 0;
        crate::goto::refresh_and_preview(app);
        return;
    }
    if app.ui.search_bar.is_some() {
        let buffer = app.buffer.clone();
        let next_sel = app.ui.search_bar.as_mut().and_then(|search| {
            search.sync_query(&buffer);
            search.search_bar.current()
        });
        if let Some(sel) = next_sel {
            crate::search::select_match(app, sel);
        }
        return;
    }
    if app.ui.project_search.is_some() {
        crate::project_search::sync_after_field_edit(app);
    }
}

/// Handles Space, Delete, and horizontal caret movement (`ArrowLeft` /
/// `ArrowRight`, plus Cmd+Left/Right on macOS) for any focused `QueryField`
/// so they edit the field instead of leaking into the underlying editor buffer.
pub(crate) fn edit_focused_field_navigation(app: &mut App, event: &KeyEvent) -> bool {
    if event.state != ElementState::Pressed || !super::has_text_field(app) {
        return false;
    }
    let shift = app.modifiers.shift;
    let cmd = super::command_held(app);
    let plain = !app.modifiers.meta && !app.modifiers.control && !app.modifiers.alt;

    let (handled, mutated) = match &event.key {
        Key::Named(NamedKey::Space) if plain => {
            if let Some(field) = super::text_field(app) {
                field.push_str(" ");
                (true, true)
            } else {
                (false, false)
            }
        }
        Key::Named(NamedKey::Delete) if plain => {
            if let Some(field) = super::text_field(app) {
                field.delete_forward();
                (true, true)
            } else {
                (false, false)
            }
        }
        Key::Named(NamedKey::ArrowLeft) if plain => {
            if let Some(field) = super::text_field(app) {
                field.move_left(shift);
                (true, false)
            } else {
                (false, false)
            }
        }
        Key::Named(NamedKey::ArrowRight) if plain => {
            if let Some(field) = super::text_field(app) {
                field.move_right(shift);
                (true, false)
            } else {
                (false, false)
            }
        }
        Key::Named(NamedKey::ArrowLeft) if cmd && !app.modifiers.alt => {
            if let Some(field) = super::text_field(app) {
                field.move_home(shift);
                (true, false)
            } else {
                (false, false)
            }
        }
        Key::Named(NamedKey::ArrowRight) if cmd && !app.modifiers.alt => {
            if let Some(field) = super::text_field(app) {
                field.move_end(shift);
                (true, false)
            } else {
                (false, false)
            }
        }
        _ => (false, false),
    };

    if mutated {
        sync_after_edit(app);
    }
    if handled {
        app.scheduler.invalidate_all();
    }
    handled
}
