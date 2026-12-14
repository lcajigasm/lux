//! Real Language Server Protocol client integration (Goal G16).
//! Powered by `lux-lsp` (`async-lsp`-backed, zero UI thread blocking).

mod actions;
mod auto_complete;
mod document_sync;
#[cfg(test)]
mod real_server_tests;
mod session;
#[cfg(test)]
mod tests;

pub(crate) use actions::{
    find_references, format_document, goto_definition, jump_to_location, request_completion,
    request_hover,
};

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use lux_lsp::async_lsp::lsp_types::{
    CompletionItem, Diagnostic, DiagnosticSeverity, Location, Position, Range, TextEdit, Url,
};
use lux_lsp::{DocumentSync, ServerRegistry, ServerSession};
use lux_platform::event::{ElementState, KeyEvent};
use lux_platform::{Key, NamedKey, PlatformContext};
use lux_syntax::LanguageId;

use crate::app::App;
pub(crate) use document_sync::sync_document_edits;

#[derive(Debug, Clone)]
pub(crate) struct DiagnosticItem {
    pub(crate) range: Range,
    pub(crate) severity: Option<DiagnosticSeverity>,
    pub(crate) message: String,
}

impl From<&Diagnostic> for DiagnosticItem {
    fn from(diagnostic: &Diagnostic) -> Self {
        Self {
            range: diagnostic.range,
            severity: diagnostic.severity,
            message: diagnostic.message.clone(),
        }
    }
}

