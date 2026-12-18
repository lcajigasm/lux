//! The app against a real `rust-analyzer` on `PATH`: open, diagnostics while
//! typing, hover, and go to definition within and across files. Ignored by default (run separately in CI);
//! run with `cargo test -p lux lsp::real_server_tests -- --ignored`.

use std::time::{Duration, Instant};

use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_platform::dialog::SaveDecision;

use crate::app::App;
use crate::document::Request;
use crate::document::tests::Context;

const LIB: &str = "pub mod util;\n\npub fn one() -> i32 {\n    1\n}\n\npub fn two() -> i32 {\n    one() + util::double(2)\n}\n";
const UTIL: &str = "/// Doubles a number.\npub fn double(x: i32) -> i32 {\n    x * 2\n}\n";

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/lib.rs"), LIB).unwrap();
    std::fs::write(dir.path().join("src/util.rs"), UTIL).unwrap();
    dir
}

/// Runs the background half of the event loop until `done` holds.
fn pump_until(app: &mut App, ctx: &Context, what: &str, mut done: impl FnMut(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(90);
    while !done(app) {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}; message={:?} current={:?} pending={:?} open={} all={:?} server={:?} active={:?}",
            app.documents.message,
            app.ui.lsp.current_url,
            app.ui.lsp.bindings.pending,
            app.ui.lsp.bindings.open.len(),
            app.ui
                .lsp
                .all_diagnostics
                .iter()
                .map(|(u, d)| (u.path().to_string(), d.len()))
                .collect::<Vec<_>>(),
            app.ui
                .lsp
                .session()
                .map(|s| lux_lsp::Diagnostics::new(s).all().len()),
            app.ui.lsp.diagnostics.len(),
        );
        ctx.wait_for_wake(Duration::from_secs(5));
        app.finish_document_operation(ctx);
        crate::ui_io::poll(app, ctx);
        crate::lsp::poll_lsp_events(app, ctx);
    }
}

/// Repeats a request until it lands: a server answers navigation with
/// nothing until it has indexed the project.
fn retry_until(
    app: &mut App,
    ctx: &Context,
    what: &str,
    mut send: impl FnMut(&mut App, &Context),
    mut done: impl FnMut(&App) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        send(app, ctx);
        let round = Instant::now() + Duration::from_secs(2);
        while Instant::now() < round {
            if done(app) {
                return;
            }
            ctx.wait_for_wake(Duration::from_millis(200));
            app.finish_document_operation(ctx);
            crate::ui_io::poll(app, ctx);
            crate::lsp::poll_lsp_events(app, ctx);
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
    }
}

fn caret_at(app: &mut App, char_idx: usize) {
    let head = Position::from_char(&app.buffer, char_idx);
    app.cursors = lux_core::multicursor::MultiCursor::new(Selection::cursor(head));
}

#[test]
#[ignore = "requires rust-analyzer on PATH -- not installed in CI, run manually"]
fn rust_analyzer_drives_diagnostics_and_definition_in_the_app() {
    let dir = project();
    let file = dir.path().join("src/lib.rs");
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());

    app.request_document(&ctx, Request::Open(Some(file.clone())));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "the session", |app| {
        app.ui.lsp.session().is_some()
    });

    // A syntax error typed into the buffer reaches the server as didChange;
    // rust-analyzer's parser reports it without waiting for cargo check.
    let end = app.buffer.rope().len_chars();
    caret_at(&mut app, end);
    app.insert_at_cursor("pub fn three( -> i32 { 3 }\n");
    let url = app.ui.lsp.server_url().unwrap();
    let sent = app
        .ui
        .lsp
        .sync()
        .and_then(|sync| sync.text(&url))
        .unwrap_or_default();
    assert!(
        sent.contains("fn three"),
        "didChange did not carry the edit: {sent:?}"
    );
    let error_line = LIB.lines().count() as u32;
    pump_until(&mut app, &ctx, "a diagnostic on the typed line", |app| {
        app.ui
            .lsp
            .diagnostics
            .iter()
            .any(|d| d.range.start.line == error_line)
    });

    // Removing it clears the squiggle (the server publishes an empty list).
    crate::input::dispatch::execute_keymap_command(&mut app, "undo", None, None);
    pump_until(&mut app, &ctx, "diagnostics to clear", |app| {
        app.ui.lsp.diagnostics.is_empty()
    });

    // Hover on a call to another file shows that function's doc comment.
    let double = LIB.find("double(").unwrap();
    caret_at(&mut app, double + 1);
    retry_until(
        &mut app,
        &ctx,
        "hover docs",
        |a, c| crate::lsp::request_hover(a, c),
        |app| {
            app.ui
                .lsp
                .hover_popup
                .as_ref()
                .is_some_and(|popup| popup.text.contains("Doubles a number"))
        },
    );

    // F12 on the call to `one()` jumps to its definition in the same file.
    let call = LIB.find("one()").unwrap();
    caret_at(&mut app, call + 1);
    let one_line = LIB.lines().position(|l| l.contains("fn one")).unwrap();
    retry_until(
        &mut app,
        &ctx,
        "the definition jump",
        |a, c| crate::lsp::goto_definition(a, c),
        |app| app.cursors.primary().head.line == one_line,
    );

    // F12 on `double` opens `util.rs` through the document worker and lands
    // on its definition.
    let double = LIB.find("double(").unwrap();
    caret_at(&mut app, double + 1);
    let util = dir.path().join("src/util.rs");
    retry_until(
        &mut app,
        &ctx,
        "the cross-file jump",
        |a, c| crate::lsp::goto_definition(a, c),
        |app| {
            app.documents.path.as_deref() == Some(util.as_path())
                && app.cursors.primary().head.line == 1
        },
    );
}

