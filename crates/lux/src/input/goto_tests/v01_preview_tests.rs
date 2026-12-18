//! V-01: Transient preview tabs for sidebar single-click, Find Results (F4),
//! and LSP references, with Escape restoring previous tab/carets/scroll and
//! edit/double-click promotion.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_platform::{ElementState, Key, KeyEvent, MouseButton, NamedKey, PlatformContext};
use lux_search::find_in_files::SearchMatch;

use super::*;
use crate::goto::preview;
use crate::sidebar::{SIDEBAR_HEADER_HEIGHT, SIDEBAR_ROW_HEIGHT, SidebarState};

struct WakerCtx {
    waker: Arc<dyn Fn() + Send + Sync>,
    wakes: Receiver<()>,
}

impl WakerCtx {
    fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            waker: Arc::new(move || {
                let _ = tx.send(());
            }),
            wakes: rx,
        }
    }

    fn drain_preview(&self, app: &mut App) {
        while preview::is_pending(app)
            || app
                .ui
                .goto_anything
                .as_ref()
                .is_some_and(|g| g.preview.is_some())
            || crate::document::open_queue::busy(app)
        {
            self.wakes
                .recv_timeout(Duration::from_secs(5))
                .expect("preview/open worker must wake");
            app.finish_document_operation(self);
            crate::ui_io::poll(app, self);
        }
    }
}

impl lux_platform::Clipboard for WakerCtx {
    fn read_text(&self) -> Result<String, lux_platform::PlatformError> {
        Ok(String::new())
    }
    fn write_text(&self, _: &str) -> Result<(), lux_platform::PlatformError> {
        Ok(())
    }
}

impl PlatformContext for WakerCtx {
    fn background_waker(&self) -> Arc<dyn Fn() + Send + Sync> {
        Arc::clone(&self.waker)
    }
    fn background_dialogs(&self) -> Arc<dyn lux_platform::FileDialogs> {
        Arc::new(DummyDialogs)
    }
    fn file_dialogs(&self) -> &dyn lux_platform::FileDialogs {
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

fn app_with_folder(dir: &std::path::Path, ctx: &WakerCtx) -> App {
    let text: String = (0..60).map(|i| format!("origin line {i:02}\n")).collect();
    let mut app = test_app(&text);
    app.ui.sidebar = SidebarState::open_folder(dir.to_path_buf());
    app.ui
        .session
        .register_waker_except_debounce(ctx.background_waker());
    app.ui.dialogs.jobs.set_wake(ctx.background_waker());
    app
}

fn row_y(app: &App, index: usize) -> f32 {
    let s = app.scale_factor;
    app.tab_bar_height() + SIDEBAR_HEADER_HEIGHT * s + (index as f32 + 0.5) * SIDEBAR_ROW_HEIGHT * s
}

fn click_sidebar_row(app: &mut App, ctx: &WakerCtx, index: usize) {
    let y = row_y(app, index);
    assert!(crate::sidebar::handle_sidebar_click(
        app,
        ctx,
        30.0,
        y,
        MouseButton::Left
    ));
    crate::sidebar::drag::release(app, ctx);
}

fn press_escape(app: &mut App, ctx: &WakerCtx) {
    let esc = KeyEvent {
        key: Key::Named(NamedKey::Escape),
        text: None,
        state: ElementState::Pressed,
        repeat: false,
        physical: None,
    };
    if !crate::focus::handle_focus_key(app, ctx, &esc) {
        app.handle_key(&esc);
    }
}

fn tab_count(app: &App) -> usize {
    app.documents.tabs.tabs().len()
}

#[test]
fn sidebar_single_click_previews_in_one_transient_tab_and_escape_restores_origin() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "alpha content\n").unwrap();
    std::fs::write(dir.path().join("b.txt"), "beta content\n").unwrap();

