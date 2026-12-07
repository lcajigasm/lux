//! Right-aligned controls for Settings rows: toggles, steppers, menus, and
//! push buttons. Extracted from `render/settings.rs` so both modules stay
//! compact and readable.

use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use super::draw_line;
use crate::render::paint::push_glyph;
use crate::settings::SettingKind;
use crate::settings::layout::{ControlGeom, Rect, format_number};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_control(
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
            let fill =
                crate::render::panel::toggle_track(if *value { on_track } else { border }, page);
            // A white knob, as macOS draws it, unless the track is too
            // light for white to show.
            let _ = foreground;
            let knob_fill = crate::render::panel::toggle_knob([1.0, 1.0, 1.0, 1.0], fill);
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
            crate::render::icons::push_icon_centered(
                crate::render::icons::Icon::Remove,
                atlas,
                atlas_dirty,
                scale_cx,
                [minus.x, minus.y, minus.w, minus.h],
                14.0 * scale,
                paint.mark,
                glyphs,
            );
            crate::render::icons::push_icon_centered(
                crate::render::icons::Icon::Add,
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
            crate::render::icons::push_icon_centered(
                crate::render::icons::Icon::ChevronDown,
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
        (SettingKind::Action { button: label, .. }, ControlGeom::Action { button }) => {
            paint_button(*button, paint.chip, paint.edge, scale, quads);
            let start = glyphs.len();
            centered(
                editor_view,
                atlas,
                atlas_dirty,
                scale_cx,
                font,
                family,
                12.5 * scale,
                label,
                *button,
                if on_selection.is_some() {
                    paint.mark
                } else {
                    paint.value
                },
                glyphs,
            );
            crate::render::clip::clip_glyphs(
                glyphs,
                start,
                [
                    button.x + 6.0 * scale,
                    button.y,
                    (button.w - 12.0 * scale).max(1.0),
                    button.h,
                ],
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
    let value = crate::render::panel::label_ink(theme, selection);
    let chip = crate::render::panel::selection_chip(selection, value);
    let mark = crate::render::panel::label_ink(theme, chip);
    ControlPaint {
        value,
        chip,
        edge: value,
        mark,
        caret: mark,
    }
}

pub(super) fn paint_button(
    rect: Rect,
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
fn centered(
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    family: &str,
    font_size: f32,
    text: &str,
    rect: Rect,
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
