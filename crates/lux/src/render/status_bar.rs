//! Rendering logic for the interactive status bar at the bottom of the desktop window.

use swash::FontRef;
use swash::scale::ScaleContext;

use crate::render::icons::Icon;
use crate::render::paint::color;
use crate::render::ui_primitives::{UiPainter, semantic_colors};
use crate::status_bar::{
    Rect, STATUS_BAR_HEIGHT, STATUS_BAR_ITEM_SPACING, STATUS_BAR_PADDING, StatusBarLayout,
    build_status_bar,
};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_status_bar(
    window_width: f32,
    window_height: f32,
    scale_factor: f32,
    stroke: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    buffer: &lux_core::buffer::Buffer,
    cursor: lux_core::selection::Selection,
    language_id: Option<lux_syntax::LanguageId>,
    is_recording_macro: bool,
    notice: Option<&str>,
    branch: Option<&str>,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) -> StatusBarLayout {
    let bar_height = STATUS_BAR_HEIGHT * scale_factor;
    let bar_y = window_height - bar_height;
    let status_font = super::panel::chrome_text::STATUS_PT * scale_factor;
    let icon_size = 13.0 * scale_factor;

    let bg = color(theme.chrome.status_bar);
    let border = color(theme.chrome.border);
    let foreground = super::panel::chrome_text::status_ink(theme);
    let subtle = [foreground[0], foreground[1], foreground[2], 0.85];
    let divider_color = [border[0], border[1], border[2], 0.65];

    // 1. Background & top hairline border.
    quad_instances.push(QuadInstance::solid(
        [0.0, bar_y, window_width, bar_height],
        bg,
    ));
    quad_instances.push(QuadInstance::solid(
        [0.0, bar_y, window_width, stroke],
        border,
    ));

    let status = build_status_bar(
        buffer,
        cursor.head,
        language_id,
        crate::status_bar::selected_chars(cursor),
        branch,
    );

    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );

    let mut layout = StatusBarLayout {
        bar_rect: Rect {
            x: 0.0,
            y: bar_y,
            width: window_width,
            height: bar_height,
        },
        ..Default::default()
    };

    let spacing = STATUS_BAR_ITEM_SPACING * scale_factor;
    let mut left_x = STATUS_BAR_PADDING * scale_factor;

    if let Some(message) = notice {
        let start = ui.glyphs.len();
        ui.draw_in_band(message, status_font, left_x, bar_y, bar_height, foreground);
        super::clip::clip_glyphs(
            ui.glyphs,
            start,
            [
                left_x,
                bar_y,
                (window_width - 2.0 * left_x).max(0.0),
                bar_height,
            ],
        );
        return layout;
    }

    // 2. Left items: Cursor Position, Git Branch (with icon), Macro indicator.
    let cursor_w = ui.draw_in_band(
        &status.cursor.label,
        status_font,
        left_x,
        bar_y,
        bar_height,
        subtle,
    );
    layout.cursor_rect = Rect {
        x: left_x - 4.0 * scale_factor,
        y: bar_y,
        width: cursor_w + 8.0 * scale_factor,
        height: bar_height,
    };
    left_x += cursor_w + spacing;

    if let Some(branch_item) = &status.branch {
        push_divider(
            quad_instances,
            left_x - spacing * 0.5,
            bar_y,
            bar_height,
            stroke,
            scale_factor,
            divider_color,
        );
        let branch_start = left_x;
        ui.icon(
            Icon::GitBranch,
            left_x,
            bar_y + (bar_height - icon_size) * 0.5,
            icon_size,
            color(theme.accent),
        );
        let label_x = left_x + icon_size + 4.0 * scale_factor;
        let branch_w = ui.draw_in_band(
            &branch_item.label,
            status_font,
            label_x,
            bar_y,
            bar_height,
            foreground,
        );
        let total_w = (label_x + branch_w) - branch_start;
        layout.branch_rect = Rect {
            x: branch_start - 4.0 * scale_factor,
            y: bar_y,
            width: total_w + 8.0 * scale_factor,
            height: bar_height,
        };
        left_x = branch_start + total_w + spacing;
    }

    if is_recording_macro {
        let danger = semantic_colors(theme).danger;
        ui.icon(
            Icon::Record,
            left_x,
            bar_y + (bar_height - icon_size) * 0.5,
            icon_size,
            danger,
        );
        ui.draw_in_band(
            "Recording Macro",
            status_font,
            left_x + icon_size + 4.0 * scale_factor,
            bar_y,
            bar_height,
            danger,
        );
    }

    // 3. Right items: Language, EOL, Encoding, Indent (with subtle dividers).
    // Stop painting right-aligned items when a narrow window would collide
    // with the left items.
    let mut right_cursor = window_width - STATUS_BAR_PADDING * scale_factor;

    let lang_w = ui.measure(&status.language.label, status_font);
    let lang_x = right_cursor - lang_w;
    if lang_x > left_x {
        ui.draw_in_band(
            &status.language.label,
            status_font,
            lang_x,
            bar_y,
            bar_height,
            foreground,
        );
        layout.language_rect = Rect {
            x: lang_x - 4.0 * scale_factor,
            y: bar_y,
            width: lang_w + 8.0 * scale_factor,
            height: bar_height,
        };
        right_cursor = lang_x - spacing;
    } else {
        return layout;
    }

    let eol_w = ui.measure(&status.eol.label, status_font);
    let eol_x = right_cursor - eol_w;
    if eol_x > left_x {
        push_divider(
            quad_instances,
            right_cursor + spacing * 0.5,
            bar_y,
            bar_height,
            stroke,
            scale_factor,
            divider_color,
        );
        ui.draw_in_band(
            &status.eol.label,
            status_font,
            eol_x,
            bar_y,
            bar_height,
            subtle,
        );
        layout.eol_rect = Rect {
            x: eol_x - 4.0 * scale_factor,
            y: bar_y,
            width: eol_w + 8.0 * scale_factor,
            height: bar_height,
        };
        right_cursor = eol_x - spacing;
    } else {
        return layout;
    }

    let enc_w = ui.measure(&status.encoding.label, status_font);
    let enc_x = right_cursor - enc_w;
    if enc_x > left_x {
        push_divider(
            quad_instances,
            right_cursor + spacing * 0.5,
            bar_y,
            bar_height,
            stroke,
            scale_factor,
            divider_color,
        );
        ui.draw_in_band(
            &status.encoding.label,
            status_font,
            enc_x,
            bar_y,
            bar_height,
            subtle,
        );
        layout.encoding_rect = Rect {
            x: enc_x - 4.0 * scale_factor,
            y: bar_y,
            width: enc_w + 8.0 * scale_factor,
            height: bar_height,
        };
        right_cursor = enc_x - spacing;
    } else {
        return layout;
    }

    let ind_w = ui.measure(&status.indent.label, status_font);
    let ind_x = right_cursor - ind_w;
    if ind_x > left_x {
        push_divider(
            quad_instances,
            right_cursor + spacing * 0.5,
            bar_y,
            bar_height,
            stroke,
            scale_factor,
            divider_color,
        );
        ui.draw_in_band(
            &status.indent.label,
            status_font,
            ind_x,
            bar_y,
            bar_height,
            subtle,
        );
        layout.indent_rect = Rect {
            x: ind_x - 4.0 * scale_factor,
            y: bar_y,
            width: ind_w + 8.0 * scale_factor,
            height: bar_height,
        };
    }

    layout
}

fn push_divider(
    quads: &mut Vec<QuadInstance>,
    x: f32,
    bar_y: f32,
    bar_h: f32,
    stroke: f32,
    scale: f32,
    ink: [f32; 4],
) {
    let pad = 6.0 * scale;
    quads.push(QuadInstance::solid(
        [x, bar_y + pad, stroke, (bar_h - 2.0 * pad).max(1.0)],
        ink,
    ));
}
