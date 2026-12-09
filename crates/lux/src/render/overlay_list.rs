//! The one card every picker paints: input, virtualized rows, scrollbar.

use swash::FontRef;
use swash::scale::ScaleContext;

use crate::overlay_list::{ListFrame, TEXT_INSET_PT, TITLE_PT};
use crate::render::icons::Icon;
use crate::render::paint::{overlay_text, push_glyph};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;

mod colors;
mod row;

pub(crate) use colors::{OverlayColors, overlay_colors};

#[derive(Default)]
pub(crate) struct OverlayItem<'a> {
    pub title: &'a str,
    /// Byte ranges of `title` to draw as the match. They come from the
    /// matcher that ranked the row, never from re-scanning the title.
    pub hits: crate::overlay_list::Hits,
    /// A second, smaller line under the title (goto's file path). Only
    /// painted when the frame has two-line rows.
    pub subtitle: Option<&'a str>,
    /// Byte ranges of `subtitle` the query matched.
    pub subtitle_hits: crate::overlay_list::Hits,
    pub badge: Option<&'a str>,
    pub detail: Option<&'a str>,
    /// Only for icons that carry meaning; painted small and muted.
    pub icon: Option<Icon>,
    /// Optional explicit tint for `icon`; defaults to the row's detail ink.
    pub icon_color: Option<[f32; 4]>,
    /// Render `detail` as keyboard shortcut keycap pills.
    pub keycap: bool,
    pub swatches: Option<[[f32; 4]; 4]>,
    /// The current choice, marked with a check.
    pub checked: bool,
}

/// Query text plus caret/selection state for the overlay input box.
#[derive(Clone, Copy)]
pub(crate) struct QueryInput<'a> {
    pub text: &'a str,
    pub caret: usize,
    pub selection: (usize, usize),
}

impl<'a> From<&'a str> for QueryInput<'a> {
    fn from(text: &'a str) -> Self {
        let len = text.chars().count();
        Self {
            text,
            caret: len,
            selection: (len, len),
        }
    }
}