fn format_round_trip(file: std::path::PathBuf, original: &str, expected: &str) {
    std::fs::write(&file, original).unwrap();
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.request_document(&ctx, Request::Open(Some(file.clone())));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "language server startup", |app| {
        app.ui.lsp.session().is_some()
    });
    let server = app.ui.lsp.sync().unwrap();
    let url = app.ui.lsp.server_url().unwrap();
    retry_until(
        &mut app,
        &ctx,
        "document formatting",
        |app, ctx| crate::lsp::format_document(app, ctx),
        |app| app.buffer.text() != original,
    );
    let formatted = app.buffer.text();
    assert!(formatted.contains(expected), "{formatted:?}");
    assert_eq!(server.text(&url).as_deref(), Some(formatted.as_str()));
    assert!(app.undo_step());
    assert_eq!(app.buffer.text(), original);
    assert_eq!(server.text(&url).as_deref(), Some(original));
    assert!(app.redo_step());
    assert_eq!(app.buffer.text(), formatted);
    assert_eq!(server.text(&url).as_deref(), Some(formatted.as_str()));
    assert_eq!(std::fs::read_to_string(file).unwrap(), original);
    lux_lsp::block_on(app.ui.lsp.registry.stop_all());
}

#[test]
#[ignore = "requires rust-analyzer and rustfmt on PATH"]
fn rust_analyzer_formats_and_undoes_in_the_app() {
    let dir = project();
    format_round_trip(
        dir.path().join("src/lib.rs"),
        "pub fn answer()->i32{42}\n",
        "pub fn answer() -> i32 {",
    );
}

#[test]
#[ignore = "requires clangd on PATH"]
fn clangd_formats_and_undoes_in_the_app() {
    let dir = tempfile::tempdir().unwrap();
    format_round_trip(
        dir.path().join("main.c"),
        "int answer(void){return 42;}\n",
        "int answer(void) {",
    );
}

#[test]
#[ignore = "requires clangd on PATH"]
fn clangd_navigates_definitions_and_all_references() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("calls.c");
    let source = "int one(void) { return 1; }\nint two(void) { return one() + one(); }\n";
    std::fs::write(&file, source).unwrap();
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.request_document(&ctx, Request::Open(Some(file)));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "language server startup", |app| {
        app.ui.lsp.session().is_some()
    });
    let call = source.find("one()").unwrap() + 1;
    caret_at(&mut app, call);
    retry_until(
        &mut app,
        &ctx,
        "clangd definition",
        |app, ctx| crate::lsp::goto_definition(app, ctx),
        |app| app.cursors.primary().head.char == 4,
    );
    crate::lsp::navigation::back(&mut app);
    assert_eq!(app.cursors.primary().head.char, call);
    crate::lsp::find_references(&mut app, &ctx);
    pump_until(&mut app, &ctx, "clangd references", |app| {
        app.ui.goto_anything.is_some()
    });
    let panel = app.ui.goto_anything.as_ref().unwrap();
    let mut positions = panel
        .items
        .iter()
        .map(|item| (item.line.unwrap(), item.col.unwrap()))
        .collect::<Vec<_>>();
    positions.sort_unstable();
    assert_eq!(positions, vec![(1, 5), (2, 24), (2, 32)]);
    crate::goto::close(&mut app);
    assert_eq!(app.cursors.primary().head.char, call);
    lux_lsp::block_on(app.ui.lsp.registry.stop_all());
}

