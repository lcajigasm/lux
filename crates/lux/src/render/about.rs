//! Rendering logic for the floating "About Lux" modal dialog (ST-FIX-02).

use swash::FontRef;
use swash::scale::ScaleContext;

use crate::about::AboutDialogState;
use crate::render::icons::Icon;
use crate::render::paint::color;
use crate::render::ui_primitives::{UiPainter, push_bordered_rect};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_about_dialog(
    about: &mut AboutDialogState,
    viewport_width: f32,
    viewport_height: f32,
    scale_factor: f32,
    stroke: f32,
    _base_font_size: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    // 1. Soft dimming backdrop.
    quad_instances.push(QuadInstance::solid(
        [0.0, 0.0, viewport_width, viewport_height],
        [0.0, 0.0, 0.0, 0.42],
    ));

    // 2. Centered elevated rounded modal card.
    let width = (viewport_width * 0.44).clamp(380.0 * scale_factor, 460.0 * scale_factor);
    let height = 248.0 * scale_factor;
    let left = (viewport_width - width) * 0.5;
    let top = ((viewport_height - height) * 0.38).max(20.0);
    about.card_rect = [left, top, width, height];

    let card_bg = super::panel::card_fill(theme);
    let border = color(theme.chrome.border);
    let accent = color(theme.accent);
    let fg = super::panel::label_ink(theme, card_bg);
    let muted = super::panel::hint_ink(theme, card_bg);

    super::panel::push_rounded_surface(
        quad_instances,
        about.card_rect,
        12.0 * scale_factor,
        card_bg,
        border,
        24.0 * scale_factor,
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

    // Subtle icon badge at top center.
    let badge = 36.0 * scale_factor;
    let badge_x = left + (width - badge) * 0.5;
    let badge_y = top + 20.0 * scale_factor;
    quad_instances.push(QuadInstance::rounded(
        [badge_x, badge_y, badge, badge],
        [accent[0], accent[1], accent[2], 0.18],
        9.0 * scale_factor,
    ));
    ui.icon_centered(
        Icon::Sparkle,
        [badge_x, badge_y, badge, badge],
        20.0 * scale_factor,
        accent,
    );

    // Title, version, and metadata in clean UI typography.
    let mut centered = |text: &str, y_offset: f32, size: f32, ink: [f32; 4], bold: bool| {
        let w = ui.measure(text, size);
        let x = left + (width - w) * 0.5;
        if bold {
            ui.draw_bold(text, size, x, top + y_offset, ink);
        } else {
            ui.draw(text, size, x, top + y_offset, ink);
        }
    };

    centered("Lux", 64.0 * scale_factor, 20.0 * scale_factor, fg, true);
    let version_str = format!("Version {}", about.version);
    centered(
        &version_str,
        92.0 * scale_factor,
        12.5 * scale_factor,
        accent,
        false,
    );
    centered(
        "Fast, native, GPU-accelerated text and code editor",
        120.0 * scale_factor,
        12.5 * scale_factor,
        fg,
        false,
    );
    centered(
        "Built in Rust  ·  MIT / Apache-2.0 License",
        144.0 * scale_factor,
        11.5 * scale_factor,
        muted,
        false,
    );

    // Close button.
    let btn_w = 96.0 * scale_factor;
    let btn_h = 30.0 * scale_factor;
    let btn_x = left + (width - btn_w) * 0.5;
    let btn_y = top + height - 48.0 * scale_factor;
    about.close_btn_rect = [btn_x, btn_y, btn_w, btn_h];

    let btn_bg = if about.close_hovered {
        color(theme.chrome.panel_row)
    } else {
        color(theme.chrome.panel)
    };
    push_bordered_rect(
        quad_instances,
        about.close_btn_rect,
        6.0 * scale_factor,
        btn_bg,
        border,
        stroke,
    );
    ui.draw_centered(
        "Close",
        12.5 * scale_factor,
        about.close_btn_rect,
        super::panel::label_ink(theme, btn_bg),
    );
}
