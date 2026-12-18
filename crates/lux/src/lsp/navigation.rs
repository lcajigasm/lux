//! Language locations share Goto's rollback, keyboard, mouse and latest-wins preview.
use std::collections::HashSet;

use lux_core::position::Position as CorePosition;
use lux_lsp::Navigation;
use lux_lsp::async_lsp::lsp_types::{Location, Position};
use lux_platform::PlatformContext;

use super::LspEvent;
use crate::app::App;
use crate::goto::{self, GotoItem, GotoItemKind, GotoMode, GotoSnapshot, GotoState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Definitions,
    References,
}

impl Kind {
    pub(crate) fn placeholder(self) -> &'static str {
        match self {
            Self::Definitions => "Filter definitions by path…",
            Self::References => "Filter references by path…",
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    generation: u64,
}

pub(crate) struct Reply {
    generation: u64,
    revision: u64,
    caret: usize,
    kind: Kind,
    result: Result<Vec<Location>, String>,
}

impl Reply {
    pub(crate) fn new(app: &App, kind: Kind, result: Result<Vec<Location>, String>) -> Self {
        Self {
            generation: app.ui.lsp.navigation.generation,
            revision: app.buffer.revision(),
            caret: app.cursors.primary().head.char,
            kind,
            result,
        }
    }
}

pub(super) fn request(app: &mut App, ctx: &dyn PlatformContext, kind: Kind) {
    let (Some(session), Some(url)) = (app.ui.lsp.session(), app.ui.lsp.server_url()) else {
        super::actions::report_no_server(app);
        return;
    };
    let pos = super::lsp_position(&app.buffer, app.cursors.primary().head);
    let sender = app.ui.lsp.sender.clone();
    let wake = ctx.background_waker();
    app.ui.lsp.navigation.generation = app.ui.lsp.navigation.generation.wrapping_add(1);
    let mut reply = Reply::new(app, kind, Ok(Vec::new()));
    if let Err(error) = std::thread::Builder::new()
        .name("lux-lsp-navigation".into())
        .spawn(move || {
            let nav = Navigation::new(session);
            reply.result = match kind {
                Kind::Definitions => pollster::block_on(nav.definition(&url, pos)),
                Kind::References => pollster::block_on(nav.references(&url, pos, true)),
            }
            .map_err(|error| error.to_string());
            if sender.send(LspEvent::NavigationReady(reply)).is_ok() {
                wake();
            }
        })
    {
        app.documents.message = Some(format!("Could not start navigation: {error}"));
        app.scheduler.invalidate_all();
    }
}

pub(super) fn show(app: &mut App, ctx: &dyn PlatformContext, reply: Reply) -> bool {
    if reply.generation != app.ui.lsp.navigation.generation
        || reply.revision != app.buffer.revision()
        || reply.caret != app.cursors.primary().head.char
        || crate::modal::is_any_modal_open(app)
    {
        return false;
    }
    let locations = match reply.result {
        Err(error) => {
            app.documents.message = Some(format!("Language navigation failed: {error}"));
            return true;
        }
        Ok(locations) if locations.is_empty() => {
            app.documents.message = Some(match reply.kind {
                Kind::Definitions => "No definitions found".into(),
                Kind::References => "No references found".into(),
            });
            return true;
        }
        Ok(locations) => locations,
    };

    let mut seen = HashSet::new();
    let mut items = Vec::new();
    let mut unavailable = 0;
    for location in locations {
        let uri = app.ui.lsp.bindings.app_url(&location.uri);
        let Ok(path) = uri.to_file_path() else {
            unavailable += 1;
            continue;
        };
        let Some(full) = path.to_str() else {
            unavailable += 1;
            continue;
        };
        let start = location.range.start;
        if !seen.insert((full.to_owned(), start.line, start.character)) {
            continue;
        }
        let line = start.line.saturating_add(1);
        let col = start.character.saturating_add(1);
        items.push(GotoItem {
            label: path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(full)
                .into(),
            subtitle: full.into(),
            path: full.into(),
            detail: format!("{line}:{col}"),
            hits: vec![],
            subtitle_hits: vec![],
            line: Some(line),
            col: Some(col),
            kind: GotoItemKind::File {
                line: Some(line),
                col: Some(col),
            },
        });
    }
    app.documents.message =
        (unavailable > 0).then(|| format!("{unavailable} unsupported language target(s)"));
    if items.is_empty() {
        return true;
    }

    let direct = reply.kind == Kind::Definitions && items.len() == 1;
    crate::modal::dismiss_all_modals(app);
    goto::preview::promote(app);
    app.ui.lsp.hover_popup = None;
    app.ui.lsp.completion_popup = None;
    app.ui.dialogs.jobs.set_wake(ctx.background_waker());
    app.ui.goto_anything = Some(GotoState {
        mode: GotoMode::Locations(reply.kind),
        snapshot: Some(GotoSnapshot::take(app)),
        items: items.clone(),
        locations: items,
        ..Default::default()
    });
    app.chrome
        .focus
        .set_focus(lux_ui::focus::FocusTarget::CommandPalette);
    goto::update_live_preview(app);
    if direct {
        accept(app, ctx);
    }
    true
}

pub(crate) fn filter(goto: &mut GotoState) {
    let query = goto.query.as_str().to_lowercase();
    goto.items = goto
        .locations
        .iter()
        .filter(|item| item.path.to_lowercase().contains(&query))
        .cloned()
        .collect();
    goto.selected_index = 0;
    goto.notice = goto.items.is_empty().then_some("No matching locations");
}

/// Decode the server's UTF-16 column only after the target buffer is active.
pub(crate) fn position(app: &App, line: u32, col: Option<u32>) -> CorePosition {
    let pos = Position::new(line.saturating_sub(1), col.unwrap_or(1).saturating_sub(1));
    let offset = super::completion_accept::lsp_position_to_char(&app.buffer, pos);
    CorePosition::from_char(&app.buffer, offset)
}

/// Enter while reading commits exactly the requested preview when it arrives.
/// Changing selection cancels the queued acceptance along with the read.
pub(crate) fn accept(app: &mut App, ctx: &dyn PlatformContext) -> bool {
    let Some(panel) = app.ui.goto_anything.as_mut() else {
        return false;
    };
    if !matches!(panel.mode, GotoMode::Locations(_)) {
        return false;
    }
    if panel.preview.is_some() {
        panel.accept_on_load = true;
        return true;
    }
    let Some(item) = panel.items.get(panel.selected_index) else {
        return true;
    };
    if panel.notice.is_some()
        || app.documents.path.as_deref() != Some(std::path::Path::new(&item.path))
    {
        return true;
    }
    if let Some(snapshot) = panel.snapshot.take() {
        goto::history::record(app, snapshot);
    }
    app.ui.goto_anything = None;
    goto::preview::promote(app);
    if app.ui.lsp.session().is_none() {
        super::sync_opened_document(app, ctx);
    }
    crate::focus::focus_editor(app);
    app.scheduler.invalidate_all();
    true
}

pub(crate) fn back(app: &mut App) {
    goto::history::travel(app, false);
}