#[test]
#[ignore = "requires clangd on PATH"]
fn clangd_supplies_independent_annotations_without_mutating_the_selection() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("calls.c");
    let source = "int add(int first, int second) { return first + second; }\nint main(void) { return add(42, 17); }\n";
    std::fs::write(&file, source).unwrap();
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.request_document(&ctx, Request::Open(Some(file)));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "language server startup", |app| {
        app.ui.lsp.session().is_some()
    });
    let call = source.find("17)").unwrap();
    caret_at(&mut app, call);
    let selection = app.cursors.primary();
    app.ui.lsp.annotations.configure(&serde_json::json!({
        "experimental.signatureHelp": true,
        "experimental.inlayHints": true,
        "experimental.semanticTokens": true
    }));
    app.ui
        .lsp
        .refresh_annotations(&ctx, &app.buffer, selection.head, 0..3);
    pump_until(
        &mut app,
        &ctx,
        "signature, inlays and semantic tokens",
        |app| {
            let annotations = &app.ui.lsp.annotations;
            annotations
                .signature
                .as_ref()
                .is_some_and(|s| s.contains("second"))
                && annotations
                    .hints
                    .get(&1)
                    .is_some_and(|s| s.contains("first"))
                && annotations.scope(4) == Some("function")
        },
    );
    let signature = app.ui.lsp.annotations.signature.as_deref().unwrap();
    assert!(
        signature
            .split_once("  ·  ")
            .is_some_and(|(active, _)| active.contains("second")),
        "expected second active parameter in {signature:?}"
    );
    assert_eq!(app.buffer.text(), source);
    assert_eq!(app.cursors.primary(), selection);
    app.buffer.insert(0, " ");
    app.ui
        .lsp
        .refresh_annotations(&ctx, &app.buffer, selection.head, 0..3);
    assert!(app.ui.lsp.annotations.signature.is_none());
    assert!(app.ui.lsp.annotations.hints.is_empty());
    assert!(app.ui.lsp.annotations.scope(4).is_none());
    lux_lsp::block_on(app.ui.lsp.session().unwrap().stop());
}

#[test]
#[ignore = "requires clangd on PATH"]
fn clangd_restarts_with_dirty_buffers_and_opens_a_log_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("before.c");
    let source = "int a = 1;\n";
    std::fs::write(&file, source).unwrap();
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.request_document(&ctx, Request::Open(Some(file.clone())));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "language server startup", |app| {
        app.ui.lsp.session().is_some()
    });
    let session = app.ui.lsp.session().unwrap();
    caret_at(&mut app, source.len());
    app.insert_at_cursor("int second = 2;\n");
    super::management::restart(&mut app, &ctx);
    let mut state = session.watch();
    lux_lsp::block_on(async {
        state
            .wait_for(|s| {
                s.restarts >= 1 && s.status == lux_lsp::ServerStatus::Running
                    || s.status.is_terminal()
            })
            .await
            .unwrap()
            .status
            .clone()
    });
    assert_eq!(session.status(), lux_lsp::ServerStatus::Running);
    let uri = app.ui.lsp.server_url().unwrap();
    let hover = lux_lsp::block_on(
        lux_lsp::Hover::new(session.clone())
            .hover(&uri, lux_lsp::async_lsp::lsp_types::Position::new(1, 5)),
    )
    .unwrap()
    .unwrap();
    assert!(hover.text.contains("second"));
    assert_eq!(std::fs::read_to_string(file).unwrap(), source);
    super::management::logs(&mut app);
    assert!(app.buffer.text().contains("Command: clangd"));
    assert!(app.buffer.text().contains("Restarts: 1"));
    lux_lsp::block_on(session.stop());
}

#[test]
#[ignore = "requires gopls and Go"]
fn gopls_rename_reviews_two_files_and_undoes_in_one_step() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.go");
    let b = dir.path().join("b.go");
    let source = "package sample\n\nfunc Original() int { return 1 }\n";
    let other = "package sample\n\nfunc Caller() int { return Original() }\n";
    std::fs::write(
        dir.path().join("go.mod"),
        "module example.com/sample\n\ngo 1.21\n",
    )
    .unwrap();
    verify_rename(a, b, source, other, "Original");
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn rust_analyzer_rename_reviews_two_files_and_undoes_in_one_step() {
    let dir = project();
    verify_rename(
        dir.path().join("src/lib.rs"),
        dir.path().join("src/util.rs"),
        LIB,
        UTIL,
        "double",
    );
}

