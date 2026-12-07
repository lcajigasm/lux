//! Rendering for the external file conflict bar (G14).

use swash::FontRef;
use swash::scale::ScaleContext;

use crate::conflict::{ConflictAction, ConflictButton, ConflictPrompt};
use crate::render::icons::Icon;
use crate::render::paint::color;
use crate::render::ui_primitives::{
    UiPainter, is_light_theme, mix_rgb, push_bordered_rect, semantic_colors,
};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_conflict_bar(
    prompt: &mut ConflictPrompt,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    viewport_width: f32,
    sidebar_width: f32,
    tab_bar_height: f32,
    scale_factor: f32,
    theme: &lux_ui::Theme,
) {
    let bar_h = 36.0 * scale_factor;
    let bar_x = sidebar_width;
    let bar_y = tab_bar_height;
    let bar_w = viewport_width;
    prompt.bar_rect = [bar_x, bar_y, bar_w, bar_h];

    let sem = semantic_colors(theme);
    let panel_bg = color(theme.chrome.panel);
    let tint_mix = if is_light_theme(theme) { 0.14 } else { 0.18 };
    let bar_bg = mix_rgb(panel_bg, sem.warning, tint_mix);
    let bar_ink = super::panel::label_ink(theme, bar_bg);

    quad_instances.push(QuadInstance::solid([bar_x, bar_y, bar_w, bar_h], bar_bg));
    quad_instances.push(QuadInstance::solid(
        [
            bar_x,
            bar_y + bar_h - scale_factor.max(1.0),
            bar_w,
            scale_factor.max(1.0),
        ],
        sem.warning,
    ));

    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let btn_h = 24.0 * scale_factor;
    let btn_y = bar_y + (bar_h - btn_h) * 0.5;
    let neutral = color(theme.chrome.panel_input);
    let border = color(theme.chrome.border);

    let button_defs = [
        (
            "Compare Diff",
            ConflictAction::CompareDiff,
            98.0 * scale_factor,
            sem.info,
            sem.info,
        ),
        (
            "Overwrite Disk",
            ConflictAction::OverwriteDisk,
            104.0 * scale_factor,
            sem.danger,
            sem.danger,
        ),
        (
            "Reload Disk",
            ConflictAction::ReloadDisk,
            92.0 * scale_factor,
            sem.success,
            sem.success,
        ),
        (
            "Dismiss",
            ConflictAction::Dismiss,
            68.0 * scale_factor,
            neutral,
            border,
        ),
    ];

    prompt.buttons.clear();
    let mut cur_x = bar_x + bar_w - 12.0 * scale_factor;
    for (label, action, btn_w, btn_fill, btn_edge) in button_defs.into_iter().rev() {
        cur_x -= btn_w;
        let rect = [cur_x, btn_y, btn_w, btn_h];
        push_bordered_rect(
            quad_instances,
            rect,
            btn_h * 0.5,
            btn_fill,
            btn_edge,
            scale_factor.max(1.0),
        );
        let ink = super::panel::label_ink(theme, btn_fill);
        ui.draw_centered(label, 11.5 * scale_factor, rect, ink);
        prompt.buttons.push(ConflictButton {
            label,
            action,
            rect,
        });
        cur_x -= 8.0 * scale_factor;
    }

    let font_size = 12.0 * scale_factor;
    let icon_size = 15.0 * scale_factor;
    let icon_x = bar_x + 12.0 * scale_factor;
    let msg_x = icon_x + icon_size + 8.0 * scale_factor;
    let msg_w = (cur_x - msg_x - 4.0 * scale_factor).max(0.0);
    ui.icon(
        Icon::Warning,
        icon_x,
        bar_y + (bar_h - icon_size) * 0.5,
        icon_size,
        sem.warning,
    );
    let msg_start = ui.glyphs.len();
    ui.draw_in_band(&prompt.message, font_size, msg_x, bar_y, bar_h, bar_ink);
    super::clip::clip_glyphs(ui.glyphs, msg_start, [msg_x, bar_y, msg_w, bar_h]);
}
