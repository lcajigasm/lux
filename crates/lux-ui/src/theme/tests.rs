use super::*;

#[test]
fn lux_dark_uses_the_redesigned_flagship_identity() {
    assert_eq!(
        Color::from_hex("#14161D").unwrap(),
        Theme::LUX_DARK.background
    );
    assert_eq!(Color::from_hex("#E8AF48").unwrap(), Theme::LUX_DARK.accent);
    assert_eq!(
        Color::from_hex("#F7F6F2").unwrap(),
        Theme::LUX_LIGHT.background
    );
    assert_eq!(Color::from_hex("#A45704").unwrap(), Theme::LUX_LIGHT.accent);
}

#[test]
fn from_hex_parses_with_and_without_a_leading_hash() {
    assert_eq!(Color::from_hex("#112233"), Color::from_hex("112233"));
    assert_eq!(
        Color::from_hex("112233").unwrap(),
        Color::rgb(0x11, 0x22, 0x33)
    );
}

#[test]
fn from_hex_parses_an_explicit_alpha_channel() {
    assert_eq!(
        Color::from_hex("E8AF4833").unwrap(),
        Color::rgba(0xE8, 0xAF, 0x48, 0x33)
    );
}

#[test]
fn from_hex_rejects_malformed_input_instead_of_guessing() {
    assert_eq!(Color::from_hex("not-a-color"), None);
    assert_eq!(Color::from_hex("#ABC"), None);
    assert_eq!(Color::from_hex("#GGGGGG"), None);
}

#[test]
fn every_builtin_theme_clears_contrast_and_selection_gates() {
    for t in ALL_THEMES {
        assert!(
            contrast_ratio(t.foreground, t.background) >= 9.5,
            "{} body contrast",
            t.name
        );
        assert!(
            contrast_ratio(t.muted, t.background) >= 4.0,
            "{} muted contrast",
            t.name
        );
        assert!(
            contrast_ratio(t.accent, t.background) >= 4.5,
            "{} accent contrast",
            t.name
        );
        let sel_bg = composite(t.selection, t.background);
        assert!(
            contrast_ratio(sel_bg, t.background) >= 1.45,
            "{} selection/bg",
            t.name
        );
        let line = composite(t.chrome.line_highlight, t.background);
        let sel_line = composite(t.selection, line);
        assert!(
            contrast_ratio(sel_line, line) >= SELECTION_CONTRAST_MIN,
            "{} selection/line_highlight",
            t.name
        );
    }
}

#[test]
fn captures_each_named_color_at_its_expected_swatch_position() {
    let buffer = capture_swatch(&Theme::LUX_DARK);
    let width = (SWATCH_SIZE * SWATCH_COUNT) as usize;
    assert_eq!(buffer.len(), width * SWATCH_SIZE as usize * 4);

    let pixel_at = |x: u32, y: u32| -> [u8; 4] {
        let offset = ((y * SWATCH_SIZE * SWATCH_COUNT + x) * 4) as usize;
        buffer[offset..offset + 4].try_into().unwrap()
    };

    assert_eq!(pixel_at(0, 0), [0x14, 0x16, 0x1D, 0xFF], "background");
    assert_eq!(
        pixel_at(SWATCH_SIZE, 0),
        [0xE4, 0xE7, 0xF0, 0xFF],
        "foreground"
    );
    assert_eq!(
        pixel_at(SWATCH_SIZE * 2, 0),
        [0xE8, 0xAF, 0x48, 0xFF],
        "accent"
    );
    assert_eq!(
        pixel_at(SWATCH_SIZE * 3, 0),
        [0x2E, 0x37, 0x4C, 0xFF],
        "selection"
    );
    assert_eq!(
        pixel_at(SWATCH_SIZE * 4, 0),
        [0x7C, 0x84, 0x9A, 0xFF],
        "muted"
    );
}