impl<'a> From<&'a crate::field::QueryField> for QueryInput<'a> {
    fn from(field: &'a crate::field::QueryField) -> Self {
        Self {
            text: field.as_str(),
            caret: field.caret(),
            selection: field.selection(),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_overlay<'a>(
    frame: &ListFrame,
    placeholder: &str,
    query: impl Into<QueryInput<'a>>,
    items: &[OverlayItem<'_>],
    selected: usize,
    visual: f32,
    open_offset: f32,
    scale: f32,
    stroke: f32,
    font: FontRef<'_>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    quads: &mut Vec<QuadInstance>,
    glyphs: &mut Vec<GlyphInstance>,
) {
    let query_input = query.into();
    let query = query_input.text;
    let _overlay = overlay_text();
    let colors = overlay_colors(theme);
    let top = frame.top + open_offset;
    super::panel::push_rounded_surface(
        quads,
        [frame.left, top, frame.width, frame.height],
        frame.radius,
        colors.card,
        super::paint::color(theme.chrome.border),
        22.0 * scale,
        stroke.max(1.0),
    );
    let font_size = TITLE_PT * scale;
    let (font, family) = crate::font::ui_font(font, editor_view.family());
    let field_h = (frame.input_height - 8.0 * scale).max(font_size + 4.0 * scale);
    let has_input = frame.input_height > 0.0;
    if has_input {
        // The query is typed on the card itself, as in Spotlight: a
        // hairline is all that separates it from the results.
        let div = super::paint::color(theme.chrome.border);
        quads.push(QuadInstance::solid(
            [
                frame.left + stroke.max(1.0),
                top + frame.input_height,
                (frame.width - 2.0 * stroke.max(1.0)).max(1.0),
                stroke.max(1.0),
            ],
            super::paint::faded([div[0], div[1], div[2], 0.65]),
        ));
    }
    let mut pen = row::Pen {
        font,
        family: &family,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyphs,
    };
    if has_input {
        let icon_size = 14.0 * scale;
        let icon_x = frame.left + TEXT_INSET_PT * scale;
        let icon_y = top + 4.0 * scale + (field_h - icon_size) * 0.5;
        let search_ink =
            super::panel::readable_ink(super::panel::placeholder_ink(theme), colors.card);
        super::icons::push_icon_glyph(
            Icon::Search,
            pen.atlas,
            pen.atlas_dirty,
            pen.scale_cx,
            icon_x,
            icon_y,
            icon_size,
            search_ink,
            pen.glyphs,
        );
        let (display, ink) = if query.is_empty() {
            (placeholder, search_ink)
        } else {
            (query, colors.text_card)
        };
        let text_x = icon_x + icon_size + 8.0 * scale;
        let input_y = top + 4.0 * scale + (field_h - font_size) * 0.5;
        let plain = row::Ink {
            text: ink,
            hit: ink,
            hit_bold: false,
        };
        let room = (frame.left + frame.width - TEXT_INSET_PT * scale - text_x).max(0.0);
        let (sel_start, sel_end) = query_input.selection;
        if !query.is_empty() && sel_start != sel_end {
            let before: String = query.chars().take(sel_start).collect();
            let selected_text: String = query
                .chars()
                .skip(sel_start)
                .take(sel_end - sel_start)
                .collect();
            let sx = text_x + pen.width(&before, font_size).min(room);
            let sw = pen
                .width(&selected_text, font_size)
                .min((text_x + room - sx).max(0.0));
            if sw > 0.0 {
                let accent = super::paint::color(theme.accent);
                quads.push(QuadInstance::solid(
                    [sx, input_y, sw, font_size],
                    super::paint::faded([accent[0], accent[1], accent[2], 0.30]),
                ));
            }
        }
        pen.line(
            display,
            &[],
            font_size,
            text_x,
            input_y,
            room,
            row::Elide::Start,
            plain,
        );
        if !query.is_empty() {
            let prefix: String = query.chars().take(query_input.caret).collect();
            let caret_x = text_x + pen.width(&prefix, font_size).min(room);
            quads.push(QuadInstance::solid(
                [caret_x + 2.0 * stroke, input_y, 2.0 * stroke, font_size],
                super::paint::faded(super::paint::color(theme.accent)),
            ));
        }
    }

    let rows_top = top + frame.input_height + 4.0 * scale;
    if frame.visible > 0 && !items.is_empty() {
        super::panel::push_moving_row(
            quads,
            frame.left,
            rows_top,
            frame.width - 14.0 * scale,
            frame.row_height,
            visual,
            frame.origin,
            frame.visible.min(items.len().saturating_sub(frame.origin)),
            colors.selection,
            colors.selection,
            scale,
        );
    }
    paint_scrollbar(frame, items.len(), top, &colors, scale, quads);
    for (offset, item) in items
        .iter()
        .skip(frame.origin)
        .take(frame.visible)
        .enumerate()
    {
        let slots = frame.row_slots(rows_top, offset, scale);
        let selected_row = frame.origin + offset == selected;
        row::paint_row(
            &mut pen,
            item,
            frame,
            slots,
            selected_row,
            &colors,
            scale,
            quads,
        );
    }
}

fn paint_scrollbar(
    frame: &ListFrame,
    total: usize,
    top: f32,
    colors: &OverlayColors,
    scale: f32,
    quads: &mut Vec<QuadInstance>,
) {
    if total <= frame.visible || frame.visible == 0 {
        return;
    }
    let rows_top = top + frame.input_height + 4.0 * scale;
    let track_h = (frame.visible as f32 * frame.row_height - 8.0 * scale).max(1.0);
    let thumb_h = (track_h * frame.visible as f32 / total as f32).max(18.0 * scale);
    let travel = (track_h - thumb_h).max(0.0);
    let span = total.saturating_sub(frame.visible).max(1) as f32;
    let y = rows_top + 4.0 * scale + travel * (frame.origin as f32 / span);
    quads.push(QuadInstance::rounded(
        [
            frame.left + frame.width - 10.0 * scale,
            y,
            4.0 * scale,
            thumb_h,
        ],
        colors.thumb,
        2.0 * scale,
    ));
}

/// A short status at the right end of the input field, such as
/// "Indexing…" while the project symbol index is still being built.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_input_notice(
    frame: &ListFrame,
    notice: &str,
    open_offset: f32,
    scale: f32,
    font: FontRef<'_>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    glyphs: &mut Vec<GlyphInstance>,
) {
    let colors = overlay_colors(theme);
    let top = frame.top + open_offset;
    let font_size = 13.0 * scale;
    let (font, family) = crate::font::ui_font(font, editor_view.family());
    let style = lux_render::LineStyle {
        family: &family,
        font_size,
        ligatures: false,
    };
    let field_h = (frame.input_height - 8.0 * scale).max(font_size + 4.0 * scale);
    let line = editor_view
        .text_layout_mut()
        .layout_line(&style, notice, &[]);
    let x = frame.left + frame.width - 22.0 * scale - line.width();
    let y = top + 8.0 * scale + (field_h - font_size) * 0.5;
    let ink = super::panel::readable_ink(super::panel::placeholder_ink(theme), colors.card);
    for cluster in line.clusters() {
        push_glyph(
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            font_size,
            &cluster,
            x,
            y + line.baseline(),
            ink,
            glyphs,
        );
    }
}
