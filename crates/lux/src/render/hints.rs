use super::paint::color;
use crate::app::AtlasState;
use crate::lsp::annotations::State;
use lux_render::GlyphInstance;
use lux_ui::editor_view::{EditorView, EditorViewFrame, Viewport};
use swash::FontRef;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    annotations: &State,
    frame: &EditorViewFrame,
    viewport: &Viewport,
    bounds: [f32; 4],
    theme: &lux_ui::Theme,
    font: FontRef,
    font_size: f32,
    line_height: f32,
    editor_view: &mut EditorView,
    atlas_state: &mut AtlasState,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    // Keep source shaping, hit testing and selection rectangles intact.
    // Hints use free space beyond the source on unclipped single rows.
    if !annotations.hints.is_empty() {
        let [text_left, editor_top, _, _] = bounds;
        let mut painter = super::ui_primitives::UiPainter::new(
            font,
            editor_view,
            &mut atlas_state.atlas,
            &mut atlas_state.dirty,
            &mut atlas_state.scale_cx,
            glyph_instances,
        );
        for line in &frame.lines {
            let Some(label) = annotations.hints.get(&line.index) else {
                continue;
            };
            let x = text_left + line.layout.width() - viewport.scroll_x + font_size;
            if line.is_folded
                || x < text_left
                || x >= bounds[0] + bounds[2]
                || line.layout.height() > line_height * 1.5
            {
                continue;
            }
            let y = editor_top + line.top - viewport.scroll_y;
            let start = painter.glyphs.len();
            painter.draw_in_band(
                label,
                0.85 * font_size,
                x,
                y,
                line_height,
                color(theme.muted),
            );
            super::clip::clip_glyphs(painter.glyphs, start, bounds);
        }
    }
}
