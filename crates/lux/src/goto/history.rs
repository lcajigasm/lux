//! Window-local jump history and a single explicit mark. Tab IDs remain
//! stable across renames and reopens, including similarly named files.
use super::GotoSnapshot;
use crate::app::App;
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position;
use lux_core::selection::Selection;
use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct History {
    back: VecDeque<GotoSnapshot>,
    forward: VecDeque<GotoSnapshot>,
    mark: Option<GotoSnapshot>,
}

fn push(stack: &mut VecDeque<GotoSnapshot>, mut point: GotoSnapshot) {
    point.touched = Vec::new();
    if stack.len() == 64 {
        stack.pop_front();
    }
    stack.push_back(point);
}

pub(crate) fn record(app: &mut App, point: GotoSnapshot) {
    let history = &mut app.documents.jumps;
    history.forward.clear();
    push(&mut history.back, point);
}

pub(crate) fn remember(app: &mut App) {
    let point = GotoSnapshot::take(app);
    record(app, point);
}

fn restore(app: &mut App, point: &GotoSnapshot) -> bool {
    let Some(tab) = point.active_tab else {
        return false;
    };
    if app.documents.tabs.position(tab).is_none() {
        let Some(index) = app
            .documents
            .closed_entries
            .iter()
            .position(|e| e.tab_id == tab)
        else {
            return false;
        };
        let entry = &app.documents.closed_entries[index];
        // Never create a competing copy of a path already open under a
        // new tab ID, or resurrect an explicitly discarded dirty buffer.
        if entry.is_dirty()
            || entry.path.as_ref().is_some_and(|path| {
                app.documents
                    .entries
                    .iter()
                    .any(|e| e.path.as_ref() == Some(path))
            })
            || !app.documents.tabs.reopen_closed(tab)
        {
            return false;
        }
        let entry = app.documents.closed_entries.remove(index);
        app.documents.entries.push(entry);
    }
    if app.ui.split.is_active()
        && point.group < app.ui.split.panes.len()
        && point.group != app.ui.split.active_pane
    {
        app.focus_group(point.group);
    }
    if !app.switch_to_tab(tab) {
        return false;
    }
    // Never install stale byte positions after an edit or disk reload.
    if app.buffer.revision() == point.revision {
        app.cursors = point.cursors.clone();
        app.viewport.scroll_x = point.scroll_x;
        app.viewport.scroll_y = point.scroll_y;
    } else {
        let offset = point
            .cursors
            .primary()
            .head
            .char
            .min(app.buffer.len_chars());
        let pos = Position::from_char(&app.buffer, offset);
        app.cursors = MultiCursor::new(Selection::cursor(pos));
        app.reveal_primary_cursor();
    }
    app.fold_state
        .unfold_cursor(app.cursors.primary().head.line);
    app.reset_goal_columns();
    crate::focus::focus_editor(app);
    app.scheduler.invalidate_all();
    true
}

pub(crate) fn travel(app: &mut App, forward: bool) {
    let origin = GotoSnapshot::take(app);
    loop {
        let history = &mut app.documents.jumps;
        let target = if forward {
            history.forward.pop_back()
        } else {
            history.back.pop_back()
        };
        let Some(target) = target else {
            app.documents.message = Some(
                if forward {
                    "No next jump"
                } else {
                    "No previous jump"
                }
                .into(),
            );
            app.scheduler.invalidate_all();
            return;
        };
        if restore(app, &target) {
            let history = &mut app.documents.jumps;
            push(
                if forward {
                    &mut history.back
                } else {
                    &mut history.forward
                },
                origin,
            );
            return;
        }
    }
}

pub(crate) fn set_mark(app: &mut App) {
    app.documents.jumps.mark = Some(GotoSnapshot::take(app));
    app.documents.message = Some("Mark set".into());
    app.scheduler.invalidate_all();
}

pub(crate) fn visit_mark(app: &mut App, swap: bool) {
    let origin = GotoSnapshot::take(app);
    if let Some(mark) = app.documents.jumps.mark.clone()
        && restore(app, &mark)
    {
        if swap {
            app.documents.jumps.mark = Some(origin.clone());
        }
        record(app, origin);
        return;
    }
    app.documents.message = Some("No reachable mark".into());
    app.scheduler.invalidate_all();
}

pub(crate) fn select_to_mark(app: &mut App) {
    if let Some(mark) = &app.documents.jumps.mark
        && mark.active_tab == app.documents.active_tab
    {
        let offset = mark.cursors.primary().head.char.min(app.buffer.len_chars());
        let pos = Position::from_char(&app.buffer, offset);
        app.cursors = MultiCursor::new(Selection::new(pos, app.cursors.primary().head));
        app.reset_goal_columns();
    } else {
        app.documents.message = Some("Set a mark in this tab first".into());
    }
    app.scheduler.invalidate_all();
}
