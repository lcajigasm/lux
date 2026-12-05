//! Shared UI typography, surface, keycap, and semantic-color primitives.
//!
//! Every chrome surface in Lux (tabs, sidebar, status bar, search bar,
//! overlays, settings, context menus, bottom panels, and popups) draws through
//! these helpers so the entire application shares one coherent visual language.

use lux_render::{GlyphAtlas, GlyphInstance, LineStyle, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use super::icons::{Icon, push_icon_centered, push_icon_glyph};
use super::paint::{color, faded, push_bold_glyph, push_glyph};

/// Semantic accent palette adapted to dark or light themes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SemanticColors {
    pub success: [f32; 4],
    pub warning: [f32; 4],
    pub danger: [f32; 4],
    pub info: [f32; 4],
}

pub(crate) fn is_light_theme(theme: &lux_ui::Theme) -> bool {
    (theme.background.r as u32 + theme.background.g as u32 + theme.background.b as u32) > 384
}

pub(crate) fn semantic_colors(theme: &lux_ui::Theme) -> SemanticColors {
    if is_light_theme(theme) {
        SemanticColors {
            success: [0.10, 0.50, 0.24, 1.0],
            warning: [0.68, 0.44, 0.04, 1.0],
            danger: [0.76, 0.16, 0.18, 1.0],
            info: [0.06, 0.42, 0.78, 1.0],
        }
    } else {
        SemanticColors {
            success: [0.30, 0.78, 0.46, 1.0],
            warning: [0.92, 0.72, 0.24, 1.0],
            danger: [0.94, 0.36, 0.38, 1.0],
            info: [0.38, 0.72, 0.96, 1.0],
        }
    }
}

/// Linearly blends `a` toward `b` by `t` in `0.0..=1.0`, preserving `a`'s alpha.
pub(crate) fn mix_rgb(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3],
    ]
}

/// Draws a rounded rectangle with a crisp 1px border (`stroke` physical px).
pub(crate) fn push_bordered_rect(
    quads: &mut Vec<QuadInstance>,
    rect: [f32; 4],
    radius: f32,
    fill: [f32; 4],
    border: [f32; 4],
    stroke: f32,
) {
    let inset = stroke.max(1.0);
    quads.push(QuadInstance::rounded(rect, faded(border), radius));
    quads.push(QuadInstance::rounded(
        [
            rect[0] + inset,
            rect[1] + inset,
            (rect[2] - 2.0 * inset).max(1.0),
            (rect[3] - 2.0 * inset).max(1.0),
        ],
        faded(fill),
        (radius - inset).max(0.0),
    ));
}

/// Draws a floating elevated popup/context menu with soft multi-layer shadow,
/// crisp 1px border, and theme-consistent fill.
pub(crate) fn push_elevated_menu(
    quads: &mut Vec<QuadInstance>,
    rect: [f32; 4],
    radius: f32,
    theme: &lux_ui::Theme,
    scale: f32,
    stroke: f32,
) {
    let fill = super::panel::card_fill(theme);
    let border = color(theme.chrome.border);
    super::panel::push_rounded_surface(
        quads,
        rect,
        radius,
        fill,
        border,
        14.0 * scale,
        stroke.max(1.0),
    );
}

/// Shared UI sans-serif text and Codicon icon painter.
pub(crate) struct UiPainter<'a, 'f> {
    pub font: FontRef<'f>,
    pub family: String,
    pub editor_view: &'a mut EditorView,
    pub atlas: &'a mut GlyphAtlas,
    pub atlas_dirty: &'a mut bool,
    pub scale_cx: &'a mut ScaleContext,
    pub glyphs: &'a mut Vec<GlyphInstance>,
}

impl<'a, 'f> UiPainter<'a, 'f> {
    pub(crate) fn new(
        fallback_font: FontRef<'f>,
        editor_view: &'a mut EditorView,
        atlas: &'a mut GlyphAtlas,
        atlas_dirty: &'a mut bool,
        scale_cx: &'a mut ScaleContext,
        glyphs: &'a mut Vec<GlyphInstance>,
    ) -> Self {
        let (font, family) = crate::font::ui_font(fallback_font, editor_view.family());
        Self {
            font,
            family,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            glyphs,
        }
    }

    pub(crate) fn measure(&mut self, text: &str, size: f32) -> f32 {
        let style = LineStyle {
            family: &self.family,
            font_size: size,
            ligatures: false,
        };
        self.editor_view
            .text_layout_mut()
            .layout_line(&style, text, &[])
            .width()
    }

    pub(crate) fn draw(&mut self, text: &str, size: f32, x: f32, top: f32, ink: [f32; 4]) -> f32 {
        self.draw_styled(text, size, x, top, ink, false)
    }

