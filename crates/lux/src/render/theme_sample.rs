//! Color chips and the open list on the Settings theme menu.
//!
//! A bundled scheme uses its own background, foreground, accent, and keyword.
//! A historical id uses the built-in UI theme and syntax preset of that name.
//! `system` uses the theme that setting resolves to for the current OS scheme.

use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::SystemScheme;
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::color_scheme::{LoadedScheme, scheme_named};
use crate::render::paint::{color, syntax_color};
use crate::render::panel::settings_selection;
use crate::settings::layout::{MenuGeom, Rect, SettingsLayout};
use crate::settings::{SettingKind, SettingsPanelState};

pub(crate) fn paint_bundled(
    name: &str,
    system: SystemScheme,
    rect: Rect,
    scale: f32,
    quads: &mut Vec<QuadInstance>,
) {
    paint(
        crate::color_scheme::bundled_schemes(),
        name,
        system,
        rect,
        scale,
        quads,
    );
}

pub(crate) fn paint(
    schemes: &[LoadedScheme],
    name: &str,
    system: SystemScheme,
    rect: Rect,
    scale: f32,
    quads: &mut Vec<QuadInstance>,
) {
    let resolved = if lux_ui::Chrome::follows_system(name) {
        lux_ui::Chrome::theme_name_for_scheme(system)
    } else {
        name
    };
    let Some(chips) = chip_colors(schemes, resolved) else {
        return;
    };
    let size = 10.0 * scale.max(1.0);
    let gap = 3.0 * scale.max(1.0);
    let total = chips.len() as f32 * size + (chips.len() as f32 - 1.0) * gap;
    let mut x = rect.x + rect.w - total - 8.0 * scale.max(1.0);
    let y = rect.y + (rect.h - size) * 0.5;
    for chip in chips {
        quads.push(QuadInstance::solid([x, y, size, size], chip));
        x += size + gap;
    }
}

