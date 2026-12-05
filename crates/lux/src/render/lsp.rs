//! Rendering for Language Server Protocol UI (Goal G16).
//! Diagnostics squiggles, autocompletion popup, hover tooltips, and problems panel.

use lux_lsp::async_lsp::lsp_types::{CompletionItemKind, DiagnosticSeverity, Url};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::lsp::{CompletionPopupState, DiagnosticItem, HoverPopupState, ProblemsPanelState};
use crate::render::paint::{active_theme, color};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_lsp(
    lsp: &mut crate::lsp::LspState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    sidebar_width: f32,
    text_left: f32,
    viewport_width: f32,
    viewport_height: f32,
    editor_top: f32,
    line_height: f32,
    scroll_x: f32,
    scroll_y: f32,
    scale_factor: f32,
    cursor_x: f32,
    cursor_y: f32,
    window_height: f32,
) {
    // 1. Diagnostics squiggles
    render_diagnostics_squiggles(
        &lsp.diagnostics,
        text_left,
        editor_top,
        line_height,
        scroll_x,
        scroll_y,
        scale_factor,
        viewport_height,
        quad_instances,
    );

    // 2. Completion popup
    if let Some(popup) = &mut lsp.completion_popup {
        render_completion_popup(
            popup,
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            cursor_x,
            cursor_y + line_height,
            viewport_width,
            window_height,
            scale_factor,
        );
    }

    // 3. Hover tooltip
    if let Some(hover) = &mut lsp.hover_popup {
        render_hover_popup(
            hover,
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            cursor_x,
            (cursor_y - 40.0 * scale_factor).max(editor_top + 4.0),
            scale_factor,
        );
    }

    // 4. Problems panel
    if lsp.problems.visible {
        render_problems_panel(
            &mut lsp.problems,
            &lsp.all_diagnostics,
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            sidebar_width,
            viewport_width,
            editor_top + viewport_height - 160.0 * scale_factor,
            160.0 * scale_factor,
            scale_factor,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_diagnostics_squiggles(
    diagnostics: &[DiagnosticItem],
    text_left: f32,
    editor_top: f32,
    line_height: f32,
    scroll_x: f32,
    scroll_y: f32,
    scale_factor: f32,
    viewport_height: f32,
    quad_instances: &mut Vec<QuadInstance>,
) {
    let char_w = 8.5 * scale_factor;
    for diag in diagnostics {
        let line = diag.range.start.line as usize;
        let y =
            editor_top + line as f32 * line_height - scroll_y + line_height - 2.0 * scale_factor;
        if y < editor_top || y > editor_top + viewport_height {
            continue;
        }

        let start_col = diag.range.start.character as f32;
        let end_col = (diag.range.end.character as f32).max(start_col + 1.0);
        let x_start = text_left + start_col * char_w - scroll_x;
        let x_end = text_left + end_col * char_w - scroll_x;
        let width = (x_end - x_start).max(char_w);

        let color = match diag.severity {
            Some(DiagnosticSeverity::ERROR) | None => [0.95, 0.25, 0.25, 0.95],
            Some(DiagnosticSeverity::WARNING) => [0.90, 0.68, 0.15, 0.95],
            Some(DiagnosticSeverity::INFORMATION) => [0.25, 0.65, 0.95, 0.95],
            Some(DiagnosticSeverity::HINT) => [0.55, 0.58, 0.65, 0.90],
            _ => [0.85, 0.35, 0.35, 0.95],
        };

        quad_instances.push(QuadInstance::solid(
            [x_start, y, width, 2.0 * scale_factor],
            color,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn render_completion_popup(
    popup: &mut CompletionPopupState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    anchor_x: f32,
    anchor_y: f32,
    viewport_width: f32,
    window_height: f32,
    scale_factor: f32,
) {
    let now = std::time::Instant::now();
    let reduced = crate::overlay_motion::reduced_motion();
    let labels: Vec<&str> = popup.items.iter().map(|item| item.label.as_str()).collect();
    let details: Vec<Option<&str>> = popup
        .items
        .iter()
        .map(|item| item.detail.as_deref().filter(|text| !text.is_empty()))
        .collect();
    let items: Vec<super::overlay_list::OverlayItem<'_>> = labels
        .iter()
        .zip(popup.items.iter())
        .zip(details.iter())
        .map(|((title, item), detail)| super::overlay_list::OverlayItem {
            title,
            // The popup has no query of its own to light.
            hits: Vec::new(),
            badge: None,
            detail: *detail,
            icon: Some(completion_icon(item.kind)),
            swatches: None,
            ..Default::default()
        })
        .collect();
    let cap = (window_height * 0.40).max(36.0 * scale_factor * 4.0);
    let frame = crate::overlay_list::anchored_frame(
        anchor_x,
        anchor_y,
        (viewport_width * 0.46).clamp(320.0 * scale_factor, 560.0 * scale_factor),
        cap,
        scale_factor,
        items.len(),
        popup.selected_index,
    );
    popup.rect = [frame.left, frame.top, frame.width, frame.height];
    let theme = active_theme();
    super::overlay_list::paint_overlay(
        &frame,
        "",
        "",
        &items,
        popup.selected_index,
        popup.motion.row(popup.selected_index, now, reduced),
        popup.motion.open_offset(now, reduced, -6.0 * scale_factor),
        scale_factor,
        scale_factor,
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        &theme,
        quad_instances,
        glyph_instances,
    );
    crate::overlay_motion::note_if_animating(&popup.motion, now);
}

fn completion_icon(kind: Option<CompletionItemKind>) -> super::icons::Icon {
    use super::icons::Icon;
    match kind {
        Some(CompletionItemKind::FUNCTION)
        | Some(CompletionItemKind::METHOD)
        | Some(CompletionItemKind::CONSTRUCTOR) => Icon::Symbol,
        Some(CompletionItemKind::CLASS) | Some(CompletionItemKind::INTERFACE) => Icon::SymbolClass,
        Some(CompletionItemKind::STRUCT) | Some(CompletionItemKind::ENUM) => Icon::SymbolStruct,
        Some(CompletionItemKind::MODULE) => Icon::Code,
        Some(CompletionItemKind::FILE) => Icon::File,
        Some(CompletionItemKind::FOLDER) => Icon::Folder,
        Some(CompletionItemKind::SNIPPET) => Icon::Snippet,
        Some(CompletionItemKind::VARIABLE) | Some(CompletionItemKind::CONSTANT) => {
            Icon::SymbolVariable
        }
        Some(CompletionItemKind::FIELD) | Some(CompletionItemKind::PROPERTY) => {
            Icon::SymbolProperty
        }
        Some(CompletionItemKind::KEYWORD) => Icon::SymbolKeyword,
        _ => Icon::Command,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_hover_popup(
    hover: &mut HoverPopupState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    anchor_x: f32,
    anchor_y: f32,
    scale_factor: f32,
) {
    let theme = active_theme();
    let card_fill = super::panel::card_fill(&theme);
    let fg = super::panel::label_ink(&theme, card_fill);
    let mut ui = super::ui_primitives::UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let font_size = 12.0 * scale_factor;
    let first_line = hover.text.lines().next().unwrap_or("Documentation");
    let text_w = ui.measure(first_line, font_size);
    let box_w = (text_w + 24.0 * scale_factor).min(460.0 * scale_factor);
    let box_h = 30.0 * scale_factor;
    hover.rect = [anchor_x, anchor_y, box_w, box_h];

    super::ui_primitives::push_elevated_menu(
        quad_instances,
        hover.rect,
        7.0 * scale_factor,
        &theme,
        scale_factor,
        scale_factor.max(1.0),
    );
    ui.draw_in_band(
        first_line,
        font_size,
        anchor_x + 12.0 * scale_factor,
        anchor_y,
        box_h,
        fg,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_problems_panel(
    problems: &mut ProblemsPanelState,
    all_diagnostics: &[(Url, Vec<DiagnosticItem>)],
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    panel_x: f32,
    panel_w: f32,
    panel_y: f32,
    panel_h: f32,
    scale_factor: f32,
) {
    problems.rect = [panel_x, panel_y, panel_w, panel_h];
    let theme = active_theme();
    let panel_bg = color(theme.chrome.panel);
    let border = color(theme.chrome.border);
    let sem = super::ui_primitives::semantic_colors(&theme);

    quad_instances.push(QuadInstance::solid(
        [panel_x, panel_y, panel_w, panel_h],
        panel_bg,
    ));
    let stroke_color = if problems.focused {
        color(theme.accent)
    } else {
        border
    };
    quad_instances.push(QuadInstance::solid(
        [panel_x, panel_y, panel_w, scale_factor.max(1.0)],
        stroke_color,
    ));

    let header_h = 28.0 * scale_factor;
    quad_instances.push(QuadInstance::solid(
        [panel_x, panel_y + header_h, panel_w, scale_factor.max(1.0)],
        border,
    ));

    let mut ui = super::ui_primitives::UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let fg = super::panel::label_ink(&theme, panel_bg);
    let icon_size = 14.0 * scale_factor;
    ui.icon(
        super::icons::Icon::Warning,
        panel_x + 12.0 * scale_factor,
        panel_y + (header_h - icon_size) * 0.5,
        icon_size,
        sem.warning,
    );
    ui.draw_in_band(
        "Problems",
        12.0 * scale_factor,
        panel_x + 12.0 * scale_factor + icon_size + 6.0 * scale_factor,
        panel_y,
        header_h,
        fg,
    );

    let mut row_idx = 0;
    let row_h = 22.0 * scale_factor;
    let list_top = panel_y + header_h + 4.0 * scale_factor;
    let row_font = 12.0 * scale_factor;

    for (url, diags) in all_diagnostics {
        let file_name = url.path().split('/').next_back().unwrap_or("file");
        for d in diags {
            if row_idx >= 6 {
                break;
            }
            let row_y = list_top + row_idx as f32 * row_h;
            let (sev_icon, sev_color) = match d.severity {
                Some(DiagnosticSeverity::ERROR) | None => (super::icons::Icon::Error, sem.danger),
                Some(DiagnosticSeverity::WARNING) => (super::icons::Icon::Warning, sem.warning),
                _ => (super::icons::Icon::Info, sem.info),
            };
            ui.icon(
                sev_icon,
                panel_x + 14.0 * scale_factor,
                row_y + (row_h - icon_size) * 0.5,
                icon_size,
                sev_color,
            );
            let label = format!(
                "{} [{}:{}]: {}",
                file_name,
                d.range.start.line + 1,
                d.range.start.character + 1,
                d.message
            );
            ui.draw_in_band(
                &label,
                row_font,
                panel_x + 14.0 * scale_factor + icon_size + 6.0 * scale_factor,
                row_y,
                row_h,
                fg,
            );
            row_idx += 1;
        }
    }
}