    pub(crate) fn draw_bold(
        &mut self,
        text: &str,
        size: f32,
        x: f32,
        top: f32,
        ink: [f32; 4],
    ) -> f32 {
        self.draw_styled(text, size, x, top, ink, true)
    }

    fn draw_styled(
        &mut self,
        text: &str,
        size: f32,
        x: f32,
        top: f32,
        ink: [f32; 4],
        bold: bool,
    ) -> f32 {
        let style = LineStyle {
            family: &self.family,
            font_size: size,
            ligatures: false,
        };
        let line = self
            .editor_view
            .text_layout_mut()
            .layout_line(&style, text, &[]);
        let baseline = top + line.baseline();
        let draw_fn = if bold { push_bold_glyph } else { push_glyph };
        for cluster in line.clusters() {
            draw_fn(
                self.atlas,
                self.atlas_dirty,
                self.scale_cx,
                self.font,
                size,
                &cluster,
                x,
                baseline,
                ink,
                self.glyphs,
            );
        }
        line.width()
    }

    /// Draws `text` vertically centered inside the band `[band_y, band_y + band_h]`.
    pub(crate) fn draw_in_band(
        &mut self,
        text: &str,
        size: f32,
        x: f32,
        band_y: f32,
        band_h: f32,
        ink: [f32; 4],
    ) -> f32 {
        let top = band_y + (band_h - size) * 0.5;
        self.draw(text, size, x, top, ink)
    }

    /// Draws `text` horizontally and vertically centered inside `rect`.
    pub(crate) fn draw_centered(&mut self, text: &str, size: f32, rect: [f32; 4], ink: [f32; 4]) {
        let w = self.measure(text, size);
        let x = rect[0] + (rect[2] - w) * 0.5;
        let top = rect[1] + (rect[3] - size) * 0.5;
        self.draw(text, size, x, top, ink);
    }

    pub(crate) fn icon(&mut self, icon: Icon, x: f32, y: f32, size: f32, ink: [f32; 4]) {
        push_icon_glyph(
            icon,
            self.atlas,
            self.atlas_dirty,
            self.scale_cx,
            x,
            y,
            size,
            ink,
            self.glyphs,
        );
    }

    pub(crate) fn icon_centered(&mut self, icon: Icon, rect: [f32; 4], size: f32, ink: [f32; 4]) {
        push_icon_centered(
            icon,
            self.atlas,
            self.atlas_dirty,
            self.scale_cx,
            rect,
            size,
            ink,
            self.glyphs,
        );
    }
}

/// Renders pre-measured keyboard shortcut segments (e.g. `[("⌘K", w1), ("⌘D", w2)]`)
/// as right-aligned rounded keycap pills, returning the leftmost x coordinate.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_keycap_chord(
    draw: &mut impl FnMut(&str, f32, f32, f32, [f32; 4]),
    quads: &mut Vec<QuadInstance>,
    parts: &[(&str, f32)],
    right: f32,
    row_top: f32,
    row_height: f32,
    key_size: f32,
    scale: f32,
    stroke: f32,
    surface: [f32; 4],
    ink: [f32; 4],
) -> f32 {
    if parts.is_empty() {
        return right;
    }
    let pad_x = 6.0 * scale;
    let pill_h = (key_size + 6.0 * scale).min(row_height - 6.0 * scale);
    let pill_y = row_top + (row_height - pill_h) * 0.5;
    let gap = 4.0 * scale;
    let light = surface[0] + surface[1] + surface[2] > 1.5;
    let pill_fill = if light {
        mix_rgb(surface, [0.0, 0.0, 0.0, 1.0], 0.06)
    } else {
        mix_rgb(surface, [1.0, 1.0, 1.0, 1.0], 0.07)
    };
    let pill_border = if light {
        mix_rgb(surface, [0.0, 0.0, 0.0, 1.0], 0.16)
    } else {
        mix_rgb(surface, [1.0, 1.0, 1.0, 1.0], 0.16)
    };

    let mut cursor = right;
    for &(part, text_w) in parts.iter().rev() {
        let pill_w = (text_w + 2.0 * pad_x).max(pill_h);
        let pill_x = cursor - pill_w;
        push_bordered_rect(
            quads,
            [pill_x, pill_y, pill_w, pill_h],
            4.0 * scale,
            pill_fill,
            pill_border,
            stroke.max(1.0),
        );
        let text_x = pill_x + (pill_w - text_w) * 0.5;
        let text_top = pill_y + (pill_h - key_size) * 0.5;
        draw(part, key_size, text_x, text_top, ink);
        cursor = pill_x - gap;
    }
    cursor + gap
}
