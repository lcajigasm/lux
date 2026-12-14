use std::path::Path;
use std::thread;

use lux_core::buffer::Buffer;
use lux_lsp::async_lsp::lsp_types::{FormattingOptions, Position, TextEdit};
use lux_lsp::{Completion, Formatting, Hover, Navigation};
use lux_platform::PlatformContext;

use super::LspEvent;
use crate::app::App;

/// Says why a language command did nothing instead of failing silently.
fn report_no_server(app: &mut App) {
    let starting = app
        .ui
        .lsp
        .current_url
        .as_ref()
        .is_some_and(|url| app.ui.lsp.bindings.pending.contains(url));
    app.documents.message = Some(if starting {
        "The language server is still starting".into()
    } else {
        "No language server for this file".into()
    });
    app.scheduler.invalidate_all();
}

pub(crate) fn request_completion(app: &mut App, ctx: &dyn PlatformContext) {
    request_completion_with_trigger(app, Some(ctx), None, true);
}

pub(crate) fn request_completion_with_trigger(
    app: &mut App,
    ctx: Option<&dyn PlatformContext>,
    trigger_character: Option<String>,
    explicit: bool,
) {
    let head = app.cursors.primary().head;
    let lsp_pos = super::lsp_position(&app.buffer, head);

    if let Some(doc_path) = app.documents.active_entry().and_then(|e| e.path.as_ref())
        && app.ui.settings.is_settings_path(doc_path)
    {
        let text = app.buffer.text();
        let byte_offset = position_to_byte_offset(&text, lsp_pos);
        let handled = crate::settings::SettingsState::complete_buffer(app, &text, byte_offset);
        if handled {
            return;
        }
    }

    let (prefix_start, prefix) = super::auto_complete::word_prefix_at(&app.buffer, head.char);
    let generation = app.ui.lsp.auto_complete.next_generation();

    if let Some(session) = app.ui.lsp.session()
        && let Some(url) = app.ui.lsp.server_url()
        && let Some(ctx) = ctx
    {
        app.ui.lsp.auto_complete.mark_pending(prefix_start);
        let sender = app.ui.lsp.sender.clone();
        let waker = ctx.background_waker();

        thread::Builder::new()
            .name("lux-lsp-complete".into())
            .spawn(move || {
                let comp = Completion::new(session);
                let event = match pollster::block_on(comp.complete_list(
                    &url,
                    lsp_pos,
                    trigger_character,
                )) {
                    Ok(batch) => LspEvent::CompletionsReady {
                        generation,
                        items: batch.items,
                        is_incomplete: batch.is_incomplete,
                        anchor_char: prefix_start,
                    },
                    Err(_) => LspEvent::CompletionsFailed { generation },
                };
                if sender.send(event).is_ok() {
                    waker();
                }
            })
            .ok();
        return;
    }

    // Offline / no active LSP server: fall back to buffer-word completion.
    if trigger_character.is_some() && !explicit {
        return;
    }
    let items = super::auto_complete::buffer_word_completion(&app.buffer, head.char, &prefix);
    if !items.is_empty() {
        let popup = super::CompletionPopupState::new(
            items,
            prefix,
            generation,
            false,
            super::CompletionSource::BufferWords,
            prefix_start,
        );
        if !popup.is_empty() {
            app.ui.lsp.completion_popup = Some(popup);
            app.scheduler.invalidate_all();
            return;
        }
    }
    app.ui.lsp.completion_popup = None;
    if explicit {
        report_no_server(app);
    }
}

pub(crate) fn request_hover(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(session) = app.ui.lsp.session() else {
        report_no_server(app);
        return;
    };
    let Some(url) = app.ui.lsp.server_url() else {
        return;
    };

    let lsp_pos = super::lsp_position(&app.buffer, app.cursors.primary().head);

    let sender = app.ui.lsp.sender.clone();
    let waker = ctx.background_waker();

    thread::Builder::new()
        .name("lux-lsp-hover".into())
        .spawn(move || {
            let h = Hover::new(session);
            if let Ok(hover_res) = pollster::block_on(h.hover(&url, lsp_pos)) {
                let text = hover_res.map(|h| h.text);
                if sender.send(LspEvent::HoverReady { text }).is_ok() {
                    waker();
                }
            }
        })
        .ok();
}

pub(crate) fn goto_definition(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(session) = app.ui.lsp.session() else {
        report_no_server(app);
        return;
    };
    let Some(url) = app.ui.lsp.server_url() else {
        return;
    };

    let lsp_pos = super::lsp_position(&app.buffer, app.cursors.primary().head);

    let sender = app.ui.lsp.sender.clone();
    let waker = ctx.background_waker();

    thread::Builder::new()
        .name("lux-lsp-definition".into())
        .spawn(move || {
            let nav = Navigation::new(session);
            if let Ok(locations) = pollster::block_on(nav.definition(&url, lsp_pos))
                && sender.send(LspEvent::DefinitionReady { locations }).is_ok()
            {
                waker();
            }
        })
        .ok();
}