    let ctx = WakerCtx::new();
    let mut app = app_with_folder(dir.path(), &ctx);
    let origin_tab = app.documents.active_tab.unwrap();
    let origin_pos = Position::from_char(&app.buffer, 120);
    app.cursors = lux_core::multicursor::MultiCursor::new(Selection::cursor(origin_pos));
    app.viewport.scroll_y = 100.0;
    let before = tab_count(&app);

    // Single-click a.txt -> opens in one transient preview tab.
    click_sidebar_row(&mut app, &ctx, 0);
    ctx.drain_preview(&mut app);
    let shown_a = app.documents.active_tab.unwrap();
    assert_eq!(tab_count(&app), before + 1);
    assert!(preview::is_transient(&app.documents, shown_a));
    assert_eq!(app.buffer.text(), "alpha content\n");

    // Single-click b.txt -> replaces the same transient tab.
    click_sidebar_row(&mut app, &ctx, 1);
    ctx.drain_preview(&mut app);
    let shown_b = app.documents.active_tab.unwrap();
    assert_eq!(shown_b, shown_a, "reuses the single transient tab");
    assert_eq!(tab_count(&app), before + 1);
    assert!(preview::is_transient(&app.documents, shown_b));
    assert_eq!(app.buffer.text(), "beta content\n");

    // Escape restores the previous tab, carets, and scroll position, discarding the transient tab.
    press_escape(&mut app, &ctx);
    assert_eq!(app.documents.active_tab, Some(origin_tab));
    assert_eq!(tab_count(&app), before);
    assert!(preview::transient(&app.documents).is_none());
    assert_eq!(app.cursors.primary().head, origin_pos);
    assert_eq!(app.viewport.scroll_y, 100.0);
}

#[test]
fn sidebar_double_click_promotes_transient_tab_to_permanent() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "alpha content\n").unwrap();

    let ctx = WakerCtx::new();
    let mut app = app_with_folder(dir.path(), &ctx);
    let before = tab_count(&app);

    // First click previews a.txt.
    click_sidebar_row(&mut app, &ctx, 0);
    ctx.drain_preview(&mut app);
    let tab_id = app.documents.active_tab.unwrap();
    assert!(preview::is_transient(&app.documents, tab_id));

    // Immediate second click (double-click) promotes it to a permanent tab.
    click_sidebar_row(&mut app, &ctx, 0);
    ctx.drain_preview(&mut app);
    assert_eq!(app.documents.active_tab, Some(tab_id));
    assert_eq!(tab_count(&app), before + 1);
    assert!(!preview::is_transient(&app.documents, tab_id));

    // Escape afterward does not discard the promoted tab.
    press_escape(&mut app, &ctx);
    assert_eq!(app.documents.active_tab, Some(tab_id));
    assert_eq!(tab_count(&app), before + 1);
}

#[test]
fn editing_sidebar_preview_promotes_it_and_escape_keeps_it() {
    use crate::split::LayoutPreset::*;
    for preset in [Single, Columns2, Columns3, Columns4, Rows2, Rows3, Grid2x2] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), "alpha\n").unwrap();
        std::fs::write(dir.path().join("b.txt"), "beta\n").unwrap();

        let ctx = WakerCtx::new();
        let mut app = app_with_folder(dir.path(), &ctx);
        app.set_layout(preset);
        app.enter_distraction_free();
        app.exit_distraction_free();
        let before = tab_count(&app);

        click_sidebar_row(&mut app, &ctx, 0);
        ctx.drain_preview(&mut app);
        let tab_a = app.documents.active_tab.unwrap();
        assert!(preview::is_transient(&app.documents, tab_a));

        // Edit the previewed buffer -> promotes it on settle / Escape.
        app.insert_at_cursor("!");
        press_escape(&mut app, &ctx);
        assert_eq!(app.documents.active_tab, Some(tab_a));
        assert!(!preview::is_transient(&app.documents, tab_a));

        // Next sidebar click opens a fresh transient tab without replacing tab_a.
        click_sidebar_row(&mut app, &ctx, 1);
        ctx.drain_preview(&mut app);
        assert_eq!(tab_count(&app), before + 2);
        let tab_b = app.documents.active_tab.unwrap();
        assert_ne!(tab_b, tab_a);
        assert!(preview::is_transient(&app.documents, tab_b));
    }
}

