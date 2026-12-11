//! Settings page geometry and the quads the renderer emits for it.

use lux_platform::event::KeyEvent;
use lux_platform::{
    ElementState, FileDialogs, Key, NamedKey, PlatformContext, PlatformError, ScrollDelta,
};
use lux_render::QuadInstance;
use std::path::PathBuf;
use std::sync::Arc;

use super::layout::{self, SettingsBounds, layout_settings};
use super::panel::SettingKind;
use crate::app::App;
use crate::render::paint::color;
use crate::render::panel::settings_selection;

fn app() -> App {
    App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec())
}

fn bounds(app: &App) -> SettingsBounds {
    super::panel::bounds_for(app)
}

fn paint(
    app: &mut App,
    width: f32,
    height: f32,
    scale: f32,
) -> (Vec<QuadInstance>, Vec<lux_render::GlyphInstance>) {
    app.scale_factor = scale;
    // The app installs the UI face once its startup worker reports back;
    // these checks describe that steady state.
    crate::font::load_ui_font();
    crate::font::install_ui_font(app.editor_view.text_layout_mut());
    let panel = app.ui.settings.panel.clone().expect("settings page");
    let mut quads = Vec::new();
    let mut glyphs = Vec::new();
    crate::render::settings::render_settings_panel(
        &panel,
        &mut quads,
        &mut glyphs,
        &mut app.editor_view,
        &mut app.atlas_state.atlas,
        &mut app.atlas_state.dirty,
        &mut app.atlas_state.scale_cx,
        app.font,
        width,
        height,
        crate::app::TAB_BAR_HEIGHT * scale,
        crate::status_bar::STATUS_BAR_HEIGHT * scale,
        scale,
        &lux_ui::Theme::MONOKAI,
        lux_ui::SystemScheme::Dark,
    );
    (quads, glyphs)
}

fn same_rgb(a: [f32; 4], b: [f32; 4]) -> bool {
    (a[0] - b[0]).abs() < 0.02 && (a[1] - b[1]).abs() < 0.02 && (a[2] - b[2]).abs() < 0.02
}

fn page_rect(scale: f32) -> [f32; 4] {
    let tab = crate::app::TAB_BAR_HEIGHT * scale;
    let status = crate::status_bar::STATUS_BAR_HEIGHT * scale;
    [0.0, tab, 1000.0 * scale, 700.0 * scale - tab - status]
}

#[test]
fn settings_panel_has_no_debug_magenta_border() {
    for scale in [1.0_f32, 2.0] {
        let mut app = app();
        app.ui.settings.open_settings_ui();
        let width = 1000.0 * scale;
        let height = 700.0 * scale;
        let (quads, glyphs) = paint(&mut app, width, height, scale);
        let accent = color(lux_ui::Theme::MONOKAI.accent);
        let [page_x, page_y, page_w, page_h] = page_rect(scale);
        let page_right = page_x + page_w;
        let page_bottom = page_y + page_h;
        let opaque = quads.iter().any(|quad| {
            let [x, y, w, h] = quad.rect;
            (x - page_x).abs() < 0.5
                && (y - page_y).abs() < 0.5
                && (w - page_w).abs() < 0.5
                && (h - page_h).abs() < 0.5
                && quad.color[3] > 0.99
                && !same_rgb(quad.color, accent)
        });
        assert!(
            opaque,
            "the settings page covers the editor with an opaque fill"
        );
        for quad in &quads {
            if !same_rgb(quad.color, accent) {
                continue;
            }
            let [x, y, w, h] = quad.rect;
            let inside = x >= page_x + 8.0 * scale
                && y >= page_y + 8.0 * scale
                && x + w <= page_right - 8.0 * scale
                && y + h <= page_bottom - 8.0 * scale;
            // A toggle, the selected category, or the focus ring of a row:
            // each sits inside the page. A frame around the page does not.
            assert!(
                inside,
                "accent quad {x},{y} {w}x{h} is a debug border around the page"
            );
        }
        assert!(
            glyphs.iter().all(|glyph| !same_rgb(glyph.color, accent)),
            "settings labels and values stay off the accent color"
        );
    }
}

