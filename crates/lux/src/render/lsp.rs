//! Rendering for Language Server Protocol UI (Goal G16).
//! Diagnostics squiggles, autocompletion popup, hover tooltips, and problems panel.

use lux_lsp::async_lsp::lsp_types::CompletionItemKind;
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::lsp::{CompletionPopupState, HoverPopupState};
use crate::render::paint::active_theme;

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
    viewport_width: f32,
    viewport_height: f32,
    editor_top: f32,
    line_height: f32,
    scale_factor: f32,
    cursor_x: f32,
    cursor_y: f32,
    window_height: f32,
) {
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
            cursor_y,
            line_height,
            sidebar_width + viewport_width,
            viewport_width,
            editor_top,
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
            [
                sidebar_width + viewport_width,
                editor_top,
                editor_top + viewport_height,
            ],
            scale_factor,
        );
    }

    if lsp.hover_popup.is_none()
        && lsp.completion_popup.is_none()
        && editor_top <= cursor_y
        && cursor_y < editor_top + viewport_height
        && let Some(text) = &lsp.annotations.signature
    {
        let y = if cursor_y - editor_top >= 36.0 * scale_factor {
            cursor_y - 36.0 * scale_factor
        } else {
            cursor_y + line_height
        };
        let mut popup = HoverPopupState {
            text: text.clone(),
            rect: [0.0; 4],
        };
        render_hover_popup(
            &mut popup,
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            cursor_x,
            y,
            [
                sidebar_width + viewport_width,
                editor_top,
                editor_top + viewport_height,
            ],
            scale_factor,
        );
    }

    // 4. Problems panel
    if lsp.problems.visible {
        problems::render_problems_panel(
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
fn render_completion_popup(
    popup: &mut CompletionPopupState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    cursor_x: f32,
    cursor_y: f32,
    line_height: f32,
    window_right: f32,
    viewport_width: f32,
    editor_top: f32,
    window_height: f32,
    scale_factor: f32,
) {
    if popup.filtered.is_empty() {
        popup.rect = [0.0; 4];
        popup.doc_rect = [0.0; 4];
        return;
    }
    let now = std::time::Instant::now();
    let reduced = crate::overlay_motion::reduced_motion();
    let items: Vec<super::overlay_list::OverlayItem<'_>> = popup
        .filtered
        .iter()
        .filter_map(|entry| {
            let item = popup.all_items.get(entry.item_index)?;
            Some(super::overlay_list::OverlayItem {
                title: item.label.as_str(),
                hits: entry.hits.clone(),
                badge: None,
                detail: item.detail.as_deref().filter(|text| !text.is_empty()),
                icon: Some(completion_icon(item.kind)),
                swatches: None,
                ..Default::default()
            })
        })
        .collect();
    let Some(frame) = placement::completion(
        [cursor_x, cursor_y, line_height],
        [viewport_width, window_right, editor_top, window_height],
        scale_factor,
        items.len(),
        popup.selected_index,
    ) else {
        popup.rect = [0.0; 4];
        popup.doc_rect = [0.0; 4];
        return;
    };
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

    if let Some(doc) = popup.selected_documentation() {
        popup.doc_rect = render_completion_doc_card(
            &doc,
            popup.rect,
            window_right,
            window_height,
            scale_factor,
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
        );
    } else {
        popup.doc_rect = [0.0; 4];
    }
}

#[allow(clippy::too_many_arguments)]
fn render_completion_doc_card(
    doc: &str,
    popup_rect: [f32; 4],
    window_right: f32,
    window_height: f32,
    scale_factor: f32,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
) -> [f32; 4] {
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
    let font_size = 11.5 * scale_factor;
    let line_h = 16.0 * scale_factor;
    let pad_x = 10.0 * scale_factor;
    let pad_y = 8.0 * scale_factor;
    let lines: Vec<&str> = doc
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .take(6)
        .collect();
    if lines.is_empty() {
        return [0.0; 4];
    }
    let max_line_w = lines
        .iter()
        .map(|l| ui.measure(l, font_size))
        .fold(0.0f32, f32::max);
    let doc_w = (max_line_w + 2.0 * pad_x).clamp(180.0 * scale_factor, 360.0 * scale_factor);
    let doc_h = lines.len() as f32 * line_h + 2.0 * pad_y;
    let Some(rect) = placement::documentation(
        popup_rect,
        [doc_w, doc_h],
        [window_right, window_height],
        scale_factor,
    ) else {
        return [0.0; 4];
    };
    let [doc_x, doc_y, _, _] = rect;

    super::ui_primitives::push_elevated_menu(
        quad_instances,
        rect,
        8.0 * scale_factor,
        &theme,
        scale_factor,
        scale_factor.max(1.0),
    );
    let text_w = (doc_w - 2.0 * pad_x).max(0.0);
    for (idx, line) in lines.iter().enumerate() {
        let row_y = doc_y + pad_y + idx as f32 * line_h;
        let start = ui.glyphs.len();
        ui.draw_in_band(line, font_size, doc_x + pad_x, row_y, line_h, fg);
        super::clip::clip_glyphs(ui.glyphs, start, [doc_x + pad_x, row_y, text_w, line_h]);
    }
    rect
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
    [window_right, top, bottom]: [f32; 3],
    scale_factor: f32,
) {
    if window_right < 96.0 * scale_factor || bottom - top < 38.0 * scale_factor {
        hover.rect = [0.0; 4];
        return;
    }
    let anchor_y = anchor_y.clamp(
        top + 4.0 * scale_factor,
        (bottom - 34.0 * scale_factor).max(top + 4.0 * scale_factor),
    );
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
    let pad_x = 12.0 * scale_factor;
    let max_w = (window_right - 16.0 * scale_factor)
        .min(460.0 * scale_factor)
        .max(80.0 * scale_factor);
    let box_w = (text_w + 2.0 * pad_x).min(max_w);
    let box_h = 30.0 * scale_factor;
    let box_x = anchor_x
        .min((window_right - box_w - 8.0 * scale_factor).max(8.0 * scale_factor))
        .max(8.0 * scale_factor);
    hover.rect = [box_x, anchor_y, box_w, box_h];

    super::ui_primitives::push_elevated_menu(
        quad_instances,
        hover.rect,
        8.0 * scale_factor,
        &theme,
        scale_factor,
        scale_factor.max(1.0),
    );
    let start = ui.glyphs.len();
    ui.draw_in_band(first_line, font_size, box_x + pad_x, anchor_y, box_h, fg);
    super::clip::clip_glyphs(
        ui.glyphs,
        start,
        [
            box_x + pad_x,
            anchor_y,
            (box_w - 2.0 * pad_x).max(0.0),
            box_h,
        ],
    );
}

mod placement;
mod problems;
