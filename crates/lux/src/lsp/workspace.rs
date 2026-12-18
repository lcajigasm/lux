//! Preview server edits as a set of unsaved tabs. No implicit disk write.
//! Planning, path checks, file reads and protocol requests run off the UI thread.
mod history;
mod plan;
pub(crate) use history::step;

use super::formatting;
use crate::{app::App, palette::PalettePrompt};
use lux_lsp::{
    CodeActions, Rename,
    async_lsp::lsp_types::{CodeActionOrCommand, Range, WorkspaceEdit},
};
use lux_platform::PlatformContext;

#[derive(Default)]
pub(crate) struct State {
    generation: u64,
    groups: Vec<history::Group>,
}
pub(crate) struct Reply {
    apply: bool,
    origin: Option<u64>,
    generation: u64,
    revision: u64,
    result: Result<plan::Preview, String>,
}

pub(crate) struct Review {
    pub(crate) rows: Vec<String>,
    plan: plan::Preview,
}

fn name_ok(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c == '_' || c.is_alphabetic())
        && chars.all(|c| c == '_' || c.is_alphanumeric())
}

pub(crate) fn request(app: &mut App, ctx: &dyn PlatformContext, name: Option<&str>) -> bool {
    if name.is_some_and(|n| !name_ok(n)) {
        app.documents.message = Some("Enter a nonempty identifier without spaces".into());
        return false;
    }
    let Some(url) = app.ui.lsp.current_url.clone() else {
        super::actions::report_no_server(app);
        return true;
    };
    let Some(binding) = app.ui.lsp.bindings.get(&url).cloned() else {
        super::actions::report_no_server(app);
        return true;
    };
    if !formatting::can_format(app) || app.ui.split.is_active() {
        app.documents.message = Some("Use a single editable pane for workspace actions".into());
        return true;
    }
    let pos = super::lsp_position(&app.buffer, app.cursors.primary().head);
    let diagnostics =
        lux_lsp::Diagnostics::new(binding.session.clone()).for_document(&binding.server_url);
    let diagnostics = diagnostics
        .into_iter()
        .filter(|d| d.range.start <= pos && pos <= d.range.end)
        .collect::<Vec<_>>();
    let name = name.map(str::to_owned);
    let sender = app.ui.lsp.sender.clone();
    let wake = ctx.background_waker();
    let revision = app.buffer.revision();
    let origin = app.documents.active_buffer_id();
    app.ui.lsp.workspace.generation += 1;
    let generation = app.ui.lsp.workspace.generation;
    app.sync_active_document_to_entry();
    let open = plan::open_files(app);
    let task = std::thread::Builder::new()
        .name("lux-workspace-edit".into())
        .spawn(move || {
            let result = (|| {
                let uri = &binding.server_url;
                let (edit, label) = if let Some(name) = name {
                    let rename = Rename::new(binding.session.clone());
                    let edit = lux_lsp::block_on(rename.rename(uri, pos, &name))
                        .map_err(|e| e.to_string())?
                        .ok_or("This symbol cannot be renamed")?;
                    (edit, format!("Rename to {name}"))
                } else {
                    let actions = CodeActions::new(binding.session.clone());
                    let range = diagnostics
                        .first()
                        .map_or_else(|| Range::new(pos, pos), |d| d.range);
                    let choices = lux_lsp::block_on(actions.code_actions(uri, range, diagnostics))
                        .map_err(|e| e.to_string())?;
                    first_fix(&actions, choices)?
                };
                plan::prepare(edit, label, open, &binding)
            })();
            let _ = sender.send(super::LspEvent::Workspace(Box::new(Reply {
                apply: false,
                origin,
                generation,
                revision,
                result,
            })));
            wake();
        });
    app.documents.message = Some(match task {
        Ok(_) => "Preparing workspace preview…".into(),
        Err(e) => format!("Workspace request failed: {e}"),
    });
    true
}

fn first_fix(
    actions: &CodeActions,
    choices: Vec<CodeActionOrCommand>,
) -> Result<(WorkspaceEdit, String), String> {
    for item in choices {
        let CodeActionOrCommand::CodeAction(mut action) = item else {
            continue;
        };
        if action.disabled.is_some()
            || action
                .kind
                .as_ref()
                .is_some_and(|k| !k.as_str().starts_with("quickfix"))
        {
            continue;
        }
        if action.edit.is_none() {
            action = lux_lsp::block_on(actions.resolve(action)).map_err(|e| e.to_string())?;
        }
        if action.command.is_none()
            && action.disabled.is_none()
            && let Some(edit) = action.edit
        {
            return Ok((edit, action.title));
        }
    }
    Err("No text-only quick fix at this location".into())
}

pub(super) fn show(app: &mut App, reply: Reply) {
    if app.ui.lsp.workspace.generation != reply.generation {
        return;
    }
    if reply.origin != app.documents.active_buffer_id()
        || app.buffer.revision() != reply.revision
        || app.ui.command_palette.is_some()
    {
        app.documents.message =
            Some("Workspace preview cancelled because the editor changed".into());
        return;
    }
    match reply.result {
        Err(error) => app.documents.message = Some(error),
        Ok(plan) if reply.apply => {
            app.documents.message = Some(match history::apply(app, plan) {
                Ok(n) => format!("Edited {n} file(s). Review and save the modified tabs."),
                Err(e) => format!("No changes applied: {e}"),
            });
        }
        Ok(plan) => {
            let rows = plan.rows.clone();
            app.open_palette_prompt(PalettePrompt::Workspace, "");
            if let Some(p) = &mut app.ui.command_palette {
                p.review = Some(Box::new(Review { rows, plan }));
            }
            app.documents.message =
                Some("Review all changes. Enter applies to unsaved tabs, Esc cancels.".into());
        }
    }
}

pub(crate) fn accept(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(review) = app
        .ui
        .command_palette
        .as_mut()
        .and_then(|p| p.review.take())
    else {
        return;
    };
    let origin = app.documents.active_buffer_id();
    let revision = app.buffer.revision();
    app.ui.lsp.workspace.generation += 1;
    let generation = app.ui.lsp.workspace.generation;
    let sender = app.ui.lsp.sender.clone();
    app.documents.message = Some("Checking reviewed files…".into());
    crate::ui_io::spawn(app, Some(ctx), move || {
        let result = plan::revalidate(review.plan);
        let _ = sender.send(super::LspEvent::Workspace(Box::new(Reply {
            apply: true,
            origin,
            generation,
            revision,
            result,
        })));
        None
    });
}

pub(crate) struct Excerpt {
    pub path: std::path::PathBuf,
    pub line: u64,
    pub before: String,
    pub after: String,
}

pub(crate) fn review_excerpts(
    app: &mut App,
    ctx: &dyn PlatformContext,
    root: std::path::PathBuf,
    changes: Vec<Excerpt>,
) {
    app.sync_active_document_to_entry();
    let open = plan::open_files(app);
    let revision = app.buffer.revision();
    let origin = app.documents.active_buffer_id();
    app.ui.lsp.workspace.generation += 1;
    let generation = app.ui.lsp.workspace.generation;
    let sender = app.ui.lsp.sender.clone();
    crate::ui_io::spawn(app, Some(ctx), move || {
        let result = plan::excerpts(root, changes, open);
        let _ = sender.send(super::LspEvent::Workspace(Box::new(Reply {
            apply: false,
            origin,
            generation,
            revision,
            result,
        })));
        None
    });
}

#[cfg(test)]
mod excerpt_tests;