fn verify_rename(
    a: std::path::PathBuf,
    b: std::path::PathBuf,
    source: &str,
    other: &str,
    symbol: &str,
) {
    std::fs::write(&a, source).unwrap();
    std::fs::write(&b, other).unwrap();
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.request_document(&ctx, Request::Open(Some(a.clone())));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "start rename server", |app| {
        app.ui.lsp.session().is_some()
    });
    caret_at(&mut app, source.find(symbol).unwrap() + 1);
    if a.extension().is_some_and(|ext| ext == "rs") {
        // initialize can complete before rust-analyzer has indexed util.rs.
        // Require a resolved cross-file symbol before sending the one rename.
        retry_until(
            &mut app,
            &ctx,
            "the Rust rename target",
            |a, c| crate::lsp::request_hover(a, c),
            |a| {
                a.ui.lsp
                    .hover_popup
                    .as_ref()
                    .is_some_and(|p| p.text.contains("Doubles a number"))
            },
        );
        app.ui.lsp.hover_popup = None;
    }
    assert!(!super::workspace::request(&mut app, &ctx, Some("2 bad")));
    for confirm in [false, true] {
        assert!(super::workspace::request(&mut app, &ctx, Some("Updated")));
        pump_until(&mut app, &ctx, "rename preview", |app| {
            app.ui.command_palette.is_some()
                || !app
                    .documents
                    .message
                    .as_deref()
                    .is_some_and(|s| s.starts_with("Preparing workspace"))
        });
        let Some(review) = app
            .ui
            .command_palette
            .as_ref()
            .and_then(|p| p.review.as_ref())
        else {
            panic!("No review: {:?}", app.documents.message)
        };
        assert_eq!(review.rows.len(), 3, "{:?}", review.rows);
        if confirm {
            super::workspace::accept(&mut app, &ctx);
            app.ui.command_palette = None;
            pump_until(&mut app, &ctx, "apply edit", |app| {
                app.documents.message.as_deref() != Some("Checking reviewed files…")
            });
        } else {
            assert_eq!(app.buffer.text(), source);
        }
        app.ui.command_palette = None;
    }
    assert_eq!(app.buffer.text(), source.replace(symbol, "Updated"));
    let sibling = |app: &App| {
        app.documents
            .entries
            .iter()
            .find(|e| e.path.as_ref() == Some(&b))
            .unwrap()
            .buffer
            .text()
    };
    assert_eq!(sibling(&app), other.replace(symbol, "Updated"));
    assert!(app.undo_step());
    assert_eq!(app.buffer.text(), source);
    assert_eq!(sibling(&app), other);
    assert!(app.redo_step());
    assert_eq!(sibling(&app), other.replace(symbol, "Updated"));
    assert_eq!(std::fs::read_to_string(a).unwrap(), source);
    assert_eq!(std::fs::read_to_string(&b).unwrap(), other);
    lux_lsp::block_on(app.ui.lsp.registry.stop_all());
}

#[test]
#[ignore = "requires clangd on PATH"]
fn clangd_quick_fix_keeps_the_file_unsaved_and_undoable() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("quick.c");
    let source = "int answer(void) { return 12 }\n";
    std::fs::write(&file, source).unwrap();
    let ctx = Context::new(None, None, SaveDecision::Discard);
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.request_document(&ctx, Request::Open(Some(file.clone())));
    ctx.complete(&mut app);
    pump_until(&mut app, &ctx, "diagnostic with a fix", |app| {
        !app.ui.lsp.diagnostics.is_empty()
    });
    let column = app.ui.lsp.diagnostics[0].range.start.character as usize;
    caret_at(&mut app, column);
    super::workspace::request(&mut app, &ctx, None);
    pump_until(&mut app, &ctx, "quick fix", |app| {
        app.ui.command_palette.is_some()
            || !app
                .documents
                .message
                .as_deref()
                .is_some_and(|s| s.starts_with("Preparing workspace"))
    });
    assert!(
        app.ui.command_palette.is_some(),
        "{:?}",
        app.documents.message
    );
    super::workspace::accept(&mut app, &ctx);
    app.ui.command_palette = None;
    pump_until(&mut app, &ctx, "apply edit", |app| {
        app.documents.message.as_deref() != Some("Checking reviewed files…")
    });
    app.ui.command_palette = None;
    assert!(
        app.buffer.text().contains("12;"),
        "{:?}",
        app.documents.message
    );
    assert!(app.undo_step());
    assert_eq!(app.buffer.text(), source);
    assert!(app.redo_step());
    assert_eq!(std::fs::read_to_string(file).unwrap(), source);
    lux_lsp::block_on(app.ui.lsp.registry.stop_all());
}
