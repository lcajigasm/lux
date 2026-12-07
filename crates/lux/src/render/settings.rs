//! Settings page. Painted in the overlay pass so editor glyphs stay under it.
//! The settings are the lines of one grouped card, label on the left and
//! control on the right, as macOS System Settings lays a pane out. The row
//! the keyboard is on carries a focus ring in the accent; the selected
//! category is filled with it.

use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::render::paint::{color, overlay_text, push_glyph};
use crate::render::panel::settings_selection;
use crate::settings::layout::{ControlGeom, SettingsBounds, format_number, layout_settings};
use crate::settings::{SettingKind, SettingsPanelState};

#[path = "font_sample.rs"]
mod font_sample;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_settings_panel(
    panel: &SettingsPanelState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    viewport_width: f32,
    viewport_height: f32,
    tab_bar_height: f32,
    status_bar_height: f32,
    scale_factor: f32,
    theme: &lux_ui::Theme,
    system: lux_ui::SystemScheme,
) {
    let _text = overlay_text();
    let layout = layout_settings(
        panel,
        SettingsBounds {
            window_width: viewport_width,
            window_height: viewport_height,
            tab_bar: tab_bar_height,
            status_bar: status_bar_height,
            scale: scale_factor,
        },
    );
    let scale = layout.scale;
    let page_fill = color(theme.chrome.panel);
    let border = color(theme.chrome.border);
    let row_fill = settings_selection(theme);
    let well = super::panel::distinct_fill(color(theme.chrome.panel_input), page_fill);
    let card = color(theme.chrome.panel_input);
    let label_on_page = super::panel::label_ink(theme, card);
    let hint_on_page = super::panel::hint_ink(theme, card);
    let label_on_row = super::panel::label_ink(theme, row_fill);
    let label_on_well = super::panel::label_ink(theme, well);
    let hint_on_well = super::panel::hint_ink(theme, well);
    let on_track = color(theme.accent);

    quad_instances.push(QuadInstance::solid(
        [layout.page.x, layout.page.y, layout.page.w, layout.page.h],
        page_fill,
    ));
    quad_instances.push(QuadInstance::solid(
        [layout.page.x, layout.page.y, layout.page.w, scale.max(1.0)],
        border,
    ));

    let editor_face = font_sample::EditorFace::of(editor_view, font);
    let (font, family) = crate::font::ui_font(font, editor_view.family());
    draw_line(
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        font,
        &family,
        17.0 * scale,
        "Settings",
        layout.title_x,
        layout.title_y,
        label_on_page,
        glyph_instances,
    );
    let names = panel.categories();
    for (index, rect) in layout.categories.iter().enumerate() {
        let pill = index == panel.category && panel.query.is_empty();
        if pill {
            quad_instances.push(QuadInstance::rounded(
                [rect.x, rect.y, rect.w, rect.h],
                row_fill,
                7.0 * scale,
            ));
        }
        let name = names.get(index).copied().unwrap_or("");
        let cat_ink = if pill {
            label_on_row
        } else if index == panel.category {
            label_on_page
        } else {
            hint_on_page
        };
        let cat_icon_size = 14.0 * scale;
        super::icons::push_icon_glyph(
            super::icons::settings_category_icon(name),
            atlas,
            atlas_dirty,
            scale_cx,
            rect.x + 10.0 * scale,
            rect.y + (rect.h - cat_icon_size) * 0.5,
            cat_icon_size,
            cat_ink,
            glyph_instances,
        );
        draw_line(
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            &family,
            13.0 * scale,
            name,
            rect.x + 10.0 * scale + cat_icon_size + 8.0 * scale,
            rect.y + (rect.h - 13.0 * scale) * 0.5,
            cat_ink,
            glyph_instances,
        );
    }
    super::ui_primitives::push_bordered_rect(
        quad_instances,
        [
            layout.search.x,
            layout.search.y,
            layout.search.w,
            layout.search.h,
        ],
        layout.search.h * 0.5,
        well,
        border,
        scale.max(1.0),
    );
    let search_icon_size = 14.0 * scale;
    super::icons::push_icon_glyph(
        super::icons::Icon::Search,
        atlas,
        atlas_dirty,
        scale_cx,
        layout.search.x + 10.0 * scale,
        layout.search.y + (layout.search.h - search_icon_size) * 0.5,
        search_icon_size,
        hint_on_well,
        glyph_instances,
    );
    let (search_text, search_ink) = if panel.query.is_empty() {
        ("Search settings", hint_on_well)
    } else {
        (panel.query.as_str(), label_on_well)
    };
    draw_line(
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        font,
        &family,
        13.0 * scale,
        search_text,
        layout.search.x + 10.0 * scale + search_icon_size + 8.0 * scale,
        layout.search.y + (layout.search.h - 13.0 * scale) * 0.5,
        search_ink,
        glyph_instances,
    );
    if let Some(bar) = layout.scrollbar {
        let thumb = [hint_on_page[0], hint_on_page[1], hint_on_page[2], 0.55];
        quad_instances.push(QuadInstance::rounded(
            [bar.x, bar.y, bar.w, bar.h],
            thumb,
            bar.w * 0.5,
        ));
    }

    // The card behind every row on screen, then a hairline between rows.
    let body = layout.body;
    if let (Some(first), Some(last)) = (layout.rows.first(), layout.rows.last()) {
        let top = first.row.y.max(body.y);
        let bottom = last.row.bottom().min(body.bottom());
        if bottom - top > 1.0 {
            super::ui_primitives::push_bordered_rect(
                quad_instances,
                [body.x, top, body.w, bottom - top],
                10.0 * scale,
                card,
                border,
                scale.max(1.0),
            );
        }
        for row in layout.rows.iter().skip(1) {
            if row.row.y > body.y && row.row.y < body.bottom() {
                quad_instances.push(QuadInstance::solid(
                    [
                        row.label.x,
                        row.row.y,
                        (body.right() - row.label.x).max(1.0),
                        scale.max(1.0),
                    ],
                    border,
                ));
            }
        }
    }

    for row in &layout.rows {
        if row.index == panel.selected_index
            && let Some(selection) = layout.painted_selection(row)
        {
            // Keyboard focus: a ring in the accent, the row itself unchanged.
            super::ui_primitives::push_bordered_rect(
                quad_instances,
                [selection.x, selection.y, selection.w, selection.h],
                8.0 * scale,
                card,
                row_fill,
                (2.0 * scale).max(2.0),
            );
        }
        if !layout.row_is_visible(row) {
            continue;
        }
        let item = &panel.items[row.index];
        let text_clip = [row.label.x, row.row.y, row.label.w, row.row.h];
        let start = glyph_instances.len();
        draw_line(
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            &family,
            13.5 * scale,
            item.label,
            row.label.x,
            row.label.y,
            label_on_page,
            glyph_instances,
        );
        let hint = hint_on_page;
        if item.key == lux_config::font_settings::FONT_FAMILY_KEY {
            font_sample::draw_preview(
                &editor_face,
                editor_view,
                atlas,
                atlas_dirty,
                scale_cx,
                12.0 * scale,
                item.description,
                row.description.x,
                row.description.y,
                hint,
                glyph_instances,
            );
        } else {
            draw_line(
                editor_view,
                atlas,
                atlas_dirty,
                scale_cx,
                font,
                &family,
                12.0 * scale,
                item.description,
                row.description.x,
                row.description.y,
                hint,
                glyph_instances,
            );
        }
        super::clip::clip_glyphs(glyph_instances, start, text_clip);
        paint_control(
            &item.kind,
            &row.kind,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            &family,
            scale,
            label_on_well,
            hint_on_well,
            well,
            border,
            on_track,
            card,
            None,
            theme,
            quad_instances,
            glyph_instances,
        );
    }

    if let Some(menu) = &layout.menu {
        let covered = glyph_instances.len();
        super::theme_sample::paint_menu(
            menu,
            panel,
            &layout,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            &family,
            label_on_well,
            well,
            border,
            theme,
            system,
            quad_instances,
            glyph_instances,
        );
        super::clip::remove_glyphs_under(
            glyph_instances,
            covered,
            [menu.panel.x, menu.panel.y, menu.panel.w, menu.panel.h],
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_control(
    kind: &SettingKind,
    geom: &ControlGeom,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    family: &str,
    scale: f32,
    foreground: [f32; 4],
    muted: [f32; 4],
    well: [f32; 4],
    border: [f32; 4],
    on_track: [f32; 4],
    page: [f32; 4],
    on_selection: Option<[f32; 4]>,
    theme: &lux_ui::Theme,
    quads: &mut Vec<QuadInstance>,
    glyphs: &mut Vec<GlyphInstance>,
) {
    let paint = selected_control_colors(theme, on_selection, foreground, muted, well, border);
    match (kind, geom) {
        (SettingKind::Boolean { value }, ControlGeom::Toggle { track, knob }) => {
            let fill = super::panel::toggle_track(if *value { on_track } else { border }, page);
            // A white knob, as macOS draws it, unless the track is too
            // light for white to show.
            let _ = foreground;
            let knob_fill = super::panel::toggle_knob([1.0, 1.0, 1.0, 1.0], fill);
            quads.push(QuadInstance::rounded(
                [track.x, track.y, track.w, track.h],
                fill,
                track.h * 0.5,
            ));
            quads.push(QuadInstance::rounded(
                [knob.x, knob.y, knob.w, knob.h],
                knob_fill,
                knob.h * 0.5,
            ));
        }
        (
            SettingKind::Number { value, .. },
            ControlGeom::Stepper {
                minus,
                value: well_rect,
                plus,
            },
        ) => {
            paint_button(*minus, paint.chip, paint.edge, scale, quads);
            paint_button(*plus, paint.chip, paint.edge, scale, quads);
            centered(
                editor_view,
                atlas,
                atlas_dirty,
                scale_cx,
                font,
                family,
                13.0 * scale,
                &format_number(*value),
                *well_rect,
                paint.value,
                glyphs,
            );
            super::icons::push_icon_centered(
                super::icons::Icon::Remove,
                atlas,
                atlas_dirty,
                scale_cx,
                [minus.x, minus.y, minus.w, minus.h],
                14.0 * scale,
                paint.mark,
                glyphs,
            );
            super::icons::push_icon_centered(
                super::icons::Icon::Add,
                atlas,
                atlas_dirty,
                scale_cx,
                [plus.x, plus.y, plus.w, plus.h],
                14.0 * scale,
                paint.mark,
                glyphs,
            );
        }
        (SettingKind::Enum { value, .. }, ControlGeom::Menu { button }) => {
            paint_button(*button, paint.chip, paint.edge, scale, quads);
            draw_line(
                editor_view,
                atlas,
                atlas_dirty,
                scale_cx,
                font,
                family,
                13.0 * scale,
                value,
                button.x + 12.0 * scale,
                button.y + (button.h - 13.0 * scale) * 0.5,
                if on_selection.is_some() {
                    paint.mark
                } else {
                    paint.value
                },
                glyphs,
            );
            super::icons::push_icon_centered(
                super::icons::Icon::ChevronDown,
                atlas,
                atlas_dirty,
                scale_cx,
                [
                    button.right() - 24.0 * scale,
                    button.y,
                    18.0 * scale,
                    button.h,
                ],
                13.0 * scale,
                paint.caret,
                glyphs,
            );
        }
        _ => {}
    }
}

struct ControlPaint {
    value: [f32; 4],
    chip: [f32; 4],
    edge: [f32; 4],
    mark: [f32; 4],
    caret: [f32; 4],
}

/// Value ink sits on the selection. The chip fill and its − / + marks
/// sit on each other. An unselected row keeps the page well.
fn selected_control_colors(
    theme: &lux_ui::Theme,
    on_selection: Option<[f32; 4]>,
    foreground: [f32; 4],
    muted: [f32; 4],
    well: [f32; 4],
    border: [f32; 4],
) -> ControlPaint {
    let Some(selection) = on_selection else {
        return ControlPaint {
            value: foreground,
            chip: well,
            edge: border,
            mark: foreground,
            caret: muted,
        };
    };
    let value = super::panel::label_ink(theme, selection);
    let chip = super::panel::selection_chip(selection, value);
    let mark = super::panel::label_ink(theme, chip);
    ControlPaint {
        value,
        chip,
        edge: value,
        mark,
        caret: mark,
    }
}

pub(super) fn paint_button(
    rect: crate::settings::layout::Rect,
    fill: [f32; 4],
    border: [f32; 4],
    scale: f32,
    quads: &mut Vec<QuadInstance>,
) {
    // A capsule, as macOS draws push and pop-up buttons.
    let radius = rect.h.min(rect.w) * 0.5;
    quads.push(QuadInstance::rounded(
        [rect.x, rect.y, rect.w, rect.h],
        border,
        radius,
    ));
    let inset = scale.max(1.0);
    quads.push(QuadInstance::rounded(
        [
            rect.x + inset,
            rect.y + inset,
            (rect.w - inset * 2.0).max(1.0),
            (rect.h - inset * 2.0).max(1.0),
        ],
        fill,
        (radius - inset).max(0.0),
    ));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_line(
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    family: &str,
    font_size: f32,
    text: &str,
    x: f32,
    top: f32,
    ink: [f32; 4],
    glyphs: &mut Vec<GlyphInstance>,
) {
    let style = lux_render::LineStyle {
        family,
        font_size,
        ligatures: false,
    };
    let line = editor_view.text_layout_mut().layout_line(&style, text, &[]);
    let origin_y = top + line.baseline();
    for cluster in line.clusters() {
        push_glyph(
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            font_size,
            &cluster,
            x,
            origin_y,
            ink,
            glyphs,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn centered(
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    family: &str,
    font_size: f32,
    text: &str,
    rect: crate::settings::layout::Rect,
    ink: [f32; 4],
    glyphs: &mut Vec<GlyphInstance>,
) {
    let style = lux_render::LineStyle {
        family,
        font_size,
        ligatures: false,
    };
    let line = editor_view.text_layout_mut().layout_line(&style, text, &[]);
    let x = rect.x + (rect.w - line.width()).max(0.0) * 0.5;
    let top = rect.y + (rect.h - font_size).max(0.0) * 0.5;
    let origin_y = top + line.baseline();
    for cluster in line.clusters() {
        push_glyph(
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            font_size,
            &cluster,
            x,
            origin_y,
            ink,
            glyphs,
        );
    }
}