#[test]
fn settings_selection_stays_inside_the_card() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    let frame = bounds(&app);
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
    let margin = 8.0 * frame.scale;
    for row in &layout.rows {
        let Some(painted) = layout.painted_selection(row) else {
            continue;
        };
        assert!(
            layout.page.contains_rect(painted),
            "selection leaves the settings page"
        );
        assert!(painted.x >= layout.page.x + margin);
        assert!(painted.right() <= layout.page.right() - margin);
    }
    let first = layout
        .painted_selection(&layout.rows[0])
        .expect("first row");
    assert!(layout.page.contains_rect(first));
    assert!(first.y >= layout.page.y + margin);

    if let Some(panel) = app.ui.settings.panel.as_mut() {
        panel.scroll = 10_000.0;
        panel.selected_index = 0;
    }
    let (quads, _) = paint(
        &mut app,
        frame.window_width,
        frame.window_height,
        frame.scale,
    );
    let fill = settings_selection(&lux_ui::Theme::MONOKAI);
    let page = layout.page;
    for quad in quads.iter().filter(|quad| same_rgb(quad.color, fill)) {
        let [x, y, w, h] = quad.rect;
        let rect = layout::Rect { x, y, w, h };
        assert!(
            page.contains_rect(rect),
            "painted selection clips outside the card"
        );
        assert!(rect.x >= page.x + margin);
        assert!(rect.right() <= page.right() - margin);
    }
}

#[test]
fn settings_row_lays_out_label_description_and_value() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    let frame = bounds(&app);
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
    assert!(layout.rows.len() >= 12);
    let right = layout.rows[0].control.right();
    for row in &layout.rows {
        assert!((row.label.x - row.description.x).abs() < 0.1);
        assert!(row.description.y >= row.label.bottom() - 0.1);
        assert!(row.label.right() + 8.0 <= row.control.x);
        assert!((row.control.center_y() - row.row.center_y()).abs() < 0.6);
        assert!((row.control.right() - right).abs() < 0.1);
        assert!(row.label.x >= layout.body.x - 0.1);
        assert!(row.control.right() <= layout.body.right() + 0.1);
        assert!(row.description.bottom() <= row.row.bottom() + 0.1);
    }
    assert_eq!(layout::format_number(13.0), "13");
    assert_eq!(layout::format_number(1.4), "1.4");
    assert_eq!(layout::format_number(4.0), "4");

    let (quads, _) = paint(
        &mut app,
        frame.window_width,
        frame.window_height,
        frame.scale,
    );
    let plus = match layout.rows[item_index(&app, "editor.fontSize")].kind {
        layout::ControlGeom::Stepper { plus, .. } => plus,
        _ => panic!("font size is a stepper"),
    };
    assert!(
        quads.iter().any(|quad| {
            let [x, y, w, h] = quad.rect;
            (x - plus.x).abs() < 0.6
                && (y - plus.y).abs() < 0.6
                && (w - plus.w).abs() < 0.6
                && (h - plus.h).abs() < 0.6
        }),
        "the stepper button is painted on the value rect"
    );
}

