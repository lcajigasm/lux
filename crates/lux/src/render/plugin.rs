//! Rendering for the plugin security capability grant dialog.

use swash::FontRef;
use swash::scale::ScaleContext;

use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;

use crate::plugin::PluginState;
use crate::render::icons::Icon;
use crate::render::paint::{active_theme, color};
use crate::render::ui_primitives::{UiPainter, push_bordered_rect, semantic_colors};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_plugin_modal(
    plugin: &PluginState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    window_width: f32,
    window_height: f32,
    scale_factor: f32,
    stroke: f32,
) {
    let Some(pending) = &plugin.pending_grant else {
        return;
    };

    quad_instances.push(QuadInstance::solid(
        [0.0, 0.0, window_width, window_height],
        [0.0, 0.0, 0.0, 0.45],
    ));

    let theme = active_theme();
    let sem = semantic_colors(&theme);
    let card_bg = super::panel::card_fill(&theme);
    let border = color(theme.chrome.border);
    let fg = super::panel::label_ink(&theme, card_bg);
    let muted = super::panel::hint_ink(&theme, card_bg);

    let card_w = 460.0 * scale_factor;
    let card_h = 168.0 * scale_factor;
    let card_x = ((window_width - card_w) * 0.5).max(0.0);
    let card_y = ((window_height - card_h) * 0.5).max(0.0);

    super::panel::push_rounded_surface(
        quad_instances,
        [card_x, card_y, card_w, card_h],
        12.0 * scale_factor,
        card_bg,
        border,
        22.0 * scale_factor,
        stroke.max(1.0),
    );

    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let icon_size = 18.0 * scale_factor;
    ui.icon(
        Icon::Extensions,
        card_x + 18.0 * scale_factor,
        card_y + 18.0 * scale_factor,
        icon_size,
        sem.warning,
    );
    ui.draw_bold(
        "Plugin Capability Request",
        14.0 * scale_factor,
        card_x + 18.0 * scale_factor + icon_size + 8.0 * scale_factor,
        card_y + 18.0 * scale_factor,
        fg,
    );

    let caps_str = format!("{:?}", pending.capabilities);
    let body = format!("Plugin '{}' requests: {}", pending.plugin_id, caps_str);
    let body_clip = [
        card_x + 18.0 * scale_factor,
        card_y + 44.0 * scale_factor,
        card_w - 36.0 * scale_factor,
        56.0 * scale_factor,
    ];
    let body_start = ui.glyphs.len();
    ui.draw(
        &body,
        12.5 * scale_factor,
        card_x + 18.0 * scale_factor,
        card_y + 52.0 * scale_factor,
        fg,
    );
    ui.draw(
        "Fuel limits and memory quotas are strictly enforced by Wasmtime.",
        11.5 * scale_factor,
        card_x + 18.0 * scale_factor,
        card_y + 76.0 * scale_factor,
        muted,
    );
    super::clip::clip_glyphs(ui.glyphs, body_start, body_clip);

    let btn_y = card_y + card_h - 46.0 * scale_factor;
    let btn_h = 30.0 * scale_factor;
    let pill = btn_h * 0.5;
    let allow_rect = [
        card_x + 18.0 * scale_factor,
        btn_y,
        130.0 * scale_factor,
        btn_h,
    ];
    let deny_rect = [
        card_x + 18.0 * scale_factor + 140.0 * scale_factor,
        btn_y,
        110.0 * scale_factor,
        btn_h,
    ];
    push_bordered_rect(
        quad_instances,
        allow_rect,
        pill,
        sem.success,
        sem.success,
        stroke,
    );
    ui.draw_centered(
        "Allow (Enter)",
        12.0 * scale_factor,
        allow_rect,
        super::panel::label_ink(&theme, sem.success),
    );

    let neutral = color(theme.chrome.panel_row);
    push_bordered_rect(quad_instances, deny_rect, pill, neutral, border, stroke);
    ui.draw_centered(
        "Deny (Esc)",
        12.0 * scale_factor,
        deny_rect,
        super::panel::label_ink(&theme, neutral),
    );
}