fn chip_colors(schemes: &[LoadedScheme], name: &str) -> Option<[[f32; 4]; 4]> {
    if let Some(scheme) = scheme_named(schemes, name) {
        let keyword = scheme.syntax.color_for_scope("keyword");
        return Some([
            color(scheme.theme.background),
            color(scheme.theme.foreground),
            color(scheme.theme.accent),
            syntax_color(keyword),
        ]);
    }
    let theme = lux_ui::Theme::by_name(name)?;
    let keyword = lux_syntax::theme::by_name(name)
        .map(|syntax| syntax.color_for_scope("keyword"))
        .map(syntax_color)
        .unwrap_or_else(|| color(theme.accent));
    Some([
        color(theme.background),
        color(theme.foreground),
        color(theme.accent),
        keyword,
    ])
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_menu(
    menu: &MenuGeom,
    panel: &SettingsPanelState,
    layout: &SettingsLayout,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    family: &str,
    foreground: [f32; 4],
    well: [f32; 4],
    border: [f32; 4],
    theme: &lux_ui::Theme,
    system: SystemScheme,
    quads: &mut Vec<QuadInstance>,
    glyphs: &mut Vec<GlyphInstance>,
) {
    let Some(SettingKind::Enum { options, .. }) = panel.items.get(menu.item).map(|item| &item.kind)
    else {
        return;
    };
    let scale = layout.scale;
    let menu_rect = [menu.panel.x, menu.panel.y, menu.panel.w, menu.panel.h];
    super::ui_primitives::push_elevated_menu(
        quads,
        menu_rect,
        10.0 * scale,
        theme,
        scale,
        scale.max(1.0),
    );
    let _ = (well, border);
    let menu_ink = super::panel::label_ink(theme, super::panel::card_fill(theme));
    let _ = foreground;
    let highlight = panel.menu.map(|state| state.highlight);
    let chips_reserve = (4.0 * 10.0 + 3.0 * 3.0 + 16.0) * scale.max(1.0);
    for (offset, rect) in menu.options.iter().enumerate() {
        let index = menu.first + offset;
        let Some(option) = options.get(index) else {
            continue;
        };
        if highlight == Some(index) {
            quads.push(QuadInstance::rounded(
                [
                    rect.x,
                    rect.y + scale,
                    rect.w,
                    (rect.h - 2.0 * scale).max(1.0),
                ],
                settings_selection(theme),
                6.0 * scale,
            ));
        }
        paint_bundled(option, system, *rect, scale, quads);
        let start = glyphs.len();
        super::settings::draw_line(
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            family,
            13.0 * scale,
            option,
            rect.x + 8.0 * scale,
            rect.y + (rect.h - 13.0 * scale) * 0.5,
            if highlight == Some(index) {
                super::panel::label_ink(theme, settings_selection(theme))
            } else {
                menu_ink
            },
            glyphs,
        );
        let clip_w = (rect.w - chips_reserve - 8.0 * scale).max(1.0);
        super::clip::clip_glyphs(
            glyphs,
            start,
            [rect.x + 8.0 * scale, rect.y, clip_w, rect.h],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            w: 220.0,
            h: 30.0,
        }
    }

    fn first_chip(name: &str, system: SystemScheme) -> [f32; 4] {
        let mut quads = Vec::new();
        paint(
            crate::color_scheme::bundled_schemes(),
            name,
            system,
            rect(),
            1.0,
            &mut quads,
        );
        assert_eq!(quads.len(), 4, "{name}");
        quads[0].color
    }

    fn channel(value: u8) -> f32 {
        value as f32 / 255.0
    }

    #[test]
    fn monokai_menu_chips_use_the_redesigned_background_and_keyword() {
        let schemes = crate::color_scheme::bundled_schemes();
        let scheme = scheme_named(schemes, "Monokai").expect("bundled Monokai");
        assert_eq!(
            (
                scheme.theme.background.r,
                scheme.theme.background.g,
                scheme.theme.background.b
            ),
            (0x22, 0x23, 0x1E)
        );
        let keyword = scheme.syntax.color_for_scope("keyword");
        assert_eq!((keyword.r, keyword.g, keyword.b), (0xF6, 0x7B, 0x97));
        let mut quads = Vec::new();
        paint(
            schemes,
            "Monokai",
            SystemScheme::Dark,
            rect(),
            1.0,
            &mut quads,
        );
        assert_eq!(quads.len(), 4);
        assert_eq!(quads[3].color[0], channel(0xF6));
        paint(
            schemes,
            "not a theme",
            SystemScheme::Dark,
            rect(),
            1.0,
            &mut quads,
        );
        assert_eq!(quads.len(), 4);
    }

    #[test]
    fn historical_rows_and_system_use_the_palette_they_resolve_to() {
        let cases = [
            ("mariana", (0x26, 0x2E, 0x37), (0xC9, 0x98, 0xCE)),
            ("breakers", (0x0F, 0x14, 0x1B), (0xF2, 0x79, 0x96)),
            ("celeste", (0xF5, 0xF7, 0xFA), (0x8F, 0x2E, 0x98)),
            ("lux-dark", (0x14, 0x16, 0x1D), (0xC8, 0x9B, 0xF0)),
            ("lux-light", (0xF7, 0xF6, 0xF2), (0x77, 0x3E, 0xC0)),
            ("high-contrast", (0x00, 0x00, 0x00), (0xF6, 0x96, 0xEA)),
        ];
        for (name, background, keyword) in cases {
            let mut quads = Vec::new();
            paint(
                crate::color_scheme::bundled_schemes(),
                name,
                SystemScheme::Dark,
                rect(),
                1.0,
                &mut quads,
            );
            assert_eq!(quads.len(), 4, "{name}");
            assert_eq!(quads[0].color[0], channel(background.0), "{name}");
            assert_eq!(quads[0].color[1], channel(background.1), "{name}");
            assert_eq!(quads[0].color[2], channel(background.2), "{name}");
            assert_eq!(quads[3].color[0], channel(keyword.0), "{name}");
            assert_eq!(quads[3].color[1], channel(keyword.1), "{name}");
            assert_eq!(quads[3].color[2], channel(keyword.2), "{name}");
        }
        assert_eq!(first_chip("system", SystemScheme::Dark)[0], channel(0x14));
        assert_eq!(first_chip("system", SystemScheme::Light)[0], channel(0xF7));
    }
}
