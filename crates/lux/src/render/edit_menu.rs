//! Buffer context menu, painted with the other overlays.

use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::edit_menu::{BufferContextMenu, EditMenuRow};
use crate::render::paint::color;
use crate::render::ui_primitives::{UiPainter, push_elevated_menu};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_buffer_menu(
    menu: &BufferContextMenu,
    scale: f32,
    stroke: f32,
    font: FontRef<'static>,
    theme: &lux_ui::Theme,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    quads: &mut Vec<QuadInstance>,
    glyphs: &mut Vec<GlyphInstance>,
) {
    let rect = menu.rect(scale);
    let border = color(theme.chrome.border);
    let fill = super::panel::card_fill(theme);
    push_elevated_menu(
        quads,
        rect,
        8.0 * scale.max(1.0),
        theme,
        scale.max(1.0),
        stroke,
    );

    let mut ui = UiPainter::new(font, editor_view, atlas, atlas_dirty, scale_cx, glyphs);
    let font_size = 12.5 * scale.max(1.0);
    let enabled_ink = super::panel::label_ink(theme, fill);
    let disabled_ink = super::panel::hint_ink(theme, fill);

    for (row_rect, row) in menu.row_rects(scale).into_iter().zip(menu.rows.iter()) {
        match row {
            EditMenuRow::Separator => {
                let mid = row_rect[1] + row_rect[3] * 0.5;
                quads.push(QuadInstance::solid(
                    [
                        row_rect[0] + 10.0 * scale,
                        mid,
                        (row_rect[2] - 20.0 * scale).max(1.0),
                        stroke.max(1.0),
                    ],
                    [border[0], border[1], border[2], 0.7],
                ));
            }
            EditMenuRow::Action { action, enabled } => {
                let ink = if *enabled { enabled_ink } else { disabled_ink };
                ui.draw_in_band(
                    action.label(),
                    font_size,
                    row_rect[0] + 12.0 * scale,
                    row_rect[1],
                    row_rect[3],
                    ink,
                );
            }
        }
    }
}