#[test]
fn settings_toggle_stepper_and_menu_change_the_stored_value() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    app.ui.settings = super::SettingsState::new(dir.path().join("settings.json"));
    app.ui.settings.open_settings_ui();
    let frame = bounds(&app);
    let ligatures = item_index(&app, "editor.fontLigatures");
    let size = item_index(&app, "editor.fontSize");

    let toggle = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        match layout.rows[ligatures].kind {
            layout::ControlGeom::Toggle { track, .. } => track,
            _ => panic!("ligatures is a toggle"),
        }
    };
    let (x, y) = (toggle.x + toggle.w * 0.5, toggle.y + toggle.h * 0.5);
    click(&mut app, x, y);
    assert!(matches!(
        app.ui.settings.panel.as_ref().unwrap().items[ligatures].kind,
        SettingKind::Boolean { value: false }
    ));

    let plus = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        match layout.rows[size].kind {
            layout::ControlGeom::Stepper { plus, .. } => plus,
            _ => panic!("font size is a stepper"),
        }
    };
    click(&mut app, plus.x + plus.w * 0.5, plus.y + plus.h * 0.5);
    match &app.ui.settings.panel.as_ref().unwrap().items[size].kind {
        SettingKind::Number { value, .. } => assert!((*value - 14.0).abs() < 0.01),
        _ => panic!("font size"),
    }

    let theme = item_index(&app, "workbench.colorTheme");
    reveal(&mut app, theme);
    let button = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        match layout.rows[theme].kind {
            layout::ControlGeom::Menu { button } => button,
            _ => panic!("theme is a menu"),
        }
    };
    click(&mut app, button.x + 8.0, button.y + button.h * 0.5);
    assert!(app.ui.settings.panel.as_ref().unwrap().menu.is_some());
    let option = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        layout.menu.expect("menu").options[2]
    };
    click(&mut app, option.x + 6.0, option.y + option.h * 0.5);
    match &app.ui.settings.panel.as_ref().unwrap().items[theme].kind {
        SettingKind::Enum { value, .. } => assert_eq!(value, "lux-light"),
        _ => panic!("theme"),
    }
    assert!(app.ui.settings.panel.as_ref().unwrap().menu.is_none());
    crate::ui_io::finish_all(&mut app, &Ctx);
    let stored = std::fs::read_to_string(dir.path().join("settings.json")).unwrap();
    assert!(
        stored.contains(r#""editor.fontLigatures": false"#),
        "{stored}"
    );
    assert!(
        stored.contains(r#""workbench.colorTheme": "lux-light""#),
        "{stored}"
    );
}

#[test]
fn settings_wheel_scrolls_the_page_and_not_the_editor() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    app.viewport.scroll_y = 40.0;
    assert!(crate::overlay_wheel::scroll_open_overlay(
        &mut app,
        ScrollDelta::Lines { x: 0.0, y: -3.0 }
    ));
    assert!(app.ui.settings.panel.as_ref().unwrap().scroll > 0.0);
    assert!((app.viewport.scroll_y - 40.0).abs() < 0.01);
}

#[test]
fn escape_closes_the_menu_before_the_page() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    let frame = bounds(&app);
    let theme = item_index(&app, "workbench.colorTheme");
    reveal(&mut app, theme);
    let button = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        match layout.rows[theme].kind {
            layout::ControlGeom::Menu { button } => button,
            _ => panic!("theme is a menu"),
        }
    };
    click(&mut app, button.x + 8.0, button.y + 4.0);
    assert!(app.ui.settings.panel.as_ref().unwrap().menu.is_some());
    app.handle_keyboard_event(&Ctx, &escape());
    assert!(app.ui.settings.panel.as_ref().unwrap().menu.is_none());
    app.handle_keyboard_event(&Ctx, &escape());
    assert!(app.ui.settings.panel.is_none());
}

#[test]
fn escape_closes_a_palette_opened_over_settings_first() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    app.open_command_palette("th");
    app.handle_keyboard_event(&Ctx, &escape());
    assert!(
        app.ui.command_palette.is_none(),
        "Esc left the palette open"
    );
    assert!(app.ui.settings.panel.is_some(), "Esc closed Settings too");
    app.handle_keyboard_event(&Ctx, &escape());
    assert!(app.ui.settings.panel.is_none());
}

fn item_index(app: &App, key: &str) -> usize {
    app.ui
        .settings
        .panel
        .as_ref()
        .unwrap()
        .items
        .iter()
        .position(|item| item.key == key)
        .unwrap_or_else(|| panic!("missing {key}"))
}