pub(crate) fn find_references(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(session) = app.ui.lsp.session() else {
        report_no_server(app);
        return;
    };
    let Some(url) = app.ui.lsp.server_url() else {
        return;
    };

    let lsp_pos = super::lsp_position(&app.buffer, app.cursors.primary().head);

    let sender = app.ui.lsp.sender.clone();
    let waker = ctx.background_waker();

    thread::Builder::new()
        .name("lux-lsp-references".into())
        .spawn(move || {
            let nav = Navigation::new(session);
            if let Ok(locations) = pollster::block_on(nav.references(&url, lsp_pos, true))
                && sender.send(LspEvent::ReferencesReady { locations }).is_ok()
            {
                waker();
            }
        })
        .ok();
}

pub(crate) fn format_document(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(session) = app.ui.lsp.session() else {
        report_no_server(app);
        return;
    };
    let Some(url) = app.ui.lsp.server_url() else {
        return;
    };

    let sender = app.ui.lsp.sender.clone();
    let waker = ctx.background_waker();

    thread::Builder::new()
        .name("lux-lsp-format".into())
        .spawn(move || {
            let fmt = Formatting::new(session);
            if let Ok(edits) = pollster::block_on(fmt.document(
                &url,
                FormattingOptions {
                    tab_size: 4,
                    insert_spaces: true,
                    ..Default::default()
                },
            )) && sender.send(LspEvent::FormattingReady { edits }).is_ok()
            {
                waker();
            }
        })
        .ok();
}

/// Previews `target_line` (0-based) and `target_col` (0-based) of `target_path`
/// in a transient preview tab (V-01), recording the previous tab, carets, and
/// scroll so Escape restores them.
pub(crate) fn preview_location(
    app: &mut App,
    target_path: &Path,
    target_line: usize,
    target_col: usize,
) {
    crate::goto::preview::preview_file(
        app,
        target_path.to_path_buf(),
        Some(target_line as u32 + 1),
        Some(target_col as u32 + 1),
    );
}

/// Moves to `target_line` of `target_path`. A file that is not open yet is
/// read on the document worker; the cursor moves when it lands.
pub(crate) fn jump_to_location(
    app: &mut App,
    ctx: Option<&dyn PlatformContext>,
    target_path: &Path,
    target_line: usize,
) {
    if app.documents.path.as_deref() == Some(target_path) {
        crate::goto::jump_to_line(app, target_line as u32 + 1);
        return;
    }

    if let Some(entry) = app
        .documents
        .entries
        .iter()
        .find(|e| e.path.as_deref() == Some(target_path))
    {
        let tab_id = entry.tab_id;
        app.switch_to_tab(tab_id);
        crate::goto::jump_to_line(app, target_line as u32 + 1);
    } else {
        crate::document::open_queue::open_at(
            app,
            ctx,
            target_path.to_path_buf(),
            Some(target_line as u32 + 1),
            None,
        );
    }
}

pub(crate) fn apply_lsp_edits(app: &mut App, edits: &[TextEdit]) {
    if edits.is_empty() {
        return;
    }
    let mut sorted = edits.to_vec();
    sorted.sort_by_key(|e| std::cmp::Reverse(e.range.start));

    let mut current_text = app.buffer.text();
    for edit in sorted {
        let start_byte = position_to_byte_offset(&current_text, edit.range.start);
        let end_byte = position_to_byte_offset(&current_text, edit.range.end);
        let mut new_text = String::with_capacity(current_text.len() + edit.new_text.len());
        new_text.push_str(&current_text[..start_byte]);
        new_text.push_str(&edit.new_text);
        new_text.push_str(&current_text[end_byte..]);
        current_text = new_text;
    }

    if let Ok(new_buf) = Buffer::from_bytes(current_text.as_bytes()) {
        app.buffer = new_buf;
        app.update_syntax_on_open();
    }
}

pub(crate) fn position_to_byte_offset(text: &str, position: Position) -> usize {
    let mut byte_offset = 0;
    for (line_index, line) in text.split_inclusive('\n').enumerate() {
        if line_index as u32 == position.line {
            let mut utf16_units = 0u32;
            for (offset_in_line, ch) in line.char_indices() {
                if utf16_units >= position.character {
                    return byte_offset + offset_in_line;
                }
                utf16_units += ch.len_utf16() as u32;
            }
            return byte_offset + line.trim_end_matches('\n').len();
        }
        byte_offset += line.len();
    }
    byte_offset
}