#[test]
fn each_swatch_square_is_a_uniform_solid_fill_with_no_bleed_across_the_boundary() {
    let buffer = capture_swatch(&Theme::LUX_DARK);
    let width = SWATCH_SIZE * SWATCH_COUNT;
    let pixel_at = |x: u32, y: u32| -> [u8; 4] {
        let offset = ((y * width + x) * 4) as usize;
        buffer[offset..offset + 4].try_into().unwrap()
    };

    for swatch in 0..SWATCH_COUNT {
        let first = pixel_at(swatch * SWATCH_SIZE, 0);
        for y in 0..SWATCH_SIZE {
            for x in 0..SWATCH_SIZE {
                assert_eq!(
                    pixel_at(swatch * SWATCH_SIZE + x, y),
                    first,
                    "swatch {swatch} must be a uniform fill at ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn high_contrast_theme_meets_wcag_aa() {
    let t = Theme::LUX_DARK_HIGH_CONTRAST;
    assert!(contrast_ratio(t.foreground, t.background) >= 4.5);
    assert!(contrast_ratio(t.muted, t.background) >= 4.5);
}

/// Built-in themes are constants, so their highlights are authored
/// already fitted: `fit_line_highlight` leaves every one unchanged and
/// nothing is computed while painting.
#[test]
fn built_in_line_highlights_already_clear_the_selection_floor() {
    for t in ALL_THEMES {
        let line = t.chrome.line_highlight;
        assert_eq!(
            fit_line_highlight(t.selection, line, t.background),
            line,
            "{}",
            t.name
        );
    }
}

#[test]
fn sublime_themes_meet_wcag_aa() {
    for t in [
        &Theme::MONOKAI,
        &Theme::MARIANA,
        &Theme::BREAKERS,
        &Theme::CELESTE,
    ] {
        let ratio = contrast_ratio(t.foreground, t.background);
        assert!(
            ratio >= 4.5,
            "{}: foreground/background contrast {ratio} must meet WCAG AA (>= 4.5)",
            t.name
        );
    }
}

#[test]
fn by_name_resolves_all_themes_with_various_casings() {
    assert_eq!(Theme::by_name("monokai"), Some(Theme::MONOKAI));
    assert_eq!(Theme::by_name("Monokai"), Some(Theme::MONOKAI));
    assert_eq!(Theme::by_name("mariana"), Some(Theme::MARIANA));
    assert_eq!(Theme::by_name("Mariana"), Some(Theme::MARIANA));
    assert_eq!(Theme::by_name("breakers"), Some(Theme::BREAKERS));
    assert_eq!(Theme::by_name("Breakers"), Some(Theme::BREAKERS));
    assert_eq!(Theme::by_name("celeste"), Some(Theme::CELESTE));
    assert_eq!(Theme::by_name("Celeste"), Some(Theme::CELESTE));
    assert_eq!(Theme::by_name("lux-dark"), Some(Theme::LUX_DARK));
    assert_eq!(Theme::by_name("Lux Dark"), Some(Theme::LUX_DARK));
    assert_eq!(Theme::by_name("lux-light"), Some(Theme::LUX_LIGHT));
    assert_eq!(Theme::by_name("Lux Light"), Some(Theme::LUX_LIGHT));
    assert_eq!(
        Theme::by_name("high-contrast"),
        Some(Theme::LUX_DARK_HIGH_CONTRAST)
    );
    assert_eq!(Theme::by_name("non-existent"), None);
}

/// Polarity-aware macOS elevation: light cards lift toward paper white over
/// a recessed backdrop; dark surfaces step smoothly upward from the canvas.
#[test]
fn every_built_in_theme_gets_its_chrome_from_the_rule() {
    let sum = |c: Color| c.r as u16 + c.g as u16 + c.b as u16;
    for t in ALL_THEMES {
        let c = t.chrome;
        assert_eq!(c.tab_bar, t.background, "{}", t.name);
        assert_eq!(c.status_bar, t.background, "{}", t.name);
        assert_eq!(c.gutter, t.background, "{}", t.name);
        assert_ne!(c.sidebar, t.background, "{} sidebar floats", t.name);
        assert_ne!(c.border, t.background, "{} separators show", t.name);
        if is_light(t.background) {
            assert!(
                sum(c.panel_input) > sum(c.panel),
                "{} light cards must elevate above the backdrop",
                t.name
            );
        } else {
            assert!(
                sum(c.panel_input) > sum(c.panel) && sum(c.panel) > sum(t.background),
                "{} dark surfaces must step upward off the canvas",
                t.name
            );
        }
        for (surface, what) in [
            (c.sidebar, "sidebar"),
            (c.panel, "panel"),
            (c.panel_input, "input"),
            (c.panel_row, "row"),
        ] {
            assert!(
                contrast_ratio(t.foreground, surface) >= 4.5,
                "{} text on {what}",
                t.name
            );
        }
    }
}

#[test]
fn mix_moves_each_channel_by_thousandths() {
    let (black, white) = (Color::rgb(0, 0, 0), Color::rgb(255, 255, 255));
    assert_eq!(mix(black, white, 0), black);
    assert_eq!(mix(black, white, 1000), white);
    assert_eq!(mix(black, white, 500), Color::rgb(128, 128, 128));
    assert_eq!(mix(white, black, 100), Color::rgb(230, 230, 230));
}
