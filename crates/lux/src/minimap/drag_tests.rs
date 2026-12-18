//! Pressing and dragging the minimap's viewport box through the app's own
//! pointer path (`pointer::sync` on every move, `pointer::release`).

use super::*;
use lux_core::buffer::Buffer;

fn app_with_lines(lines: usize) -> App {
    let font = include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec();
    let mut app = App::new(font);
    let text: String = (0..lines).map(|i| format!("line {i}\n")).collect();
    app.buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
    app.viewport.width = 800.0;
    app.viewport.height = 400.0;
    app
}

fn move_to(app: &mut App, x: f32, y: f32) {
    app.mouse.position = dpi::PhysicalPosition::new(x as f64, y as f64);
    app.mouse.placed = true;
    crate::pointer::sync(app);
}

#[test]
fn dragging_the_box_scrolls_in_proportion_to_the_pointer() {
    use crate::split::LayoutPreset::*;
    for preset in [Single, Columns2, Columns3, Columns4, Rows2, Rows3, Grid2x2] {
        let mut app = app_with_lines(5_000);
        app.set_layout(preset);
        app.enter_distraction_free();
        app.exit_distraction_free();
        let geo = geometry(&app).expect("minimap on screen");
        let layout = layout_for(&app, &geo);
        assert!(!layout.fits);
        let (box_top, box_h) = box_span(&app, &geo);
        // Sliding-window box stays readable (40px for 20 visible lines), not 4px.
        assert!(
            box_h >= 20.0 * (geo.height() / 400.0).min(1.0),
            "{preset:?}: box_h={box_h}"
        );
        let x = geo.left + 10.0;
        let y = box_top + 3.0;
        assert!(press(&mut app, x, y));
        assert_eq!(
            app.viewport.scroll_y, 0.0,
            "a press on the box must not jump"
        );

        move_to(&mut app, x, y + 40.0);
        let expected = layout.scroll_for_box_top(40.0);
        assert!(
            (app.viewport.scroll_y - expected).abs() < 0.5,
            "scrolled {} expected {expected}",
            app.viewport.scroll_y
        );
        let (moved_top, _) = box_span(&app, &geo);
        assert!((moved_top - (box_top + 40.0)).abs() < 0.05);

        move_to(&mut app, x, y + 20.0);
        assert!((app.viewport.scroll_y - expected / 2.0).abs() < 0.5);

        crate::pointer::release(&mut app);
        let settled = app.viewport.scroll_y;
        move_to(&mut app, x, y + 200.0);
        assert_eq!(
            app.viewport.scroll_y, settled,
            "released box must not follow"
        );
    }
}

#[test]
fn a_drag_stops_at_the_ends_of_the_document() {
    let mut app = app_with_lines(5_000);
    let geo = geometry(&app).unwrap();
    let (box_top, _) = box_span(&app, &geo);
    let x = geo.left + 10.0;
    assert!(press(&mut app, x, box_top + 1.0));
    move_to(&mut app, x, -500.0);
    assert_eq!(app.viewport.scroll_y, 0.0);
    move_to(&mut app, x, geo.bottom + 10_000.0);
    let last = (app.buffer.len_lines() - 1) as f32 * app.editor_view.metrics().line_height;
    assert!((app.viewport.scroll_y - last).abs() < 0.5);
}

#[test]
fn a_press_below_the_box_centers_there_then_drags() {
    let mut app = app_with_lines(5_000);
    let geo = geometry(&app).unwrap();
    let x = geo.left + 10.0;
    let y = geo.top + geo.row_h * 100.5;
    assert!(press(&mut app, x, y));
    let centered = app.viewport.scroll_y;
    assert!(centered > 0.0);
    let (box_top, box_h) = box_span(&app, &geo);
    assert!(
        y >= box_top && y < box_top + box_h,
        "the box is under the pointer: y={y}, box={box_top}..{}",
        box_top + box_h
    );
    move_to(&mut app, x, y + 10.0);
    assert!(app.viewport.scroll_y > centered);
    crate::pointer::release(&mut app);
}

#[test]
fn a_press_outside_the_minimap_is_not_taken() {
    let mut app = app_with_lines(100);
    let geo = geometry(&app).unwrap();
    assert!(!press(&mut app, geo.left - 5.0, geo.top + 10.0));
    assert!(app.ui.minimap.drag.is_none());
}