#[test]
fn double_clicking_transient_tab_in_strip_promotes_it() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "alpha\n").unwrap();

    let ctx = WakerCtx::new();
    let mut app = app_with_folder(dir.path(), &ctx);
    click_sidebar_row(&mut app, &ctx, 0);
    ctx.drain_preview(&mut app);
    let tab_id = app.documents.active_tab.unwrap();
    assert!(preview::is_transient(&app.documents, tab_id));

    // Compute the x coordinate of the second tab (index 1) in the strip.
    let layout = crate::tab_strip::layout(&app);
    let tab_x = layout.left + layout.tab_width * 1.3;
    let tab_y = app.tab_bar_height() * 0.5;
    app.mouse.position.x = tab_x as f64;
    app.mouse.position.y = tab_y as f64;

    assert!(crate::chrome::handle_mouse_click_on_chrome(
        &mut app,
        &ctx,
        MouseButton::Left
    ));
    assert!(
        preview::is_transient(&app.documents, tab_id),
        "single-click on tab keeps it transient"
    );

    assert!(crate::chrome::handle_mouse_click_on_chrome(
        &mut app,
        &ctx,
        MouseButton::Left
    ));
    assert!(
        !preview::is_transient(&app.documents, tab_id),
        "double-click on transient tab promotes it"
    );
}

#[test]
fn find_results_f4_previews_in_one_transient_tab_and_escape_restores_origin() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("one.rs");
    let second = dir.path().join("two.rs");
    std::fs::write(&first, "line 1\nlet target = 1;\n").unwrap();
    std::fs::write(&second, "line 1\nline 2\nlet target = 2;\n").unwrap();

    let ctx = WakerCtx::new();
    let mut app = app_with_folder(dir.path(), &ctx);
    let origin_tab = app.documents.active_tab.unwrap();
    let origin_pos = Position::from_char(&app.buffer, 120);
    app.cursors = lux_core::multicursor::MultiCursor::new(Selection::cursor(origin_pos));
    app.viewport.scroll_y = 110.0;
    let before = tab_count(&app);

    app.ui.find_results_nav.matches = vec![
        SearchMatch {
            path: first.clone(),
            line_number: 2,
            column: 5,
            line: "let target = 1;\n".into(),
            before_context: Vec::new(),
            after_context: Vec::new(),
        },
        SearchMatch {
            path: second.clone(),
            line_number: 3,
            column: 5,
            line: "let target = 2;\n".into(),
            before_context: Vec::new(),
            after_context: Vec::new(),
        },
    ];

    // First F4 -> opens first.rs in transient preview tab at line 2.
    crate::find_results::next_result(&mut app, Some(&ctx));
    ctx.drain_preview(&mut app);
    let preview_id = app.documents.active_tab.unwrap();
    assert_eq!(tab_count(&app), before + 1);
    assert!(preview::is_transient(&app.documents, preview_id));
    assert_eq!(app.documents.path.as_ref(), Some(&first));
    assert_eq!(app.cursors.primary().head.line, 1);

    // Second F4 -> replaces the SAME transient tab with second.rs at line 3.
    crate::find_results::next_result(&mut app, Some(&ctx));
    ctx.drain_preview(&mut app);
    assert_eq!(app.documents.active_tab, Some(preview_id));
    assert_eq!(tab_count(&app), before + 1);
    assert!(preview::is_transient(&app.documents, preview_id));
    assert_eq!(app.documents.path.as_ref(), Some(&second));
    assert_eq!(app.cursors.primary().head.line, 2);

    // Escape discards the transient tab and restores origin tab, carets, and scroll.
    press_escape(&mut app, &ctx);
    assert_eq!(app.documents.active_tab, Some(origin_tab));
    assert_eq!(tab_count(&app), before);
    assert!(preview::transient(&app.documents).is_none());
    assert_eq!(app.cursors.primary().head, origin_pos);
    assert_eq!(app.viewport.scroll_y, 110.0);
}

