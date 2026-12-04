//! The app against a real `rust-analyzer` on `PATH`: open, diagnostics while
//! typing, hover, and go to definition within and across files. Ignored by default (not installed in CI);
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
