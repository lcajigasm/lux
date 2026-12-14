//! Native completion popup state, live fuzzy filtering, lazy doc resolution,
//! keyboard/typing integration, and undo-safe acceptance (L-02).

use std::thread;

use lux_lsp::Completion;
use lux_lsp::async_lsp::lsp_types::{CompletionItem, Documentation};
use lux_platform::event::{ElementState, KeyEvent};
use lux_platform::{Key, NamedKey, PlatformContext};

use super::auto_complete::{AUTO_MIN_CHARS, is_identifier_char, is_trigger_char, word_prefix_at};
use super::completion_accept::accept_completion;
use super::{LspEvent, actions};
use crate::app::App;

/// Where the current completion popup's candidates originated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompletionSource {
    Lsp,
    BufferWords,
    Settings,
}

/// One visible completion entry after fuzzy filtering against the typed prefix.
#[derive(Debug, Clone)]
pub(crate) struct FilteredItem {
    pub(crate) item_index: usize,
    pub(crate) hits: crate::overlay_list::Hits,
}

/// Active completion popup state (kept well under the 25-field struct cap).
#[derive(Debug, Clone)]
pub(crate) struct CompletionPopupState {
    pub(crate) all_items: Vec<CompletionItem>,
    pub(crate) filtered: Vec<FilteredItem>,
    pub(crate) filter: String,
    pub(crate) selected_index: usize,
    pub(crate) generation: u64,
    pub(crate) is_incomplete: bool,
    pub(crate) source: CompletionSource,
    pub(crate) anchor_char: usize,
    pub(crate) rect: [f32; 4],
    pub(crate) doc_rect: [f32; 4],
    pub(crate) resolved_index: Option<usize>,
    pub(crate) motion: crate::overlay_motion::OverlayMotion,
}

impl CompletionPopupState {
    #[cfg(test)]
    pub(crate) fn showing(items: Vec<CompletionItem>) -> Self {
        Self::new(items, String::new(), 0, false, CompletionSource::Lsp, 0)
    }

    pub(crate) fn new(
        items: Vec<CompletionItem>,
        filter: String,
        generation: u64,
        is_incomplete: bool,
        source: CompletionSource,
        anchor_char: usize,
    ) -> Self {
        let mut popup = Self {
            all_items: items,
            filtered: Vec::new(),
            filter: String::new(),
            selected_index: 0,
            generation,
            is_incomplete,
            source,
            anchor_char,
            rect: [0.0; 4],
            doc_rect: [0.0; 4],
            resolved_index: None,
            motion: crate::overlay_motion::OverlayMotion::open(),
        };
        popup.set_filter(&filter);
        popup
    }

    pub(crate) fn filtered_len(&self) -> usize {
        self.filtered.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.filtered.is_empty()
    }

    /// Re-filters and fuzzy-ranks `all_items` against `filter`, updating match
    /// highlight spans (`hits`) and selecting the top candidate.
    pub(crate) fn set_filter(&mut self, filter: &str) {
        self.filter.clear();
        self.filter.push_str(filter);

        if filter.is_empty() {
            self.filtered = (0..self.all_items.len())
                .map(|item_index| FilteredItem {
                    item_index,
                    hits: Vec::new(),
                })
                .collect();
        } else {
            let indexed: Vec<(usize, &CompletionItem)> =
                self.all_items.iter().enumerate().collect();
            let ranked = lux_search::fuzzy::rank_by(filter, indexed.iter(), |(_, item)| {
                item.filter_text.as_deref().unwrap_or(&item.label)
            });
            self.filtered = ranked
                .into_iter()
                .map(|r| {
                    let &(item_index, item) = r.item;
                    let hits = if item
                        .filter_text
                        .as_deref()
                        .is_none_or(|ft| ft == item.label)
                    {
                        lux_search::fuzzy::char_spans(&item.label, &r.indices)
                    } else {
                        Vec::new()
                    };
                    FilteredItem { item_index, hits }
                })
                .collect();
        }

        self.selected_index = 0;
        self.resolved_index = None;
    }