fn reveal(app: &mut App, index: usize) {
    let frame = bounds(app);
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
    let row = &layout.rows[index];
    let dy = if row.row.y < layout.body.y {
        row.row.y - layout.body.y
    } else if row.row.bottom() > layout.body.bottom() {
        row.row.bottom() - layout.body.bottom()
    } else {
        0.0
    };
    if let Some(panel) = app.ui.settings.panel.as_mut() {
        panel.scroll = (panel.scroll + dy).max(0.0);
        panel.selected_index = index;
    }
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
    if let Some(panel) = app.ui.settings.panel.as_mut() {
        panel.scroll = layout.scroll;
    }
}

fn click(app: &mut App, x: f32, y: f32) {
    super::handle_click(app, &Ctx, x, y);
}

#[test]
fn clicking_settings_action_button_runs_real_command() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    let palette_idx = item_index(&app, "palette.open");
    reveal(&mut app, palette_idx);
    let frame = bounds(&app);
    let button = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        match layout
            .rows
            .iter()
            .find(|row| row.index == palette_idx)
            .expect("palette action row")
            .kind
        {
            layout::ControlGeom::Action { button } => button,
            _ => panic!("palette.open is an action button"),
        }
    };
    let (quads, _) = paint(
        &mut app,
        frame.window_width,
        frame.window_height,
        frame.scale,
    );
    assert!(
        quads.iter().any(|quad| {
            let [x, y, w, h] = quad.rect;
            (x - button.x).abs() < 0.6
                && (y - button.y).abs() < 0.6
                && (w - button.w).abs() < 0.6
                && (h - button.h).abs() < 0.6
        }),
        "action button quad is painted"
    );
    click(&mut app, button.x + button.w * 0.5, button.center_y());
    assert!(
        app.ui.settings.panel.is_none(),
        "Settings closes when opening the Command Palette"
    );
    assert!(
        app.ui.command_palette.is_some(),
        "Command Palette opened from Settings action"
    );
}

#[test]
fn color_theme_menu_scrolls_inside_the_page_and_covers_its_control() {
    let mut app = app();
    app.viewport.width = 1000.0;
    app.viewport.height = 280.0;
    app.ui.settings.open_settings_ui();
    let theme = item_index(&app, "workbench.colorTheme");
    reveal(&mut app, theme);
    let frame = bounds(&app);
    let button = {
        let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
        match layout
            .rows
            .iter()
            .find(|row| row.index == theme)
            .unwrap()
            .kind
        {
            layout::ControlGeom::Menu { button } => button,
            _ => panic!("theme is a menu"),
        }
    };
    click(&mut app, button.x + 8.0, button.center_y());
    let total = crate::color_scheme::theme_setting_options().len();
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
    let menu = layout.menu.expect("menu");
    assert!(
        menu.options.len() < total,
        "visible {} of {total}",
        menu.options.len()
    );
    assert!(menu.panel.bottom() <= layout.page.bottom() + 0.6);
    assert!(menu.panel.y >= layout.page.y - 0.6);
    for option in &menu.options {
        assert!(menu.panel.contains_rect(*option));
    }
    for _ in 0..total {
        app.handle_keyboard_event(&Ctx, &named(NamedKey::ArrowDown));
    }
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), bounds(&app));
    let menu = layout.menu.expect("menu stayed open");
    assert!(menu.first > 0, "the list did not scroll");
    assert_eq!(menu.first + menu.options.len(), total);

    let (_, glyphs) = paint(&mut app, 1000.0, 420.0, 1.0);
    let painted = layout_settings(
        app.ui.settings.panel.as_ref().unwrap(),
        SettingsBounds {
            window_width: 1000.0,
            window_height: 420.0,
            tab_bar: 32.0,
            status_bar: 24.0,
            scale: 1.0,
        },
    );
    let menu = painted.menu.expect("painted menu");
    let button = match painted
        .rows
        .iter()
        .find(|row| row.index == theme)
        .unwrap()
        .kind
    {
        layout::ControlGeom::Menu { button } => button,
        _ => panic!("theme is a menu"),
    };
    assert!(
        menu.panel.intersection(button).is_some(),
        "the open menu does not cover the closed control"
    );
    let right = menu.panel.right();
    let leaked = glyphs.iter().any(|glyph| {
        let cx = glyph.rect[0] + glyph.rect[2] * 0.5;
        let cy = glyph.rect[1] + glyph.rect[3] * 0.5;
        cx > right - 22.0 && menu.panel.contains(cx, cy)
    });
    assert!(!leaked, "the closed value paints over the open menu");
}