#[test]
fn lsp_references_preview_in_transient_tab_and_escape_restores_origin() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("ref_target.rs");
    std::fs::write(&target, "fn foo() {}\nfn bar() { foo(); }\n").unwrap();

    let ctx = WakerCtx::new();
    let mut app = app_with_folder(dir.path(), &ctx);
    let origin_tab = app.documents.active_tab.unwrap();
    let origin_pos = Position::from_char(&app.buffer, 120);
    app.cursors = lux_core::multicursor::MultiCursor::new(Selection::cursor(origin_pos));
    app.viewport.scroll_y = 120.0;
    let before = tab_count(&app);

    let uri = lux_lsp::async_lsp::lsp_types::Url::from_file_path(&target).unwrap();
    let loc = lux_lsp::async_lsp::lsp_types::Location {
        uri,
        range: lux_lsp::async_lsp::lsp_types::Range {
            start: lux_lsp::async_lsp::lsp_types::Position::new(1, 11),
            end: lux_lsp::async_lsp::lsp_types::Position::new(1, 14),
        },
    };
    app.ui
        .lsp
        .sender
        .send(crate::lsp::LspEvent::NavigationReady(
            crate::lsp::navigation::Reply::new(
                &app,
                crate::lsp::navigation::Kind::References,
                Ok(vec![loc]),
            ),
        ))
        .unwrap();
    crate::lsp::poll_lsp_events(&mut app, &ctx);
    ctx.drain_preview(&mut app);

    let preview_id = app.documents.active_tab.unwrap();
    assert_eq!(tab_count(&app), before + 1);
    assert!(preview::is_transient(&app.documents, preview_id));
    assert_eq!(app.documents.path.as_ref(), Some(&target));
    assert_eq!(app.cursors.primary().head.line, 1);
    assert_eq!(app.cursors.primary().head.column, 11);

    // Escape restores origin tab, carets, and scroll position.
    press_escape(&mut app, &ctx);
    assert_eq!(app.documents.active_tab, Some(origin_tab));
    assert_eq!(tab_count(&app), before);
    assert!(preview::transient(&app.documents).is_none());
    assert_eq!(app.cursors.primary().head, origin_pos);
    assert_eq!(app.viewport.scroll_y, 120.0);

    // Ensure PathBuf import stays used in all test configurations.
    let _: PathBuf = target;
}

mod locations {
    use super::*;
    use crate::lsp::navigation::{Kind, Reply};
    use lux_lsp::async_lsp::lsp_types::{Location, Position as LspPos, Range, Url};

    fn hit(path: &std::path::Path, column: u32) -> Location {
        Location {
            uri: Url::from_file_path(path).unwrap(),
            range: Range::new(LspPos::new(0, column), LspPos::new(0, column + 1)),
        }
    }

    fn deliver(app: &mut App, ctx: &WakerCtx, reply: Reply) {
        app.ui
            .lsp
            .sender
            .send(crate::lsp::LspEvent::NavigationReady(reply))
            .unwrap();
        crate::lsp::poll_lsp_events(app, ctx);
    }