    pub(crate) fn selected_item(&self) -> Option<(usize, &CompletionItem)> {
        let entry = self.filtered.get(self.selected_index)?;
        let item = self.all_items.get(entry.item_index)?;
        Some((entry.item_index, item))
    }

    /// Extracts plain documentation text for the currently selected item, if any.
    pub(crate) fn selected_documentation(&self) -> Option<String> {
        let (_, item) = self.selected_item()?;
        let doc = item.documentation.as_ref().map(|d| match d {
            Documentation::String(s) => s.as_str(),
            Documentation::MarkupContent(m) => m.value.as_str(),
        });
        doc.map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    }

    /// Stores a lazily resolved `CompletionItem` into `all_items`.
    pub(crate) fn apply_resolved(&mut self, item_index: usize, item: CompletionItem) -> bool {
        if let Some(slot) = self.all_items.get_mut(item_index) {
            *slot = item;
            return true;
        }
        false
    }
}

/// Lazily resolves documentation/detail for the currently selected completion
/// item on a background thread when the active LSP server supports it.
pub(crate) fn maybe_resolve_selected(app: &mut App, ctx: Option<&dyn PlatformContext>) {
    let Some(ctx) = ctx else {
        return;
    };
    let Some(session) = app.ui.lsp.session() else {
        return;
    };
    let request = {
        let Some(popup) = app.ui.lsp.completion_popup.as_mut() else {
            return;
        };
        if popup.source != CompletionSource::Lsp {
            return;
        }
        let Some((item_index, item)) = popup.selected_item() else {
            return;
        };
        if item.documentation.is_some() || popup.resolved_index == Some(item_index) {
            return;
        }
        let generation = popup.generation;
        let cloned = item.clone();
        popup.resolved_index = Some(item_index);
        (generation, item_index, cloned)
    };

    let comp = Completion::new(session);
    if !comp.resolve_supported() {
        return;
    }

    let sender = app.ui.lsp.sender.clone();
    let waker = ctx.background_waker();
    let (generation, item_index, item) = request;
    thread::Builder::new()
        .name("lux-lsp-resolve".into())
        .spawn(move || {
            if let Ok(resolved) = pollster::block_on(comp.resolve(item))
                && sender
                    .send(LspEvent::CompletionItemResolved {
                        generation,
                        item_index,
                        item: Box::new(resolved),
                    })
                    .is_ok()
            {
                waker();
            }
        })
        .ok();
}

/// Handles keys while the completion popup is open.
///
/// Navigation, accept (Tab/Enter, Shift toggles Replace vs Insert), and Escape
/// are consumed here. Typing and Backspace pass through to the editor so text
/// enters the buffer normally, then `on_char_inserted` / `on_backspace` update
/// the popup live.
pub(crate) fn handle_completion_popup_key(
    app: &mut App,
    ctx: Option<&dyn PlatformContext>,
    event: &KeyEvent,
) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }

    let Some(total_val) = app
        .ui
        .lsp
        .completion_popup
        .as_ref()
        .map(CompletionPopupState::filtered_len)
    else {
        return false;
    };

    let visible = completion_visible_rows(app, total_val);

    let navigation_changed = if let Some(popup) = app.ui.lsp.completion_popup.as_mut() {
        let before = popup.selected_index;
        if crate::overlay_list::nudge(&mut popup.selected_index, total_val, visible, &event.key) {
            Some(popup.selected_index != before)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(changed) = navigation_changed {
        if changed {
            maybe_resolve_selected(app, ctx);
        }
        app.scheduler.invalidate_all();
        return true;
    }

    match &event.key {
        Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Tab) => {
            let item = app
                .ui
                .lsp
                .completion_popup
                .as_ref()
                .and_then(|popup| popup.selected_item().map(|(_, item)| item.clone()));
            if let Some(item) = item {
                let mut mode = app.ui.lsp.auto_complete.mode();
                if app.modifiers.shift {
                    mode = mode.toggle();
                }
                accept_completion(app, &item, mode);
                return true;
            }
            dismiss_completion(app);
            false
        }
        Key::Named(NamedKey::Escape) => {
            dismiss_completion(app);
            true
        }
        Key::Named(NamedKey::Backspace) => {
            // Let the editor delete backward; `on_backspace` will re-filter.
            false
        }
        Key::Character(_) if !app.command_modifier() && !app.modifiers.control => {
            // Let the editor insert the character; `on_char_inserted` updates or
            // dismisses the popup immediately after insertion.
            false
        }
        _ => {
            // ArrowLeft/Right, shortcuts, etc. dismiss the popup and fall through.
            dismiss_completion(app);
            false
        }
    }
}