#[test]
fn end_and_home_scroll_the_settings_page() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    app.handle_keyboard_event(&Ctx, &named(NamedKey::End));
    let end = app.ui.settings.panel.as_ref().unwrap().scroll;
    assert!(end > 0.0, "the page fits without scrolling");
    let frame = bounds(&app);
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), frame);
    let last = layout.rows.last().unwrap();
    assert!(last.row.bottom() <= layout.body.bottom() + 0.6);
    app.handle_keyboard_event(&Ctx, &named(NamedKey::Home));
    assert_eq!(app.ui.settings.panel.as_ref().unwrap().scroll, 0.0);
    app.handle_keyboard_event(&Ctx, &named(NamedKey::PageDown));
    assert!(app.ui.settings.panel.as_ref().unwrap().scroll > 0.0);
}

fn named(key: NamedKey) -> KeyEvent {
    KeyEvent {
        key: Key::Named(key),
        text: None,
        state: ElementState::Pressed,
        repeat: false,
        physical: None,
    }
}

fn escape() -> KeyEvent {
    KeyEvent {
        key: Key::Named(NamedKey::Escape),
        text: None,
        state: ElementState::Pressed,
        repeat: false,
        physical: None,
    }
}

struct Dialogs;
impl FileDialogs for Dialogs {
    fn pick_file(&self, _: &lux_platform::FileDialogOptions) -> Option<PathBuf> {
        None
    }
    fn pick_files(&self, _: &lux_platform::FileDialogOptions) -> Vec<PathBuf> {
        Vec::new()
    }
    fn pick_folder(&self, _: &lux_platform::FileDialogOptions) -> Option<PathBuf> {
        None
    }
    fn save_file(&self, _: &lux_platform::FileDialogOptions) -> Option<PathBuf> {
        None
    }
    fn confirm_save(&self, _: &str) -> lux_platform::dialog::SaveDecision {
        lux_platform::dialog::SaveDecision::Discard
    }
    fn confirm_trash(&self, _: &str) -> bool {
        false
    }
}

static DIALOGS: Dialogs = Dialogs;

struct Ctx;
impl lux_platform::Clipboard for Ctx {
    fn read_text(&self) -> Result<String, PlatformError> {
        Ok(String::new())
    }
    fn write_text(&self, _: &str) -> Result<(), PlatformError> {
        Ok(())
    }
}
impl PlatformContext for Ctx {
    fn background_waker(&self) -> Arc<dyn Fn() + Send + Sync> {
        Arc::new(|| {})
    }
    fn background_dialogs(&self) -> Arc<dyn FileDialogs> {
        Arc::new(Dialogs)
    }
    fn file_dialogs(&self) -> &dyn FileDialogs {
        &DIALOGS
    }
    fn clipboard(&self) -> &dyn lux_platform::Clipboard {
        self
    }
    fn create_window(
        &self,
        _: lux_platform::WindowAttributes,
    ) -> Result<Box<dyn lux_platform::PlatformWindow>, PlatformError> {
        panic!("unused")
    }
    fn request_wakeup(&self, _: std::time::Instant) {}
    fn exit(&self) {}
}

#[test]
fn the_close_button_in_the_title_row_closes_the_page() {
    let mut app = app();
    app.ui.settings.open_settings_ui();
    let layout = layout_settings(app.ui.settings.panel.as_ref().unwrap(), bounds(&app));
    let close = layout.close;
    click(&mut app, close.x + close.w * 0.5, close.y + close.h * 0.5);
    assert!(app.ui.settings.panel.is_none());
}
