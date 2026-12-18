//! Diagnostics use the same shaped clusters, wrapping, folds, and clipping
//! as editor selections. LSP columns are UTF-16 offsets, not pixel cells.

use super::{clip, paint::color, ui_primitives::semantic_colors};
use crate::lsp::{DiagnosticItem, lsp_position_to_char};
use lux_core::buffer::Buffer;
use lux_lsp::async_lsp::lsp_types::DiagnosticSeverity;
use lux_render::QuadInstance;
use lux_ui::{Theme, editor_view::EditorViewFrame};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    diagnostics: &[DiagnosticItem],
    frame: &EditorViewFrame,
    buffer: &Buffer,
    bounds: [f32; 4],
    scroll: [f32; 2],
    line_height: f32,
    scale: f32,
    theme: &Theme,
    out: &mut Vec<QuadInstance>,
) {
    if diagnostics.is_empty() {
        return;
    }
    let (Some(first), Some(last)) = (frame.lines.first(), frame.lines.last()) else {
        return;
    };
    let palette = semantic_colors(theme);
    let thickness = 2.0 * scale;
    let to_byte = |position| buffer.char_to_byte(lsp_position_to_char(buffer, position));
    for diag in diagnostics {
        let start = diag.range.start;
        let end = diag.range.end;
        if start > end || (end.line as usize) < first.index || start.line as usize > last.index {
            continue;
        }
        let ink = match diag.severity {
            Some(DiagnosticSeverity::WARNING) => palette.warning,
            Some(DiagnosticSeverity::INFORMATION) => palette.info,
            Some(DiagnosticSeverity::HINT) => color(theme.muted),
            _ => palette.danger,
        };
        let bytes = to_byte(start)..to_byte(end);
        for row in frame.byte_range_rects(buffer, bytes, line_height) {
            if end.line > start.line && end.character == 0 && row.line == end.line as usize {
                continue;
            }
            let underline = [
                bounds[0] + row.x_start - scroll[0],
                bounds[1] + row.y + line_height - thickness - scroll[1],
                (row.x_end - row.x_start).max(thickness),
                thickness,
            ];
            if let Some(rect) = clip::clip_rect(underline, bounds) {
                out.push(QuadInstance::solid(rect, ink));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lux_core::{multicursor::MultiCursor, position::Position as Core, selection::Selection};
    use lux_lsp::async_lsp::lsp_types::{Position, Range};
    use lux_ui::editor_view::Viewport;

    #[test]
    fn mixed_width_ranges_follow_selection_at_both_scales_and_clip_to_pane() {
        for scale in [1.0, 2.0] {
            let prefix = "\t🙂e\u{301}漢";
            let text = format!("{prefix}payload{}\nnext", "x".repeat(4096));
            let buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
            let start = Core::from_byte(&buffer, prefix.len());
            let end = Core::from_byte(&buffer, prefix.len() + 7);
            let cursors = MultiCursor::new(Selection::new(start, end));
            let mut app = crate::app::App::new(
                include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec(),
            );
            let height = 22.0 * scale;
            app.editor_view.set_text_dimensions(14.0 * scale, height);
            app.editor_view.metrics_mut().word_wrap = false;
            let viewport = Viewport {
                width: 500.0 * scale,
                height: 100.0 * scale,
                scroll_x: 0.0,
                scroll_y: 0.0,
            };
            let frame = app.editor_view.build_frame(
                &buffer,
                &cursors,
                &viewport,
                std::time::Duration::ZERO,
                None,
            );
            use crate::render::paint::{push_bold_glyph, push_glyph, syntax_color};
            let cluster = frame.lines[0]
                .layout
                .clusters()
                .into_iter()
                .find(|c| c.byte_range.start == prefix.len())
                .unwrap();
            let atlas = &mut app.atlas_state;
            for scheme in crate::color_scheme::bundled_schemes() {
                let ink = syntax_color(scheme.syntax.color_for_scope("keyword"));
                let mut glyphs = Vec::new();
                for draw in [push_glyph, push_bold_glyph] {
                    draw(
                        &mut atlas.atlas,
                        &mut atlas.dirty,
                        &mut atlas.scale_cx,
                        app.font,
                        14.0 * scale,
                        &cluster,
                        0.0,
                        height,
                        ink,
                        &mut glyphs,
                    );
                }
                assert_eq!(glyphs.len(), 3);
                assert!(glyphs.iter().all(|glyph| glyph.color == ink));
                assert_eq!(glyphs[0].rect, glyphs[1].rect);
                assert_eq!(glyphs[0].rect[1], glyphs[2].rect[1]);
                assert!((0.0..=2.0).contains(&(glyphs[2].rect[0] - glyphs[0].rect[0])));
            }
            let selection = &frame.selections[0];
            let column = prefix.encode_utf16().count() as u32;
            let item = DiagnosticItem {
                range: Range::new(Position::new(0, column), Position::new(0, column + 7)),
                severity: Some(DiagnosticSeverity::ERROR),
                message: "test".into(),
            };
            let mut quads = Vec::new();
            let bounds = [80.0 * scale, 44.0 * scale, viewport.width, viewport.height];
            paint(
                std::slice::from_ref(&item),
                &frame,
                &buffer,
                bounds,
                [0.0; 2],
                height,
                scale,
                &Theme::LUX_DARK,
                &mut quads,
            );
            assert_eq!(quads.len(), 1);
            let [x, y, width, h] = quads[0].rect;
            assert_eq!(x, bounds[0] + selection.x_start);
            assert!((width - (selection.x_end - selection.x_start)).abs() < 0.001);
            assert_eq!(y + h, bounds[1] + selection.y + height);
            assert_eq!(h, 2.0 * scale);

            quads.clear();
            paint(
                &[item],
                &frame,
                &buffer,
                bounds,
                [selection.x_start + scale, 0.0],
                height,
                scale,
                &Theme::LUX_DARK,
                &mut quads,
            );
            assert_eq!(quads[0].rect[0], bounds[0]);
            assert!((quads[0].rect[2] - (width - scale)).abs() < 0.001);
        }
    }
}
