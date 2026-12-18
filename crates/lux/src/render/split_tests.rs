use super::*;

#[test]
fn test_clamp_quad_to_rect_inside_and_overflow() {
    let bounds = [100.0, 50.0, 200.0, 300.0];

    // 1. Fully inside
    let inside = [120.0, 60.0, 50.0, 40.0];
    assert_eq!(clamp_quad_to_rect(inside, bounds), Some(inside));

    // 2. Overflowing left and top
    let over_left = [80.0, 40.0, 50.0, 40.0];
    let clamped = clamp_quad_to_rect(over_left, bounds).unwrap();
    assert_eq!(clamped, [100.0, 50.0, 30.0, 30.0]);

    // 3. Overflowing right and bottom
    let over_right = [280.0, 330.0, 50.0, 40.0];
    let clamped2 = clamp_quad_to_rect(over_right, bounds).unwrap();
    assert_eq!(clamped2, [280.0, 330.0, 20.0, 20.0]);

    // 4. Completely outside
    let outside = [400.0, 500.0, 50.0, 40.0];
    assert_eq!(clamp_quad_to_rect(outside, bounds), None);
}

#[test]
fn test_render_split_layout_bounds_and_clipping() {
    use crate::app::App;
    use crate::split::LayoutPreset;

    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.insert_at_cursor("let x = 42;\nfn hello() -> i32 {\n    x + 1\n}\n");

    // Split editor into 2 columns
    app.set_layout(LayoutPreset::Columns2);
    assert!(app.ui.split.is_active());
    assert_eq!(app.ui.split.panes.len(), 2);

    let p0 = &app.ui.split.panes[0];
    let p1 = &app.ui.split.panes[1];
    assert!(p0.viewport.width > 0.0);
    assert!(p1.viewport.width > 0.0);
    assert!(p1.viewport.x > p0.viewport.x);

    let mut quad_instances = Vec::new();
    let mut glyph_instances = Vec::new();

    let params = SplitRenderParams {
        split: &app.ui.split,
        lsp: &app.ui.lsp,
        documents: &app.documents,
        area: [0.0, 0.0, 800.0, 600.0],
        minimap_w: 0.0,
        tab_h: 0.0,
        scale_factor: 1.0,
        stroke: 1.0,
        font_size: 14.0,
        line_height: 20.0,
        font: app.font,
        active_syntax: app.syntax.as_ref(),
        active_buffer: &app.buffer,
        active_cursors: &app.cursors,
        active_fold_state: &app.fold_state,
        active_bookmarks: &app.bookmarks,
        elapsed: std::time::Duration::from_millis(100),
        active_scroll: (0.0, 0.0),
        theme: &app.chrome.theme,
        syntax_theme: lux_syntax::theme::by_name(app.chrome.theme.name)
            .unwrap_or(&lux_syntax::theme::LUX_DARK),
        gutter_hover: None,
    };

    let mut gutter_quads = Vec::new();
    let mut gutter_glyphs = Vec::new();
    render_split_layout(
        &params,
        None,
        &mut app.editor_view,
        &mut app.atlas_state,
        &mut quad_instances,
        &mut glyph_instances,
        &mut gutter_quads,
        &mut gutter_glyphs,
    );

    // Verify quads and glyphs were generated
    assert!(
        !quad_instances.is_empty(),
        "quads must be rendered for split layout"
    );
    assert!(
        !glyph_instances.is_empty(),
        "glyphs must be rendered for split layout"
    );

    // Geometric verification: no quad or glyph in pane 0 spills into pane 1
    let geom = compute_layout_geometry(&app.ui.split, [0.0, 0.0, 800.0, 600.0], 1.0);
    let p0_bounds = geom.pane_rects[0];
    let p1_bounds = geom.pane_rects[1];
    let div_x = geom.dividers[0].0[0];

    for quad in &quad_instances {
        let [qx, _qy, qw, _qh] = quad.rect;
        // Skip the divider itself
        if (qx - div_x).abs() < 1.0 {
            continue;
        }
        if qx < div_x {
            assert!(qx >= p0_bounds[0] - 0.01, "qx {qx} < p0 left");
            assert!(
                qx + qw <= p0_bounds[0] + p0_bounds[2] + 0.01,
                "pane 0 quad at {qx} width {qw} overflows p0 right {}",
                p0_bounds[0] + p0_bounds[2]
            );
        } else {
            assert!(qx >= p1_bounds[0] - 0.01, "qx {qx} < p1 left");
            assert!(
                qx + qw <= p1_bounds[0] + p1_bounds[2] + 0.01,
                "pane 1 quad at {qx} width {qw} overflows p1 right {}",
                p1_bounds[0] + p1_bounds[2]
            );
        }
    }

    for glyph in &glyph_instances {
        let [gx, _gy, gw, _gh] = glyph.rect;
        if gx < div_x {
            assert!(gx >= p0_bounds[0] - 0.01, "gx {gx} < p0 left");
            assert!(
                gx + gw <= p0_bounds[0] + p0_bounds[2] + 0.01,
                "pane 0 glyph at {gx} width {gw} overflows p0 right {}",
                p0_bounds[0] + p0_bounds[2]
            );
        } else {
            assert!(gx >= p1_bounds[0] - 0.01, "gx {gx} < p1 left");
            assert!(
                gx + gw <= p1_bounds[0] + p1_bounds[2] + 0.01,
                "pane 1 glyph at {gx} width {gw} overflows p1 right {}",
                p1_bounds[0] + p1_bounds[2]
            );
        }
    }
}

#[test]
fn inactive_carets_clear_current_line_and_selection_in_every_theme() {
    for scheme in crate::color_scheme::bundled_schemes() {
        let theme = scheme.theme;
        let line = lux_ui::composite(theme.chrome.line_highlight, theme.background);
        let ink = inactive_caret(&theme);
        for bg in [
            theme.background,
            line,
            lux_ui::composite(theme.selection, line),
        ] {
            let ratio = crate::render::panel::contrast_ratio(ink, color(bg));
            assert!(ratio >= 3.0, "{}: {ratio}", scheme.name);
        }
    }
}
