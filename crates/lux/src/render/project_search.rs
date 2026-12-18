//! Render pass for the project search & replace floating overlay.

use crate::project_search::{ProjectSearchState, SearchField};
use crate::render::icons::{Icon, file_icon};
use crate::render::paint::color;
use crate::render::ui_primitives::{UiPainter, push_bordered_rect, push_elevated_menu};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::{EditorView, Theme};
use swash::FontRef;
use swash::scale::ScaleContext;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_project_search(
    state: &ProjectSearchState,
    window_width: f32,
    tab_bar_height: f32,
    scale_factor: f32,
    stroke: f32,
    _font_size: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &Theme,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    let modal_width = (640.0 * scale_factor).min(window_width - 32.0 * scale_factor);
    let modal_x = (window_width - modal_width) * 0.5;
    let modal_y = tab_bar_height + 4.0 * scale_factor;

    let row_h = 28.0 * scale_factor;
    let input_h = 30.0 * scale_factor;
    let gap = 6.0 * scale_factor;
    let fields = if state.is_replace { 3 } else { 2 };
    let header_h = 12.0 * scale_factor + fields as f32 * (input_h + gap) + 4.0 * scale_factor;
    let max_visible_rows = 10;
    let list_h = (state.matches.len().min(max_visible_rows) as f32) * row_h;
    let hint = if state.drafts.is_some() {
        Some("↑ ↓ switch lines · Enter to review edits · Esc to discard")
    } else if state.excerpts_enabled
        && !state.is_replace
        && state.stream.is_none()
        && !state.matches.is_empty()
    {
        Some("F2 to edit matching lines")
    } else if state.is_replace && state.preview.is_some() {
        Some("Review changes · Enter to apply · Esc to cancel")
    } else {
        state.status_message.as_deref()
    };
    let modal_h =
        header_h + list_h + 10.0 * scale_factor + if hint.is_some() { row_h } else { 0.0 };

    push_elevated_menu(
        quad_instances,
        [modal_x, modal_y, modal_width, modal_h],
        12.0 * scale_factor,
        theme,
        scale_factor,
        stroke,
    );

    let card_bg = super::panel::card_fill(theme);
    let field_bg = super::panel::field_fill(theme);
    let border = color(theme.chrome.border);
    let accent = color(theme.accent);
    let fg = super::panel::label_ink(theme, field_bg);
    let muted = super::panel::hint_ink(theme, field_bg);
    let input_font = 12.5 * scale_factor;

    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let input_x = modal_x + 12.0 * scale_factor;
    let input_w = modal_width - 24.0 * scale_factor;

    let mut paint_input =
        |y: f32, icon: Icon, label: &str, value: &str, placeholder: &str, focused: bool| {
            let edge = if focused { accent } else { border };
            push_bordered_rect(
                quad_instances,
                [input_x, y, input_w, input_h],
                6.0 * scale_factor,
                field_bg,
                edge,
                stroke,
            );
            let icon_size = 13.0 * scale_factor;
            ui.icon(
                icon,
                input_x + 8.0 * scale_factor,
                y + (input_h - icon_size) * 0.5,
                icon_size,
                if focused { accent } else { muted },
            );
            let text_x = input_x + 8.0 * scale_factor + icon_size + 7.0 * scale_factor;
            let text = if value.is_empty() {
                format!("{label}: {placeholder}")
            } else {
                format!("{label}: {value}")
            };
            let ink = if value.is_empty() { muted } else { fg };
            let text_w = (input_x + input_w - text_x - 8.0 * scale_factor).max(0.0);
            let mut offset = 0.0;
            let mut caret = None;
            if focused && state.drafts.is_some() {
                let field = &state.replace_query;
                let mut measure = |n| {
                    let prefix = value.chars().take(n).collect::<String>();
                    ui.measure(&format!("{label}: {prefix}"), input_font)
                };
                let head = measure(field.caret());
                offset = (head + stroke * 3.0 - text_w).max(0.0);
                caret = Some(head - offset);
                let (lo, hi) = field.selection();
                if lo != hi {
                    let left = (measure(lo) - offset).max(0.0);
                    let right = (measure(hi) - offset).min(text_w);
                    if right > left {
                        let mut highlight = accent;
                        highlight[3] = 0.32;
                        quad_instances.push(QuadInstance::solid(
                            [
                                text_x + left,
                                y + 4.0 * scale_factor,
                                right - left,
                                input_h - 8.0 * scale_factor,
                            ],
                            highlight,
                        ));
                    }
                }
            }
            let start = ui.glyphs.len();
            let w = ui.draw_in_band(&text, input_font, text_x - offset, y, input_h, ink);
            super::clip::clip_glyphs(ui.glyphs, start, [text_x, y, text_w, input_h]);
            if focused {
                let caret_x = (text_x + caret.unwrap_or(w) + stroke)
                    .min(input_x + input_w - 6.0 * scale_factor);
                quad_instances.push(QuadInstance::solid(
                    [
                        caret_x,
                        y + 5.0 * scale_factor,
                        2.0 * stroke,
                        input_h - 10.0 * scale_factor,
                    ],
                    accent,
                ));
            }
        };

    let y0 = modal_y + 12.0 * scale_factor;
    paint_input(
        y0,
        Icon::Search,
        "Find",
        &state.find_query,
        "Search in files…",
        state.focused_field == SearchField::Find,
    );
    let y1 = y0 + input_h + gap;
    paint_input(
        y1,
        Icon::Folder,
        "Where",
        &state.where_query,
        "./src, *.rs, -*.test.rs",
        state.focused_field == SearchField::Where,
    );
    if state.is_replace {
        let y2 = y1 + input_h + gap;
        paint_input(
            y2,
            Icon::Replace,
            if state.drafts.is_some() {
                "Line"
            } else {
                "Replace"
            },
            &state.replace_query,
            if state.drafts.is_some() {
                "Empty line"
            } else {
                "Enter to preview, then Enter to apply"
            },
            state.focused_field == SearchField::Replace,
        );
    }

    if !state.matches.is_empty() {
        quad_instances.push(QuadInstance::solid(
            [
                modal_x + stroke,
                modal_y + header_h - 4.0 * scale_factor,
                modal_width - 2.0 * stroke,
                stroke,
            ],
            [border[0], border[1], border[2], 0.65],
        ));
    }

    let list_y = modal_y + header_h;
    let item_font = 12.0 * scale_factor;
    let sel_fill = color(theme.chrome.panel_row);
    let list_fg = super::panel::label_ink(theme, card_bg);
    let list_muted = super::panel::hint_ink(theme, card_bg);

    if let Some(label) = hint {
        let start = ui.glyphs.len();
        ui.draw_in_band(
            label.lines().next().unwrap_or_default(),
            item_font,
            input_x,
            list_y + list_h,
            row_h,
            list_fg,
        );
        super::clip::clip_glyphs(ui.glyphs, start, [input_x, list_y + list_h, input_w, row_h]);
    }
    let start_idx = state
        .selected_index
        .saturating_sub(max_visible_rows.saturating_sub(1));
    let end_idx = (start_idx + max_visible_rows).min(state.matches.len());

    for (row_offset, match_idx) in (start_idx..end_idx).enumerate() {
        let is_selected = match_idx == state.selected_index;
        let y = list_y + row_offset as f32 * row_h;
        if is_selected {
            quad_instances.push(QuadInstance::rounded(
                [
                    input_x - 4.0 * scale_factor,
                    y + 1.0 * scale_factor,
                    input_w + 8.0 * scale_factor,
                    row_h - 2.0 * scale_factor,
                ],
                sel_fill,
                5.0 * scale_factor,
            ));
        }

        let matched = &state.matches[match_idx];
        let file_name = matched
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        let (ic, ic_color) = file_icon(file_name, theme);
        let icon_size = 13.0 * scale_factor;
        ui.icon(
            ic,
            input_x + 4.0 * scale_factor,
            y + (row_h - icon_size) * 0.5,
            icon_size,
            ic_color,
        );

        let row_label = match state
            .preview
            .as_ref()
            .and_then(|p| p.hunks().get(match_idx))
        {
            Some(h) => format!(
                "{}:{}: {} → {}",
                file_name,
                matched.line_number,
                h.before.trim_end_matches(['\r', '\n']),
                h.after.trim_end_matches(['\r', '\n'])
            ),
            None if state
                .drafts
                .as_ref()
                .is_some_and(|d| d.contains_key(&match_idx)) =>
            {
                format!(
                    "{}:{}: {} → {}",
                    file_name,
                    matched.line_number,
                    matched.line.trim_end(),
                    state.drafts.as_ref().unwrap()[&match_idx]
                )
            }
            None => format!(
                "{}:{}: {}",
                file_name,
                matched.line_number,
                matched.line.trim()
            ),
        };
        let ink = if is_selected {
            super::panel::label_ink(theme, sel_fill)
        } else {
            list_muted
        };
        let text_x = input_x + 4.0 * scale_factor + icon_size + 6.0 * scale_factor;
        let start = ui.glyphs.len();
        ui.draw_in_band(
            &row_label,
            item_font,
            text_x,
            y,
            row_h,
            if is_selected { ink } else { list_fg },
        );
        super::clip::clip_glyphs(
            ui.glyphs,
            start,
            [text_x, y, (input_x + input_w - text_x).max(0.0), row_h],
        );
    }
}