fn app_scrolled_to_the_end() -> (App, Geometry) {
    let probe = app_with_lines(10);
    let geo = geometry(&probe).unwrap();
    let mut app = app_with_lines(geo.rows * 3 - 1);
    assert_eq!(app.buffer.len_lines(), geo.rows * 3);
    let layout = layout_for(&app, &geo);
    app.viewport.scroll_y = layout.max_scroll;
    (app, geo)
}

#[test]
fn the_box_hit_test_matches_the_painted_box_at_the_document_end() {
    let (mut app, geo) = app_scrolled_to_the_end();
    let (box_top, box_h) = box_span(&app, &geo);
    assert!(box_top <= geo.bottom - geo.row_h, "box top {box_top}");
    assert!(box_top + box_h <= geo.bottom + 0.01);

    let scroll = app.viewport.scroll_y;
    let x = geo.left + 10.0;
    let y = geo.bottom - geo.row_h * 0.5;
    assert!(press(&mut app, x, y));
    assert_eq!(
        app.viewport.scroll_y, scroll,
        "a press on the painted box grabs it instead of re-centering"
    );
    assert_eq!(app.ui.minimap.drag, Some(y - box_top));
}

#[test]
fn leaving_the_window_ends_the_drag() {
    let mut app = app_with_lines(5_000);
    let geo = geometry(&app).unwrap();
    let (box_top, _) = box_span(&app, &geo);
    let x = geo.left + 10.0;
    assert!(press(&mut app, x, box_top + 1.0));
    crate::pointer::leave(&mut app);
    assert!(app.ui.minimap.drag.is_none());
    assert!(!app.ui.minimap.hovered);
    move_to(&mut app, x, box_top + 200.0);
    assert_eq!(app.viewport.scroll_y, 0.0, "the box must not follow");
}

#[test]
fn losing_focus_ends_the_drag() {
    let mut app = app_with_lines(5_000);
    let geo = geometry(&app).unwrap();
    let (box_top, _) = box_span(&app, &geo);
    let x = geo.left + 10.0;
    assert!(press(&mut app, x, box_top + 1.0));
    crate::pointer::focus_lost(&mut app);
    assert!(app.ui.minimap.drag.is_none());
    move_to(&mut app, x, box_top + 200.0);
    assert_eq!(app.viewport.scroll_y, 0.0, "the box must not follow");
}

#[test]
fn horizontal_split_uses_pane_height_and_syncs_pane_scroll() {
    let mut app = app_with_lines(1_000);
    app.viewport.height = 600.0;
    app.set_layout(crate::split::LayoutPreset::Rows2);
    let geo = geometry(&app).expect("active row minimap");
    assert!(
        geo.height() < app.viewport.height * 0.6,
        "pane height {} should be half of window {}",
        geo.height(),
        app.viewport.height
    );
    let layout = layout_for(&app, &geo);
    assert_eq!(layout.viewport_h, geo.height());

    let x = geo.left + 10.0;
    let y = geo.top + geo.height() * 0.5;
    assert!(press(&mut app, x, y));
    assert!(app.viewport.scroll_y > 0.0);
    assert_eq!(
        app.ui.split.panes[app.ui.split.active_pane]
            .viewport
            .scroll_y,
        app.viewport.scroll_y
    );
    crate::pointer::release(&mut app);
}

#[test]
fn right_click_on_minimap_is_consumed_by_chrome() {
    struct NoopCtx;
    impl lux_platform::PlatformContext for NoopCtx {
        fn clipboard(&self) -> &dyn lux_platform::Clipboard {
            unimplemented!()
        }
        fn file_dialogs(&self) -> &dyn lux_platform::FileDialogs {
            unimplemented!()
        }
        fn background_waker(&self) -> std::sync::Arc<dyn Fn() + Send + Sync> {
            unimplemented!()
        }
        fn background_dialogs(&self) -> std::sync::Arc<dyn lux_platform::FileDialogs> {
            unimplemented!()
        }
        fn create_window(
            &self,
            _: lux_platform::WindowAttributes,
        ) -> Result<Box<dyn lux_platform::PlatformWindow>, lux_platform::PlatformError> {
            unimplemented!()
        }
        fn request_wakeup(&self, _: std::time::Instant) {}
        fn exit(&self) {}
    }
    let mut app = app_with_lines(100);
    let geo = geometry(&app).unwrap();
    app.mouse.position =
        dpi::PhysicalPosition::new((geo.left + 10.0) as f64, (geo.top + 10.0) as f64);
    app.mouse.placed = true;
    assert!(app.handle_mouse_click_on_chrome(&NoopCtx, lux_platform::MouseButton::Right));
    assert!(app.ui.minimap.drag.is_none());
}
