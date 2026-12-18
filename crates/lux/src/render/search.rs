//! The docked find bar and the find-match highlights in the text.
//!
//! Uses the UI sans-serif font, Codicon toggle/action icons, rounded bordered
//! input fields, and theme-consistent contrast.

use swash::FontRef;
use swash::scale::ScaleContext;

use super::clip::{clip_glyphs, clip_rect};
use super::icons::Icon;
use super::paint::color;
use super::panel::{distinct_fill, hint_ink, label_ink};
use super::text::{selection_quad, text_bounds};
use super::ui_primitives::{UiPainter, push_bordered_rect};
use crate::search::geometry::{self, TEXT_INSET};
use crate::search::{SearchBarState, SearchField};
use lux_core::buffer::Buffer;
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::{EditorView, EditorViewFrame, Viewport};

const BAR_FONT_PT: f32 = 12.0;

/// Fill of a find match: the accent at 30% alpha.
pub(crate) fn match_fill(theme: &lux_ui::Theme) -> [f32; 4] {
    let accent = color(theme.accent);
    [accent[0], accent[1], accent[2], 0.30]
}

/// Where the text of the editor sits, as `render_text_lines` uses it.
pub(crate) struct TextOrigin<'a> {
    pub viewport: &'a Viewport,
    pub editor_top: f32,
    pub sidebar_width: f32,
    pub text_left: f32,
    pub line_height: f32,
}

/// Window rectangles of every match on the visible lines.
pub(crate) fn match_quads(
    search: &SearchBarState,
    buffer: &Buffer,
    frame: &EditorViewFrame,
    origin: &TextOrigin<'_>,
) -> Vec<(usize, [f32; 4])> {
    let (Some(first), Some(last)) = (frame.lines.first(), frame.lines.last()) else {
        return Vec::new();
    };
    let matches = search.search_bar.matches();
    let start = matches.partition_point(|m| m.ordered().1.line < first.index);
    let mut out = Vec::new();
    for (index, m) in matches.iter().enumerate().skip(start) {
        let (from, to) = m.ordered();
        if from.line > last.index {
            break;
        }
        for rect in frame.range_rects(buffer, from, to, origin.line_height) {
            let quad = selection_quad(
                &rect,
                origin.viewport,
                origin.editor_top,
                origin.text_left,
                origin.line_height,
            );
            out.push((index, quad));
        }
    }
    out
}

