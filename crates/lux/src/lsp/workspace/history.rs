//! Linked undo only while every participant still has its original history.
//! A newer edit in another tab blocks the operation instead of undoing it.
use super::{App, formatting, plan::Preview};
use crate::document::DocumentEntry;

struct Step {
    id: u64,
    before: u64,
    after: u64,
}
pub(super) struct Group {
    steps: Vec<Step>,
    undone: bool,
}

pub(super) fn apply(app: &mut App, preview: Preview) -> Result<usize, String> {
    if app.ui.split.is_active()
        || !formatting::can_format(app)
        || app.documents.active_tab.is_none()
    {
        return Err("finish the current operation first".into());
    }
    app.sync_active_document_to_entry();
    for target in &preview.targets {
        let matching = app
            .documents
            .entries
            .iter()
            .filter(|e| e.path.as_ref() == Some(&target.path))
            .collect::<Vec<_>>();
        let valid = match (target.id, matching.as_slice()) {
            (None, []) => true,
            (Some(id), [entry]) => {
                entry.buffer_id == id
                    && !entry.is_dirty()
                    && entry.buffer.revision() == target.original.revision()
            }
            _ => false,
        };
        if !valid {
            return Err(format!("{} changed during review", target.path.display()));
        }
    }
    let origin = app.documents.active_tab.unwrap();
    let mut steps = Vec::new();
    for target in preview.targets {
        let tab = match target.id {
            Some(id) => {
                app.documents
                    .entries
                    .iter()
                    .find(|e| e.buffer_id == id)
                    .unwrap()
                    .tab_id
            }
            None => {
                let title = target
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let tab = app.documents.tabs.open(title);
                app.documents.entries.push(DocumentEntry::new(
                    tab,
                    Some(target.path),
                    target.original,
                ));
                tab
            }
        };
        app.switch_to_tab(tab);
        let before = app.history.state_id();
        let revision = app.buffer.revision();
        formatting::finish(app, revision, Ok(target.prepared));
        app.sync_active_document_to_entry();
        steps.push(Step {
            id: app.documents.active_buffer_id().unwrap(),
            before,
            after: app.history.state_id(),
        });
    }
    app.switch_to_tab(origin);
    let count = steps.len();
    if count > 1 {
        app.ui.lsp.workspace.groups.push(Group {
            steps,
            undone: false,
        });
    }
    app.update_document_title();
    app.scheduler.invalidate_all();
    Ok(count)
}

pub(crate) fn step(app: &mut App, redo: bool) -> Option<bool> {
    let id = app.documents.active_buffer_id()?;
    let state = app.history.state_id();
    let expected = |step: &Step| if redo { step.before } else { step.after };
    let index = app.ui.lsp.workspace.groups.iter().rposition(|g| {
        g.undone == redo
            && g.steps.iter().any(|s| {
                s.id == id
                    && expected(s) == state
                    && (!redo || app.history.redo_state_id() == Some(s.after))
            })
    })?;
    let origin = app.documents.active_tab?;
    app.sync_active_document_to_entry();
    let group = &app.ui.lsp.workspace.groups[index];
    let tabs = group
        .steps
        .iter()
        .map(|s| {
            app.documents
                .entries
                .iter()
                .find(|e| {
                    e.buffer_id == s.id
                        && e.history.state_id() == expected(s)
                        && if redo {
                            e.history.redo_state_id() == Some(s.after)
                        } else {
                            e.history.can_undo()
                        }
                })
                .map(|e| e.tab_id)
        })
        .collect::<Option<Vec<_>>>();
    let Some(tabs) = tabs.filter(|_| !app.ui.split.is_active() && formatting::can_format(app))
    else {
        app.documents.message =
            Some("Linked undo needs every affected tab at the same edit in a single pane".into());
        return Some(false);
    };
    for tab in tabs {
        app.switch_to_tab(tab);
        if redo {
            app.redo_local_step();
        } else {
            app.undo_local_step();
        }
        app.sync_active_document_to_entry();
    }
    app.switch_to_tab(origin);
    app.ui.lsp.workspace.groups[index].undone = !redo;
    app.update_document_title();
    app.scheduler.invalidate_all();
    Some(true)
}
