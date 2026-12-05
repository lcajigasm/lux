use std::path::PathBuf;
use std::sync::Arc;

use lux_platform::{FileDialogs, PlatformContext};

use super::*;
use crate::app::App;
use crate::goto::{GotoItem, GotoItemKind};
use crate::snippets::SnippetPickerState;
use crate::snippets::registry::Snippet;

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

struct DummyContext;
impl lux_platform::Clipboard for DummyContext {
    fn read_text(&self) -> Result<String, lux_platform::PlatformError> {
        Ok(String::new())
    }
    fn write_text(&self, _: &str) -> Result<(), lux_platform::PlatformError> {
        Ok(())
    }
}
impl PlatformContext for DummyContext {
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

fn create_test_app() -> App {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.viewport.width = 1000.0;
    app.viewport.height = 800.0;
    app
}

#[test]
fn test_no_modal_open_returns_false() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    assert!(!is_any_modal_open(&app));
    assert!(!handle_modal_click(&mut app, &ctx, 500.0, 200.0));
    assert!(!handle_modal_hover(&mut app, 500.0, 200.0));
}

#[test]
fn test_palette_outside_click_dismisses_and_consumes() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.toggle_command_palette();
    assert!(app.ui.command_palette.is_some());

    // Click outside top-left (10, 10)
    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed, "outside click must be consumed");
    assert!(app.ui.command_palette.is_none(), "modal must be dismissed");
}

#[test]
fn test_palette_row_click_and_hover() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.toggle_command_palette();
    assert!(app.ui.command_palette.is_some());

    // Rows top = 66. Row height = 24.
    // Row 0 center = 78. Row 1 center = 102.
    let hovered = handle_modal_hover(&mut app, 500.0, 102.0);
    assert!(hovered);
    assert_eq!(app.ui.command_palette.as_ref().unwrap().selected_index, 1);

    // Test click on Row 1
    let clicked = handle_modal_click(&mut app, &ctx, 500.0, 102.0);
    assert!(clicked);
    assert!(app.ui.command_palette.is_none());
}

#[test]
fn test_goto_anything_outside_click_restores_snapshot() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    let tab1 = app.documents.active_tab.unwrap();
    let tab2 = app.documents.tabs.open("Second Tab");
    let buf = lux_core::buffer::Buffer::from_bytes(b"second tab").unwrap();
    app.documents
        .entries
        .push(crate::document::DocumentEntry::new(tab2, None, buf));

    assert_eq!(app.documents.active_tab, Some(tab1));

    app.open_goto_anything("");
    assert!(app.ui.goto_anything.is_some());

    // Switch tab during preview
    assert!(app.switch_to_tab(tab2));
    assert_eq!(app.documents.active_tab, Some(tab2));

    // Outside click should restore active_tab back to tab1
    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed);
    assert!(app.ui.goto_anything.is_none());
    assert_eq!(app.documents.active_tab, Some(tab1));
}

#[test]
fn test_goto_anything_row_click_and_hover() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.open_goto_anything("");
    if let Some(goto) = app.ui.goto_anything.as_mut() {
        goto.items = vec![
            GotoItem {
                subtitle: String::new(),
                subtitle_hits: Vec::new(),
                label: "file_a.rs".into(),
                hits: Vec::new(),
                detail: "".into(),
                path: "file_a.rs".into(),
                line: Some(10),
                col: Some(5),
                kind: GotoItemKind::File {
                    line: Some(10),
                    col: Some(5),
                },
            },
            GotoItem {
                subtitle: String::new(),
                subtitle_hits: Vec::new(),
                label: "file_b.rs".into(),
                hits: Vec::new(),
                detail: "".into(),
                path: "file_b.rs".into(),
                line: Some(20),
                col: Some(1),
                kind: GotoItemKind::File {
                    line: Some(20),
                    col: Some(1),
                },
            },
        ];
    }

    // Items have empty subtitles, so they use single-line rows (24pt).
    // Rows top = 66. Row 0 center = 78. Row 1 center = 102.
    let hovered = handle_modal_hover(&mut app, 500.0, 102.0);
    assert!(hovered);
    assert_eq!(app.ui.goto_anything.as_ref().unwrap().selected_index, 1);

    let clicked = handle_modal_click(&mut app, &ctx, 500.0, 102.0);
    assert!(clicked);
    assert!(app.ui.goto_anything.is_none());
}

