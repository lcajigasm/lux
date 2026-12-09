//! Regression tests for basic UI interactions: modal mutual exclusion,
//! spacebar/caret/delete routing in fields, pointer/click isolation,
//! context menu clamping, and sidebar key containment.

use std::path::PathBuf;
use std::sync::Arc;

use lux_core::buffer::Buffer;
use lux_platform::event::KeyEvent;
use lux_platform::{
    CursorShape, ElementState, FileDialogs, Key, MouseButton, NamedKey, PlatformContext,
    ScrollDelta,
};

use super::*;
use crate::app::App;

struct DummyDialogs;
impl FileDialogs for DummyDialogs {
    fn pick_file(&self, _: &lux_platform::FileDialogOptions) -> Option<PathBuf> {
        None
    }
    fn pick_files(&self, _: &lux_platform::FileDialogOptions) -> Vec<PathBuf> {
        vec![]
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
static DUMMY_DIALOGS: DummyDialogs = DummyDialogs;

struct TestCtx {
    clipboard: String,
}
impl lux_platform::Clipboard for TestCtx {
    fn read_text(&self) -> Result<String, lux_platform::PlatformError> {
        Ok(self.clipboard.clone())
    }
    fn write_text(&self, _: &str) -> Result<(), lux_platform::PlatformError> {
        Ok(())
    }
}
impl PlatformContext for TestCtx {
    fn background_waker(&self) -> Arc<dyn Fn() + Send + Sync> {
        Arc::new(|| {})
    }
    fn background_dialogs(&self) -> Arc<dyn FileDialogs> {
        Arc::new(DummyDialogs)
    }
    fn file_dialogs(&self) -> &dyn FileDialogs {
        &DUMMY_DIALOGS
    }
    fn clipboard(&self) -> &dyn lux_platform::Clipboard {
        self
    }
    fn create_window(
        &self,
        _: lux_platform::WindowAttributes,
    ) -> Result<Box<dyn lux_platform::PlatformWindow>, lux_platform::PlatformError> {
        panic!("unused")
    }
    fn request_wakeup(&self, _: std::time::Instant) {}
    fn exit(&self) {}
}

fn test_app(text: &str) -> App {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
    app.viewport.width = 1000.0;
    app.viewport.height = 800.0;
    app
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

fn ch(s: &str) -> KeyEvent {
    KeyEvent {
        key: Key::Character(s.to_string()),
        text: Some(s.to_string()),
        state: ElementState::Pressed,
        repeat: false,
        physical: None,
    }
}

#[test]
fn opening_a_second_modal_dismisses_the_first_preventing_overlap() {
    let mut app = test_app("hello");
    app.open_command_palette("");
    assert!(app.ui.command_palette.is_some());

    // Opening Goto Anything while Command Palette is open must close Command Palette.
    app.open_goto_anything("");
    assert!(app.ui.goto_anything.is_some());
    assert!(app.ui.command_palette.is_none());

    // Opening Theme Picker closes Goto Anything.
    let original_theme = app.chrome.theme.name;
    app.open_theme_picker();
    assert!(app.ui.theme_picker.is_some());
    assert!(app.ui.goto_anything.is_none());
    app.preview_theme("Monokai");

    // Opening Language Picker closes Theme Picker AND restores original theme.
    app.open_language_picker();
    assert!(app.ui.language_picker.is_some());
    assert!(app.ui.theme_picker.is_none());
    assert_eq!(app.chrome.theme.name, original_theme);

    // Opening Project Find closes Language Picker.
    app.open_project_find();
    assert!(app.ui.project_search.is_some());
    assert!(app.ui.language_picker.is_none());

    // Opening About closes Project Find.
    app.open_about_dialog();
    assert!(app.ui.dialogs.about.is_some());
    assert!(app.ui.project_search.is_none());
}

#[test]
fn spacebar_arrows_delete_and_tab_in_command_palette_never_edit_the_buffer() {
    let mut app = test_app("code");
    let ctx = TestCtx {
        clipboard: String::new(),
    };
    app.open_command_palette("");

    for s in ["c", "l", "o", "s", "e"] {
        app.handle_keyboard_event(&ctx, &ch(s));
    }
    app.handle_keyboard_event(&ctx, &named(NamedKey::Space));
    for s in ["t", "a", "b"] {
        app.handle_keyboard_event(&ctx, &ch(s));
    }
    assert_eq!(
        app.ui.command_palette.as_ref().unwrap().query.as_str(),
        "close tab"
    );
    assert_eq!(app.buffer.text(), "code");

    // ArrowLeft + Delete edits the palette query, not the editor buffer.
    app.handle_keyboard_event(&ctx, &named(NamedKey::ArrowLeft));
    app.handle_keyboard_event(&ctx, &named(NamedKey::Delete));
    assert_eq!(
        app.ui.command_palette.as_ref().unwrap().query.as_str(),
        "close ta"
    );
    assert_eq!(app.buffer.text(), "code");

    // Tab while Command Palette is open must not insert a tab into the buffer.
    app.handle_keyboard_event(&ctx, &named(NamedKey::Tab));
    assert_eq!(app.buffer.text(), "code");
}

#[test]
fn spacebar_in_search_bar_types_space_in_query_not_in_buffer() {
    let mut app = test_app("foo bar baz");
    let ctx = TestCtx {
        clipboard: String::new(),
    };
    app.open_find();

    for s in ["f", "o", "o"] {
        app.handle_keyboard_event(&ctx, &ch(s));
    }
    app.handle_keyboard_event(&ctx, &named(NamedKey::Space));
    for s in ["b", "a", "r"] {
        app.handle_keyboard_event(&ctx, &ch(s));
    }
    let search = app.ui.search_bar.as_ref().unwrap();
    assert_eq!(search.find_query.as_str(), "foo bar");
    assert_eq!(search.search_bar.matches().len(), 1);
    assert_eq!(app.buffer.text(), "foo bar baz");
}

#[test]
fn right_click_while_modal_or_settings_is_open_does_not_open_buffer_context_menu() {
    let mut app = test_app("hello");
    let ctx = TestCtx {
        clipboard: String::new(),
    };
    app.mouse.position = dpi::PhysicalPosition::new(500.0, 200.0);

    app.open_command_palette("");
    assert!(app.handle_mouse_click_on_chrome(&ctx, MouseButton::Right));
    assert!(app.mouse.context_menu.is_none());

    crate::modal::dismiss_all_modals(&mut app);
    app.ui.settings.open_settings_ui();
    assert!(app.handle_mouse_click_on_chrome(&ctx, MouseButton::Right));
    assert!(app.mouse.context_menu.is_none());
}

#[test]
fn pointer_is_arrow_and_sidebar_sash_is_blocked_while_modal_or_settings_is_open() {
    let mut app = test_app("hello\nworld\n");
    app.mouse.placed = true;
    app.mouse.position = dpi::PhysicalPosition::new(300.0, 120.0);
    assert_eq!(crate::pointer::decide(&mut app), CursorShape::Text);

    app.open_command_palette("");
    assert_eq!(crate::pointer::decide(&mut app), CursorShape::Arrow);
    assert!(!crate::pointer::press(&mut app, MouseButton::Left));

    crate::modal::dismiss_all_modals(&mut app);
    app.ui.settings.open_settings_ui();
    assert_eq!(crate::pointer::decide(&mut app), CursorShape::Arrow);
    assert!(!crate::pointer::press(&mut app, MouseButton::Left));
}

#[test]
fn branch_picker_hover_updates_selected_index() {
    let mut app = test_app("");
    crate::git::open_branch_picker(&mut app, vec!["main".into(), "feature".into()], false);
    assert_eq!(app.ui.git.branch_picker.as_ref().unwrap().selected_index, 0);

    // Row 0 is Create, Row 1 is "main" (center around y=124 at scale 1).
    assert!(handle_modal_hover(&mut app, 500.0, 124.0));
    assert_eq!(app.ui.git.branch_picker.as_ref().unwrap().selected_index, 1);
}

#[test]
fn wheel_scrolling_theme_picker_previews_the_selected_theme() {
    let mut app = test_app("");
    app.open_theme_picker();
    let before = app.ui.theme_picker.as_ref().unwrap().selected_index;
    let scrolled =
        crate::overlay_wheel::scroll_open_overlay(&mut app, ScrollDelta::Lines { x: 0.0, y: -1.0 });
    assert!(scrolled);
    let picker = app.ui.theme_picker.as_ref().unwrap();
    assert_ne!(picker.selected_index, before);
    let expected = picker.current_candidate().unwrap();
    assert_eq!(app.chrome.theme.name, expected);
}

#[test]
fn context_menus_clamp_to_window_bounds() {
    let app = test_app("");
    let tab_id = app.documents.active_tab.unwrap();
    let mut tab_menu =
        crate::document::tab_ops::TabContextMenu::new(tab_id, false, 950.0, 750.0, 1.0);
    tab_menu.clamp_to_window(1000.0, 800.0);
    assert!(tab_menu.rect[0] + tab_menu.rect[2] <= 1000.0);
    assert!(tab_menu.rect[1] + tab_menu.rect[3] <= 800.0);

    let dir = tempfile::tempdir().unwrap();
    let sidebar = crate::sidebar::SidebarState::open_folder(dir.path().to_path_buf()).unwrap();
    let root = sidebar.tree.as_ref().unwrap().root();
    let mut side_menu =
        crate::sidebar::menu::SidebarContextMenu::new(root, true, 950.0, 750.0, 1.0);
    side_menu.clamp_to_window(1000.0, 800.0);
    assert!(side_menu.rect[0] + side_menu.rect[2] <= 1000.0);
    assert!(side_menu.rect[1] + side_menu.rect[3] <= 800.0);
}