/// `head` as an LSP position: line, and the column in UTF-16 code units
/// (the spec's default encoding), not graphemes or chars.
pub(crate) fn lsp_position(
    buffer: &lux_core::buffer::Buffer,
    head: lux_core::position::Position,
) -> Position {
    let rope = buffer.rope();
    let char_idx = head.char.min(rope.len_chars());
    let line = rope.char_to_line(char_idx);
    let line_start = rope.line_to_char(line);
    let character = rope.char_to_utf16_cu(char_idx) - rope.char_to_utf16_cu(line_start);
    Position {
        line: line as u32,
        character: character as u32,
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CompletionPopupState {
    pub(crate) items: Vec<CompletionItem>,
    pub(crate) selected_index: usize,
    pub(crate) rect: [f32; 4],
    pub(crate) motion: crate::overlay_motion::OverlayMotion,
}

impl CompletionPopupState {
    pub(crate) fn showing(items: Vec<CompletionItem>) -> Self {
        Self {
            items,
            selected_index: 0,
            rect: [0.0; 4],
            motion: crate::overlay_motion::OverlayMotion::open(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct HoverPopupState {
    pub(crate) text: String,
    pub(crate) rect: [f32; 4],
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ProblemsPanelState {
    pub(crate) visible: bool,
    pub(crate) selected_index: usize,
    pub(crate) rect: [f32; 4],
    pub(crate) focused: bool,
}

pub(crate) enum LspEvent {
    /// The server for `url` is running and the document is open there.
    SessionReady {
        url: Url,
        binding: session::Binding,
    },
    SessionFailed {
        url: Url,
        message: String,
    },
    DiagnosticsUpdated {
        url: Url,
        diagnostics: Vec<DiagnosticItem>,
    },
    CompletionsReady {
        items: Vec<CompletionItem>,
    },
    HoverReady {
        text: Option<String>,
    },
    DefinitionReady {
        locations: Vec<Location>,
    },
    ReferencesReady {
        locations: Vec<Location>,
    },
    FormattingReady {
        edits: Vec<TextEdit>,
    },
}

pub(crate) struct LspState {
    pub(crate) registry: Arc<ServerRegistry>,
    /// Open documents and the servers they are bound to.
    pub(crate) bindings: session::Bindings,
    pub(crate) current_url: Option<Url>,
    pub(crate) diagnostics: Vec<DiagnosticItem>,
    /// Buffer the painted `diagnostics` belong to. `None` is not a buffer.
    pub(crate) diagnostics_for: Option<u64>,
    pub(crate) all_diagnostics: Vec<(Url, Vec<DiagnosticItem>)>,
    pub(crate) completion_popup: Option<CompletionPopupState>,
    /// State for the auto-complete feature (L-02). Tracks prefix, debounce.
    pub(crate) auto_complete: auto_complete::AutoCompleteState,
    pub(crate) hover_popup: Option<HoverPopupState>,
    pub(crate) problems: ProblemsPanelState,
    pub(crate) sender: Sender<LspEvent>,
    pub(crate) receiver: Receiver<LspEvent>,
}

impl Default for LspState {
    fn default() -> Self {
        Self::new()
    }
}

impl LspState {
    pub(crate) fn new() -> Self {
        let (sender, receiver) = channel();
        Self {
            registry: Arc::new(ServerRegistry::new()),
            bindings: session::Bindings::default(),
            current_url: None,
            diagnostics: Vec::new(),
            diagnostics_for: None,
            all_diagnostics: Vec::new(),
            completion_popup: None,
            auto_complete: auto_complete::AutoCompleteState::default(),
            hover_popup: None,
            problems: ProblemsPanelState::default(),
            sender,
            receiver,
        }
    }

    /// The server the active document is bound to, once it is running.
    pub(crate) fn session(&self) -> Option<Arc<ServerSession>> {
        let url = self.current_url.as_ref()?;
        Some(Arc::clone(&self.bindings.get(url)?.session))
    }

    /// The active document's URL as its server knows it (canonical path).
    pub(crate) fn server_url(&self) -> Option<Url> {
        let url = self.current_url.as_ref()?;
        Some(self.bindings.get(url)?.server_url.clone())
    }

    /// The change channel for the active document, once it is open.
    pub(crate) fn sync(&self) -> Option<Arc<DocumentSync>> {
        let url = self.current_url.as_ref()?;
        Some(Arc::clone(&self.bindings.get(url)?.sync))
    }

    #[allow(dead_code)]
    pub(crate) fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Some(DiagnosticSeverity::ERROR))
            .count()
    }

    #[allow(dead_code)]
    pub(crate) fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Some(DiagnosticSeverity::WARNING))
            .count()
    }
}

pub(crate) fn jump_to_next_diagnostic(app: &mut App) -> bool {
    if app.ui.lsp.diagnostics.is_empty() {
        return false;
    }
    let cur_line = app.cursors.primary().head.line as u32;
    let next_diag = app
        .ui
        .lsp
        .diagnostics
        .iter()
        .find(|d| d.range.start.line > cur_line)
        .or_else(|| app.ui.lsp.diagnostics.first())
        .cloned();

    if let Some(d) = next_diag {
        crate::goto::jump_to_line(app, d.range.start.line + 1);
        app.documents.message = Some(format!("Problem: {}", d.message));
        app.scheduler.invalidate_all();
        return true;
    }
    false
}

pub(crate) fn jump_to_prev_diagnostic(app: &mut App) -> bool {
    if app.ui.lsp.diagnostics.is_empty() {
        return false;
    }
    let cur_line = app.cursors.primary().head.line as u32;
    let prev_diag = app
        .ui
        .lsp
        .diagnostics
        .iter()
        .rfind(|d| d.range.start.line < cur_line)
        .or_else(|| app.ui.lsp.diagnostics.last())
        .cloned();

    if let Some(d) = prev_diag {
        crate::goto::jump_to_line(app, d.range.start.line + 1);
        app.documents.message = Some(format!("Problem: {}", d.message));
        app.scheduler.invalidate_all();
        return true;
    }
    false
}

pub(crate) fn lsp_language_for_path(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?;
    let lang = LanguageId::from_extension(ext)?;
    match lang {
        LanguageId::Rust => Some("rust"),
        LanguageId::TypeScript | LanguageId::Tsx | LanguageId::JavaScript => Some("typescript"),
        LanguageId::Python => Some("python"),
        LanguageId::Go => Some("go"),
        LanguageId::C | LanguageId::Cpp => Some("c"),
        _ => None,
    }
}

/// Opens the document in a language server when the file has one.
/// A huge file is not copied into a `String` first: that copy is a
/// second resident image of the file and it sits on the open clock.
pub(crate) fn sync_opened_document(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(path) = app.documents.path.clone() else {
        return;
    };
    if app.buffer.is_huge_file_mode() {
        app.ui.lsp.current_url = None;
        app.ui.lsp.diagnostics.clear();
        return;
    }
    if app.ui.settings.is_settings_path(&path) || lsp_language_for_path(&path).is_some() {
        let text = app.buffer.text();
        sync_document_open(app, ctx, &path, &text);
    } else {
        sync_document_open(app, ctx, &path, "");
    }
}

pub(crate) fn sync_document_open(
    app: &mut App,
    ctx: &dyn PlatformContext,
    path: &Path,
    text: &str,
) {
    if app.ui.settings.is_settings_path(path) {
        crate::settings::SettingsState::validate_buffer(app, path, text);
    }

    let Some(language) = lsp_language_for_path(path) else {
        app.ui.lsp.current_url = None;
        if !app.ui.settings.is_settings_path(path) {
            app.ui.lsp.diagnostics.clear();
        }
        return;
    };

    let Ok(url) = Url::from_file_path(path) else {
        return;
    };
    app.ui.lsp.current_url = Some(url.clone());
    let bindings = &mut app.ui.lsp.bindings;
    if bindings.get(&url).is_some() || !bindings.pending.insert(url.clone()) {
        // Already open there, or its server is still starting.
        return;
    }

    let workspace = app
        .ui
        .sidebar
        .as_ref()
        .and_then(|s| s.workspace_root.clone());
    session::spawn_open(session::OpenRequest {
        registry: Arc::clone(&app.ui.lsp.registry),
        servers: Arc::clone(&app.ui.lsp.bindings.servers),
        sender: app.ui.lsp.sender.clone(),
        wake: ctx.background_waker(),
        language,
        root: session::project_root(workspace.as_deref(), path),
        url,
        text: text.to_string(),
    });
}

/// Sends `didClose` for a document whose last view closed.
pub(crate) fn close_document(app: &mut App, url: &Url) {
    app.ui.lsp.bindings.close(url);
}

pub(crate) fn sync_document_save(app: &mut App, path: &Path) {
    if app.ui.settings.is_settings_path(path) {
        crate::settings::reload_user_settings(app);
    }
    let Ok(url) = Url::from_file_path(path) else {
        return;
    };
    if let Some(binding) = app.ui.lsp.bindings.get(&url) {
        let _ = binding.sync.save(&binding.server_url);
    }
}

pub(crate) fn poll_lsp_events(app: &mut App, ctx: &dyn PlatformContext) {
    let mut needs_redraw = false;

    while let Ok(event) = app.ui.lsp.receiver.try_recv() {
        match event {
            LspEvent::SessionReady { url, binding } => {
                app.ui.lsp.bindings.pending.remove(&url);
                let still_open = app.documents.entries.iter().any(|entry| {
                    entry
                        .path
                        .as_ref()
                        .and_then(|path| Url::from_file_path(path).ok())
                        .as_ref()
                        == Some(&url)
                });
                if !still_open {
                    let _ = binding.sync.close(&binding.server_url);
                    continue;
                }
                app.ui
                    .lsp
                    .bindings
                    .open
                    .insert(url.clone(), binding.clone());
                // Edits typed while the server started were not sent.
                if app.ui.lsp.current_url.as_ref() == Some(&url) {
                    let _ = binding
                        .sync
                        .replace_all(&binding.server_url, app.buffer.text());
                }
                needs_redraw = true;
            }
            LspEvent::SessionFailed { url, message } => {
                app.ui.lsp.bindings.pending.remove(&url);
                app.documents.message = Some(message);
                needs_redraw = true;
            }
            LspEvent::DiagnosticsUpdated { url, diagnostics } => {
                let url = app.ui.lsp.bindings.app_url(&url);
                let owner = app.documents.entries.iter().find_map(|entry| {
                    let entry_url = entry
                        .path
                        .as_ref()
                        .and_then(|path| Url::from_file_path(path).ok())?;
                    (entry_url == url).then_some((entry.buffer_id, entry.tab_id))
                });
                if let Some((buffer_id, tab_id)) = owner {
                    if Some(tab_id) == app.documents.active_tab {
                        crate::app::view_bind::set_buffer_diagnostics(app, diagnostics.clone());
                        needs_redraw = true;
                    } else {
                        crate::app::view_bind::remember_diagnostics(
                            app,
                            buffer_id,
                            diagnostics.clone(),
                        );
                    }
                    if let Some(slot) = app
                        .ui
                        .lsp
                        .all_diagnostics
                        .iter_mut()
                        .find(|(candidate, _)| candidate == &url)
                    {
                        slot.1 = diagnostics;
                    } else {
                        app.ui.lsp.all_diagnostics.push((url, diagnostics));
                    }
                } else {
                    app.ui
                        .lsp
                        .all_diagnostics
                        .retain(|(candidate, _)| candidate != &url);
                }
            }
            LspEvent::CompletionsReady { items } => {
                if !items.is_empty() {
                    app.ui.lsp.completion_popup = Some(CompletionPopupState::showing(items));
                    needs_redraw = true;
                }
            }
            LspEvent::HoverReady { text } => {
                if let Some(t) = text {
                    app.ui.lsp.hover_popup = Some(HoverPopupState {
                        text: t,
                        rect: [0.0; 4],
                    });
                    needs_redraw = true;
                } else {
                    app.ui.lsp.hover_popup = None;
                }
            }
            LspEvent::DefinitionReady { locations } => {
                if let Some(loc) = locations.first()
                    && let Ok(target_path) = app.ui.lsp.bindings.app_url(&loc.uri).to_file_path()
                {
                    actions::jump_to_location(
                        app,
                        Some(ctx),
                        &target_path,
                        loc.range.start.line as usize,
                    );
                    needs_redraw = true;
                }
            }
            LspEvent::ReferencesReady { locations } => {
                if let Some(loc) = locations.first()
                    && let Ok(target_path) = app.ui.lsp.bindings.app_url(&loc.uri).to_file_path()
                {
                    actions::preview_location(
                        app,
                        &target_path,
                        loc.range.start.line as usize,
                        loc.range.start.character as usize,
                    );
                    needs_redraw = true;
                }
            }
            LspEvent::FormattingReady { edits } => {
                actions::apply_lsp_edits(app, &edits);
                needs_redraw = true;
            }
        }
    }

    if needs_redraw {
        app.scheduler.invalidate_all();
        if let Some(gpu) = &app.gpu_window {
            gpu.window.request_redraw();
        }
    }
}

pub(crate) fn handle_completion_popup_key(app: &mut App, event: &KeyEvent) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }

    let total = app
        .ui
        .lsp
        .completion_popup
        .as_ref()
        .map(|popup| popup.items.len());

    // Compute metrics before taking the mutable borrow.
    let total_val = total.unwrap_or(0);
    let metrics = crate::modal::ModalMetrics::from_app(app);
    let visible = crate::overlay_list::visible_rows(
        metrics.vp_height,
        metrics.tab_bar_height,
        metrics.status_bar,
        metrics.scale,
        total_val,
    );

    if let Some(popup) = app.ui.lsp.completion_popup.as_mut() {
        if let Key::Character(text) = &event.key
            && total.is_some_and(|t| t > 0)
            && let Some(ch) = text.chars().next()
        {
            app.ui.lsp.auto_complete.prefix_mut().push(ch);
            app.ui.lsp.auto_complete.request_pending = true;
            return true;
        }

        match &event.key {
            key if crate::overlay_list::nudge(
                &mut popup.selected_index,
                total_val,
                visible,
                key,
            ) =>
            {
                app.scheduler.invalidate_all();
                return true;
            }
            Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Tab) => {
                if let Some(item) = popup.items.get(popup.selected_index).cloned() {
                    let (insert_text, fmt) = app.ui.lsp.auto_complete.on_accept(&item);
                    let prefix_len = app.ui.lsp.auto_complete.prefix().chars().count();
                    let prefix_start = app.ui.lsp.auto_complete.prefix_start();
                    app.ui.lsp.auto_complete.on_cancel();
                    if fmt == lux_lsp::async_lsp::lsp_types::InsertTextFormat::SNIPPET {
                        let (_edit, session) =
                            lux_core::snippets::insert(&mut app.buffer, prefix_start, &insert_text);
                        app.snippet_session = Some(session);
                    } else {
                        let delete =
                            lux_core::edit::Edit::delete(&app.buffer, prefix_start, prefix_len);
                        delete.apply(&mut app.buffer);
                        let insert = lux_core::edit::Edit::insert(prefix_start, &insert_text);
                        insert.apply(&mut app.buffer);
                    }
                    app.scheduler.invalidate_all();
                    return true;
                }
            }
            Key::Named(NamedKey::Escape) => {
                app.ui.lsp.auto_complete.on_cancel();
                app.ui.lsp.completion_popup = None;
                app.scheduler.invalidate_all();
                return true;
            }
            _ => {}
        }
    }
    false
}
pub(crate) fn handle_lsp_key(app: &mut App, ctx: &dyn PlatformContext, event: &KeyEvent) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }
    if handle_completion_popup_key(app, event) {
        return true;
    }

    // Hover popup dismissal
    if app.ui.lsp.hover_popup.is_some() && matches!(&event.key, Key::Named(NamedKey::Escape)) {
        app.ui.lsp.hover_popup = None;
        app.scheduler.invalidate_all();
        return true;
    }

    // 3. LSP shortcuts
    match &event.key {
        Key::Named(NamedKey::F(12)) => {
            if app.modifiers.shift {
                actions::find_references(app, ctx);
            } else {
                actions::goto_definition(app, ctx);
            }
            true
        }
        Key::Named(NamedKey::Space) if app.modifiers.control => {
            actions::request_completion(app, ctx);
            true
        }
        Key::Named(NamedKey::F(8)) => {
            if app.modifiers.shift {
                jump_to_prev_diagnostic(app);
            } else {
                jump_to_next_diagnostic(app);
            }
            app.ui.lsp.problems.visible = true;
            app.scheduler.invalidate_all();
            true
        }
        _ => false,
    }
}