    #[test]
    fn definitions_disambiguate_roots_filter_and_return_after_enter() {
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let first = dir.path().join("same.txt");
        let second = other.path().join("same.txt");
        std::fs::write(&first, "abc").unwrap();
        std::fs::write(&second, "🦀 café").unwrap();
        let ctx = WakerCtx::new();
        let mut app = app_with_folder(dir.path(), &ctx);
        let origin = app.documents.active_tab;
        let caret = Position::from_char(&app.buffer, 36);
        app.cursors = lux_core::multicursor::MultiCursor::new(Selection::cursor(caret));
        app.viewport.scroll_y = 33.0;
        let reply = Reply::new(
            &app,
            Kind::Definitions,
            Ok(vec![
                hit(&first, 0),
                hit(&first, 0),
                hit(&first, 1),
                hit(&second, 3),
            ]),
        );
        deliver(&mut app, &ctx, reply);
        let panel = app.ui.goto_anything.as_ref().unwrap();
        assert_eq!(panel.items.len(), 3);
        assert_ne!(panel.items[0].subtitle, panel.items[2].subtitle);
        press_key(&mut app, NamedKey::ArrowDown);
        ctx.drain_preview(&mut app);
        assert_eq!(app.documents.path.as_ref(), Some(&first));
        assert_eq!(app.cursors.primary().head.char, 1);
        type_str(
            &mut app,
            other.path().file_name().unwrap().to_str().unwrap(),
        );
        assert_eq!(app.ui.goto_anything.as_ref().unwrap().items.len(), 1);
        press_key(&mut app, NamedKey::Enter);
        ctx.drain_preview(&mut app);
        assert!(app.ui.goto_anything.is_none());
        assert_eq!(app.documents.path.as_ref(), Some(&second));
        assert_eq!(app.cursors.primary().head.char, 2);
        assert!(preview::transient(&app.documents).is_none());
        app.modifiers.alt = true;
        assert!(crate::lsp::handle_lsp_key(
            &mut app,
            &ctx,
            &KeyEvent {
                key: Key::Named(NamedKey::F(12)),
                text: None,
                state: ElementState::Pressed,
                repeat: false,
                physical: None,
            }
        ));
        assert_eq!(app.documents.active_tab, origin);
        assert_eq!(app.cursors.primary().head, caret);
        assert_eq!(app.viewport.scroll_y, 33.0);
    }

    #[test]
    fn references_cancel_pending_accept_when_selection_changes() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("a.txt");
        let second = dir.path().join("b.txt");
        std::fs::write(&first, "abc").unwrap();
        std::fs::write(&second, "def").unwrap();
        let ctx = WakerCtx::new();
        let mut app = app_with_folder(dir.path(), &ctx);
        let origin = app.documents.active_tab;
        let reply = Reply::new(
            &app,
            Kind::References,
            Ok(vec![hit(&first, 1), hit(&second, 2)]),
        );
        deliver(&mut app, &ctx, reply);
        press_key(&mut app, NamedKey::Enter);
        press_key(&mut app, NamedKey::ArrowDown);
        ctx.drain_preview(&mut app);
        assert_eq!(app.documents.path.as_ref(), Some(&second));
        assert_eq!(app.cursors.primary().head.char, 2);
        assert!(app.ui.goto_anything.is_some());
        press_key(&mut app, NamedKey::Escape);
        assert_eq!(app.documents.active_tab, origin);
        assert!(preview::transient(&app.documents).is_none());
    }

    #[test]
    fn single_definition_opens_directly_and_stale_or_failed_replies_do_not_jump() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("a.txt");
        std::fs::write(&first, "abc").unwrap();
        let ctx = WakerCtx::new();
        let mut app = app_with_folder(dir.path(), &ctx);
        let reply = Reply::new(&app, Kind::Definitions, Ok(vec![hit(&first, 1)]));
        app.buffer.insert(0, "x");
        deliver(&mut app, &ctx, reply);
        assert!(app.ui.goto_anything.is_none());
        for (result, message) in [
            (Ok(vec![]), "No references found"),
            (
                Err("offline".to_owned()),
                "Language navigation failed: offline",
            ),
        ] {
            let reply = Reply::new(&app, Kind::References, result);
            deliver(&mut app, &ctx, reply);
            assert_eq!(app.documents.message.as_deref(), Some(message));
            assert!(app.ui.goto_anything.is_none());
        }
        let reply = Reply::new(&app, Kind::Definitions, Ok(vec![hit(&first, 1)]));
        deliver(&mut app, &ctx, reply);
        ctx.drain_preview(&mut app);
        assert!(app.ui.goto_anything.is_none());
        assert_eq!(app.documents.path.as_ref(), Some(&first));
        assert_eq!(app.cursors.primary().head.char, 1);
        assert!(preview::transient(&app.documents).is_none());
    }
}