pub(crate) fn render_search_matches(
    search: &SearchBarState,
    buffer: &Buffer,
    frame: &EditorViewFrame,
    origin: &TextOrigin<'_>,
    stroke: f32,
    theme: &lux_ui::Theme,
    quads: &mut Vec<QuadInstance>,
) {
    let bounds = text_bounds(
        origin.viewport,
        origin.editor_top,
        origin.sidebar_width,
        origin.text_left,
    );
    let fill = match_fill(theme);
    let outline = color(theme.accent);
    let current = search.search_bar.current_index();
    let mut push = |rect: [f32; 4], ink: [f32; 4]| {
        if let Some(rect) = clip_rect(rect, bounds) {
            quads.push(QuadInstance::solid(rect, ink));
        }
    };
    for (index, [x, y, w, h]) in match_quads(search, buffer, frame, origin) {
        push([x, y, w, h], fill);
        if current == Some(index) {
            push([x, y, w, stroke], outline);
            push([x, y + h - stroke, w, stroke], outline);
            push([x, y, stroke, h], outline);
            push([x + w - stroke, y, stroke, h], outline);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_search_bar(
    search: &mut SearchBarState,
    locale: lux_ui::Locale,
    bar: [f32; 4],
    scale_factor: f32,
    stroke: f32,
    _font_size: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    quads: &mut Vec<QuadInstance>,
    glyphs: &mut Vec<GlyphInstance>,
) {
    let layout = geometry::layout(bar, scale_factor, search.replace_mode);
    search.layout = layout.clone();
    let page = color(theme.chrome.panel);
    let control = distinct_fill(color(theme.chrome.panel_input), page);
    let border = color(theme.chrome.border);
    let accent = color(theme.accent);
    let bar_font = BAR_FONT_PT * scale_factor;

    let mut ui = UiPainter::new(font, editor_view, atlas, atlas_dirty, scale_cx, glyphs);

    quads.push(QuadInstance::solid(bar, page));
    quads.push(QuadInstance::solid(
        [bar[0], bar[1], bar[2], stroke],
        border,
    ));

    let toggles = [
        (layout.regex_btn_rect, Icon::Regex, search.regex),
        (
            layout.case_btn_rect,
            Icon::CaseSensitive,
            search.case_sensitive,
        ),
        (layout.word_btn_rect, Icon::WholeWord, search.whole_word),
        (
            layout.selection_btn_rect,
            Icon::Selection,
            search.in_selection,
        ),
        (
            layout.preserve_case_btn_rect,
            Icon::PreserveCase,
            search.replace_mode && search.preserve_case,
        ),
    ];
    for (rect, icon, active) in toggles {
        if rect[2] <= 0.0 {
            continue;
        }
        let fill = if active { accent } else { control };
        let edge = if active { accent } else { border };
        let ink = label_ink(theme, fill);
        push_bordered_rect(quads, rect, 4.0 * scale_factor, fill, edge, stroke);
        let icon_size = (14.0 * scale_factor).min(rect[2] - 4.0 * scale_factor);
        ui.icon_centered(icon, rect, icon_size, ink);
    }

    let counter = match_counter_label(
        search.find_query.is_empty(),
        search.search_bar.matches().len(),
        search.search_bar.current_index(),
        search.in_selection,
    );
    let find_focused = search.focused_field == SearchField::Find;
    paint_field(
        &mut ui,
        quads,
        theme,
        control,
        layout.find_input_rect,
        (&search.find_query, locale.t("search.find")),
        search.query_error.as_deref().unwrap_or(&counter),
        find_focused,
        bar_font,
        stroke,
        scale_factor,
    );
    if search.replace_mode {
        paint_field(
            &mut ui,
            quads,
            theme,
            control,
            layout.replace_input_rect,
            (&search.replace_text, locale.t("search.replace")),
            "",
            !find_focused,
            bar_font,
            stroke,
            scale_factor,
        );
    }

    let buttons = [
        (layout.next_btn_rect, locale.t("search.find")),
        (layout.prev_btn_rect, locale.t("search.prev")),
        (layout.find_all_btn_rect, locale.t("search.find_all")),
        (layout.replace_btn_rect, locale.t("search.replace")),
        (layout.replace_all_btn_rect, locale.t("search.replace_all")),
    ];
    let button_ink = label_ink(theme, control);
    for (rect, label) in buttons {
        if rect[2] > 0.0 {
            push_bordered_rect(quads, rect, 4.0 * scale_factor, control, border, stroke);
            let start = ui.glyphs.len();
            let label_size = if locale == lux_ui::Locale::Es {
                let width = ui.measure(label, bar_font).max(1.0);
                bar_font * ((rect[2] - 4.0 * scale_factor) / width).clamp(0.75, 1.0)
            } else {
                bar_font
            };
            ui.draw_centered(label, label_size, rect, button_ink);
            clip_glyphs(ui.glyphs, start, rect);
        }
    }

    if layout.close_btn_rect[2] > 0.0 {
        ui.icon_centered(
            Icon::Close,
            layout.close_btn_rect,
            14.0 * scale_factor,
            label_ink(theme, page),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_field(
    ui: &mut UiPainter<'_, '_>,
    quads: &mut Vec<QuadInstance>,
    theme: &lux_ui::Theme,
    fill: [f32; 4],
    rect: [f32; 4],
    (field, placeholder): (&crate::field::QueryField, &str),
    note: &str,
    focused: bool,
    font_size: f32,
    stroke: f32,
    scale: f32,
) {
    let text = field.as_str();
    let [x, y, w, h] = rect;
    if w <= 0.0 {
        return;
    }
    let edge = if focused {
        color(theme.accent)
    } else {
        color(theme.chrome.border)
    };
    push_bordered_rect(quads, rect, 5.0 * scale, fill, edge, stroke);

    let inset = TEXT_INSET * scale;
    let mut text_right = x + w - inset;
    if !note.is_empty() {
        // Preserve room for the pattern on narrow windows or verbose regex errors.
        let note_w = ui
            .measure(note, font_size * 0.92)
            .min((w * 0.60 - inset).max(0.0));
        let note_start = ui.glyphs.len();
        text_right -= note_w + inset;
        ui.draw_in_band(
            note,
            font_size * 0.92,
            x + w - inset - note_w,
            y,
            h,
            hint_ink(theme, fill),
        );
        clip_glyphs(
            ui.glyphs,
            note_start,
            [x + w - inset - note_w, y, note_w, h],
        );
    }
    let (sel_start, sel_end) = field.selection();
    if focused && sel_start != sel_end && !text.is_empty() {
        let before: String = text.chars().take(sel_start).collect();
        let selected: String = text
            .chars()
            .skip(sel_start)
            .take(sel_end - sel_start)
            .collect();
        let sx = x + inset + ui.measure(&before, font_size);
        let sw = ui
            .measure(&selected, font_size)
            .min((text_right - sx).max(0.0));
        if sw > 0.0 {
            let accent = color(theme.accent);
            quads.push(QuadInstance::solid(
                [sx, y + 4.0 * scale, sw, h - 8.0 * scale],
                [accent[0], accent[1], accent[2], 0.30],
            ));
        }
    }
    let start = ui.glyphs.len();
    let (shown, ink) = if text.is_empty() {
        (placeholder, hint_ink(theme, fill))
    } else {
        (text, label_ink(theme, fill))
    };
    let _width = ui.draw_in_band(shown, font_size, x + inset, y, h, ink);
    clip_glyphs(
        ui.glyphs,
        start,
        [x + inset, y, (text_right - x - inset).max(0.0), h],
    );
    if focused {
        let caret_x = if text.is_empty() {
            x + inset
        } else {
            let prefix: String = text.chars().take(field.caret()).collect();
            (x + inset + ui.measure(&prefix, font_size) + stroke).min(text_right)
        };
        quads.push(QuadInstance::solid(
            [caret_x, y + 4.0 * scale, 2.0 * stroke, h - 8.0 * scale],
            color(theme.accent),
        ));
    }
}

pub(crate) fn match_counter_label(
    query_empty: bool,
    total: usize,
    current: Option<usize>,
    in_selection: bool,
) -> String {
    if query_empty {
        String::new()
    } else if total == 0 {
        "No results".to_string()
    } else {
        let cur = current.map_or(1, |i| i + 1);
        let in_sel = if in_selection { " in sel" } else { "" };
        format!("{cur} of {total}{in_sel}")
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