#[test]
fn test_theme_picker_click_and_hover() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.open_theme_picker();
    assert!(app.ui.theme_picker.is_some());

    // Modal top = 32. Input = 32. Rows top = 66. Row height = 24.
    // Row 1 center = 102. Row 0 center = 78.
    let hovered = handle_modal_hover(&mut app, 500.0, 102.0);
    assert!(hovered);
    assert_eq!(app.ui.theme_picker.as_ref().unwrap().selected_index, 1);

    // Outside click restores original theme
    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed);
    assert!(app.ui.theme_picker.is_none());

    // Reopen and click row 0 (center 78.0) to confirm theme
    app.open_theme_picker();
    let clicked = handle_modal_click(&mut app, &ctx, 500.0, 78.0);
    assert!(clicked);
    assert!(app.ui.theme_picker.is_none());
}

#[test]
fn test_snippet_picker_click_and_outside() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.ui.snippets.picker = Some(SnippetPickerState::new(vec![
        Snippet {
            trigger: "fn".into(),
            name: "Function".into(),
            content: "fn test() {}".into(),
            description: "A test function".into(),
            scope: None,
        },
        Snippet {
            trigger: "st".into(),
            name: "Struct".into(),
            content: "struct Foo {}".into(),
            description: "A test struct".into(),
            scope: None,
        },
    ]));

    // Shared card: rows start at 66 and are 24 tall. Row 1 center is 102.
    let hovered = handle_modal_hover(&mut app, 500.0, 102.0);
    assert!(hovered);
    assert_eq!(app.ui.snippets.picker.as_ref().unwrap().selected_index, 1);

    // Click outside dismisses
    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed);
    assert!(app.ui.snippets.picker.is_none());

    // Reopen and click row 0
    app.ui.snippets.picker = Some(SnippetPickerState::new(vec![Snippet {
        trigger: "fn".into(),
        name: "Function".into(),
        content: "fn test() {}".into(),
        description: "A test function".into(),
        scope: None,
    }]));
    let clicked = handle_modal_click(&mut app, &ctx, 500.0, 78.0);
    assert!(clicked);
    assert!(app.ui.snippets.picker.is_none());
}

#[test]
fn test_build_picker_click_and_outside() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.ui.build.picker = Some(crate::build::BuildPickerState {
        variants: vec![crate::build::BuildVariant {
            name: "Test Build".into(),
            command: "cargo".into(),
            args: vec!["check".into()],
            file_regex: None,
            ..Default::default()
        }],
        query: crate::field::QueryField::new(),
        selected: 0,
    });

    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed);
    assert!(app.ui.build.picker.is_none());
}

#[test]
fn test_project_picker_click_and_outside() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    app.ui.project.picker = Some(crate::project::ProjectSwitchState {
        projects: vec![std::path::PathBuf::from("/tmp/proj")],
        query: crate::field::QueryField::new(),
        selected: 0,
    });

    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed);
    assert!(app.ui.project.picker.is_none());
}

#[test]
fn test_project_search_field_click_and_outside() {
    let mut app = create_test_app();
    let ctx = DummyContext;
    crate::project_search::open_project_find(&mut app);
    assert!(app.ui.project_search.is_some());

    // Top = 32 + 24 = 56. Where field is at 56 + 38 = 94..118.
    let clicked_field = handle_modal_click(&mut app, &ctx, 500.0, 106.0);
    assert!(clicked_field);
    assert_eq!(
        app.ui.project_search.as_ref().unwrap().focused_field,
        crate::project_search::SearchField::Where
    );

    // Outside click dismisses
    let consumed = handle_modal_click(&mut app, &ctx, 10.0, 10.0);
    assert!(consumed);
    assert!(app.ui.project_search.is_none());
}

/// Clicks the painted row at scale 2, with and without the status bar. The
/// painter sizes the card from `status_bar_height()`; so must hit-testing.
#[test]
fn a_click_lands_on_the_painted_language_row() {
    let ctx = DummyContext;
    for distraction_free in [false, true] {
        let mut app = create_test_app();
        app.scale_factor = 2.0;
        if distraction_free {
            app.toggle_distraction_free();
        }
        for vh in (200..=1200).step_by(50) {
            app.viewport.height = vh as f32;
            app.open_language_picker();
            let filtered: Vec<_> = app
                .ui
                .language_picker
                .as_ref()
                .unwrap()
                .filtered()
                .into_iter()
                .map(|(id, _)| *id)
                .collect();
            let total = filtered.len();
            app.ui.language_picker.as_mut().unwrap().selected_index = total - 1;

            let tab = app.tab_bar_height();
            let status = app.status_bar_height();
            let painted = crate::overlay_list::centered_frame(
                modal_viewport_width(&app),
                app.viewport.height + tab + status,
                tab,
                status,
                app.scale_factor,
                total,
                total - 1,
            );
            let row = painted.visible.saturating_sub(2);
            let x = painted.left + painted.width / 2.0;
            let y = painted.rows_top + (row as f32 + 0.5) * painted.row_height;
            let want = filtered[painted.origin + row];

            assert!(handle_modal_click(&mut app, &ctx, x, y));
            assert!(app.ui.language_picker.is_none());
            assert_eq!(
                app.documents.language(),
                want,
                "distraction_free={distraction_free} vh={vh}"
            );
        }
    }
}