/// Computes the visible row count of the anchored completion popup.
pub(crate) fn completion_visible_rows(app: &App, total: usize) -> usize {
    let metrics = crate::modal::ModalMetrics::from_app(app);
    let win_h = crate::overlay_list::window_height(
        metrics.vp_height,
        metrics.tab_bar_height,
        metrics.status_bar,
    );
    let cap = (win_h * 0.40).max(36.0 * metrics.scale * 4.0);
    crate::overlay_list::anchored_frame(
        0.0,
        0.0,
        400.0 * metrics.scale,
        cap,
        metrics.scale,
        total,
        0,
    )
    .visible
}

pub(crate) fn dismiss_completion(app: &mut App) {
    app.ui.lsp.auto_complete.on_cancel();
    if app.ui.lsp.completion_popup.take().is_some() {
        app.scheduler.invalidate_all();
    }
}

/// Called right after a single character has been inserted into the buffer.
pub(crate) fn on_char_inserted(app: &mut App, ctx: Option<&dyn PlatformContext>, ch: char) {
    let session = app.ui.lsp.session();
    if is_trigger_char(session.as_ref(), ch) {
        actions::request_completion_with_trigger(app, ctx, Some(ch.to_string()), false);
        return;
    }

    if !is_identifier_char(ch) {
        dismiss_completion(app);
        return;
    }

    let cursor_char = app.cursors.primary().head.char;
    let (prefix_start, prefix) = word_prefix_at(&app.buffer, cursor_char);

    let can_filter_locally = app
        .ui
        .lsp
        .completion_popup
        .as_ref()
        .is_some_and(|popup| popup.source == CompletionSource::Lsp && !popup.is_incomplete);

    if can_filter_locally {
        let became_empty = if let Some(popup) = app.ui.lsp.completion_popup.as_mut() {
            popup.set_filter(&prefix);
            popup.is_empty()
        } else {
            true
        };
        if became_empty {
            dismiss_completion(app);
        } else {
            maybe_resolve_selected(app, ctx);
            app.scheduler.invalidate_all();
        }
        return;
    }

    // If an LSP request for this exact word anchor is already in flight, let it
    // land and filter by the latest buffer prefix rather than discarding it.
    if session.is_some() && app.ui.lsp.auto_complete.is_pending_for(prefix_start) {
        return;
    }

    if prefix.chars().count() >= AUTO_MIN_CHARS {
        actions::request_completion_with_trigger(app, ctx, None, false);
    }
}

/// Called right after backward deletion while the completion popup is open.
pub(crate) fn on_backspace(app: &mut App, ctx: Option<&dyn PlatformContext>) {
    let Some(source) = app.ui.lsp.completion_popup.as_ref().map(|p| p.source) else {
        return;
    };
    let cursor_char = app.cursors.primary().head.char;
    let (prefix_start, prefix) = word_prefix_at(&app.buffer, cursor_char);
    let anchor_char = app
        .ui
        .lsp
        .completion_popup
        .as_ref()
        .map(|p| p.anchor_char)
        .unwrap_or(0);

    if cursor_char < anchor_char || (prefix.is_empty() && source == CompletionSource::BufferWords) {
        dismiss_completion(app);
        return;
    }

    if source == CompletionSource::BufferWords {
        actions::request_completion_with_trigger(app, ctx, None, false);
        return;
    }

    let became_empty = if let Some(popup) = app.ui.lsp.completion_popup.as_mut() {
        if prefix_start < popup.anchor_char {
            popup.anchor_char = prefix_start;
        }
        popup.set_filter(&prefix);
        popup.is_empty()
    } else {
        true
    };
    if became_empty {
        dismiss_completion(app);
    } else {
        maybe_resolve_selected(app, ctx);
        app.scheduler.invalidate_all();
    }
}