/// Goto with `count` two-line file rows, each the title of its own open
/// tab so a click shows which row it opened.
fn goto_with_file_rows(count: usize) -> (App, Vec<lux_ui::tabs::TabId>) {
    let mut app = create_test_app();
    let mut tabs = Vec::new();
    for index in 0..count {
        let title = format!("src/file_{index:02}.rs");
        let tab = app.documents.tabs.open(&title);
        let buf = lux_core::buffer::Buffer::from_bytes(b"x").unwrap();
        app.documents
            .entries
            .push(crate::document::DocumentEntry::new(tab, None, buf));
        tabs.push(tab);
    }
    app.open_goto_anything("");
    let goto = app.ui.goto_anything.as_mut().unwrap();
    goto.items = (0..count)
        .map(|index| GotoItem {
            label: format!("file_{index:02}.rs"),
            hits: Vec::new(),
            detail: String::new(),
            subtitle: format!("src/file_{index:02}.rs"),
            subtitle_hits: Vec::new(),
            path: format!("src/file_{index:02}.rs"),
            line: None,
            col: None,
            kind: GotoItemKind::File {
                line: None,
                col: None,
            },
        })
        .collect();
    assert!(goto.two_line());
    (app, tabs)
}

/// The frame `render::goto` paints for the current goto state.
fn painted_goto_frame(app: &App) -> crate::overlay_list::ListFrame {
    let goto = app.ui.goto_anything.as_ref().unwrap();
    let m = ModalMetrics::from_app(app);
    crate::overlay_list::centered_frame_rows(
        m.vp_width,
        m.vp_height,
        m.tab_bar_height,
        m.status_bar,
        m.scale,
        goto.items.len(),
        goto.selected_index,
        goto.two_line(),
    )
}

#[test]
fn a_click_opens_the_painted_two_line_goto_row_even_when_scrolled() {
    let ctx = DummyContext;
    let total = 30;
    for scale in [1.0, 2.0] {
        for selected in [0, total - 3] {
            let probe = {
                let (mut app, _) = goto_with_file_rows(total);
                app.scale_factor = scale;
                app.ui.goto_anything.as_mut().unwrap().selected_index = selected;
                painted_goto_frame(&app)
            };
            assert!((probe.row_height - 38.0 * scale).abs() < 0.01);
            if selected > 0 {
                assert!(probe.origin > 0, "the list scrolled");
            }
            for offset in 0..probe.visible {
                let (mut app, tabs) = goto_with_file_rows(total);
                app.scale_factor = scale;
                app.ui.goto_anything.as_mut().unwrap().selected_index = selected;
                let frame = painted_goto_frame(&app);
                assert_eq!(frame, probe);
                let x = frame.left + frame.width / 2.0;
                let slots = frame.row_slots(frame.rows_top, offset, scale);
                // Click on the path line, the lower half of the row.
                let y = slots.subtitle_top.unwrap() + 2.0 * scale;
                let want = frame.origin + offset;
                assert_eq!(frame.row_at(total, x, y), Some(want));
                assert!(handle_modal_click(&mut app, &ctx, x, y));
                assert!(app.ui.goto_anything.is_none());
                assert_eq!(
                    app.documents.active_tab,
                    Some(tabs[want]),
                    "scale {scale} selected {selected} offset {offset}"
                );
            }
        }
    }
}

#[test]
fn hover_selects_the_painted_two_line_goto_row_even_when_scrolled() {
    let total = 30;
    for scale in [1.0, 2.0] {
        for selected in [0, total - 3] {
            let (mut app, _) = goto_with_file_rows(total);
            app.scale_factor = scale;
            app.ui.goto_anything.as_mut().unwrap().selected_index = selected;
            let frame = painted_goto_frame(&app);
            let x = frame.left + frame.width / 2.0;
            for offset in 0..frame.visible {
                let want = frame.origin + offset;
                if want == selected {
                    continue;
                }
                app.ui.goto_anything.as_mut().unwrap().selected_index = selected;
                let slots = frame.row_slots(frame.rows_top, offset, scale);
                let y = slots.title_top + 1.0;
                assert!(handle_modal_hover(&mut app, x, y));
                assert_eq!(
                    app.ui.goto_anything.as_ref().unwrap().selected_index,
                    want,
                    "scale {scale} selected {selected} offset {offset}"
                );
            }
        }
    }
}
