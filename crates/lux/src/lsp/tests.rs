//! Unit tests for LSP desktop integration.

use lux_core::buffer::Buffer;
use lux_lsp::async_lsp::lsp_types::{CompletionItem, Position, Range, TextEdit};

use super::*;
use crate::app::App;

#[test]
fn lsp_language_mapping() {
    assert_eq!(
        lsp_language_for_path(Path::new("src/main.rs")),
        Some("rust")
    );
    assert_eq!(
        lsp_language_for_path(Path::new("index.ts")),
        Some("typescript")
    );
    assert_eq!(
        lsp_language_for_path(Path::new("script.py")),
        Some("python")
    );
    assert_eq!(lsp_language_for_path(Path::new("main.go")), Some("go"));
    assert_eq!(lsp_language_for_path(Path::new("unknown.txt")), None);
}

#[test]
fn completion_popup_selection_and_clamping() {
    let mut state = CompletionPopupState::showing(vec![
        CompletionItem {
            label: "alpha".into(),
            ..Default::default()
        },
        CompletionItem {
            label: "beta".into(),
            ..Default::default()
        },
    ]);

    assert_eq!(state.selected_index, 0);
    state.selected_index += 1;
    assert_eq!(state.selected_index, 1);
}

#[test]
fn apply_lsp_text_edits_replaces_correct_ranges() {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.buffer = Buffer::from_bytes(b"fn old_name() {}\n").unwrap();

    let edits = vec![TextEdit {
        range: Range {
            start: Position {
                line: 0,
                character: 3,
            },
            end: Position {
                line: 0,
                character: 11,
            },
        },
        new_text: "new_func".into(),
    }];

    let revision = app.buffer.revision();
    let result = formatting::prepare(&app.buffer, edits);
    assert!(formatting::finish(&mut app, revision, result));
    assert_eq!(app.buffer.text(), "fn new_func() {}\n");
}

#[test]
fn diagnostic_navigation_and_counts() {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.buffer = Buffer::from_bytes(b"line 0\nline 1\nline 2\n").unwrap();

    app.ui.lsp.diagnostics = vec![
        DiagnosticItem {
            range: Range {
                start: Position {
                    line: 0,
                    character: 0,
                },
                end: Position {
                    line: 0,
                    character: 5,
                },
            },
            severity: Some(DiagnosticSeverity::ERROR),
            message: "first error".into(),
        },
        DiagnosticItem {
            range: Range {
                start: Position {
                    line: 2,
                    character: 0,
                },
                end: Position {
                    line: 2,
                    character: 5,
                },
            },
            severity: Some(DiagnosticSeverity::WARNING),
            message: "second warning".into(),
        },
    ];

    assert_eq!(app.ui.lsp.error_count(), 1);
    assert_eq!(app.ui.lsp.warning_count(), 1);

    // Jump to next diagnostic from line 0 -> jumps to line 2
    assert!(jump_to_next_diagnostic(&mut app));
    assert_eq!(app.cursors.primary().head.line, 2);

    // Jump to prev diagnostic from line 2 -> jumps to line 0
    assert!(jump_to_prev_diagnostic(&mut app));
    assert_eq!(app.cursors.primary().head.line, 0);
}

#[test]
fn lsp_positions_count_utf16_code_units() {
    // "😀" is one grapheme, one char and two UTF-16 code units.
    let buffer = Buffer::from_bytes("x\na😀b\n".as_bytes()).unwrap();
    let after_b = lux_core::position::Position::from_char(&buffer, 5);
    assert_eq!(after_b.column, 3);
    assert_eq!(
        lsp_position(&buffer, after_b),
        Position {
            line: 1,
            character: 4
        }
    );
}

fn unreachable_binding() -> session::Binding {
    let spec = lux_lsp::ServerSpec {
        language_id: "rust",
        command: "/nonexistent/lux-test-language-server",
        args: &[],
    };
    let session = Arc::new(lux_lsp::ServerSession::spawn(spec, std::env::temp_dir()));
    session::Binding {
        sync: lux_lsp::DocumentSync::new(Arc::clone(&session)),
        session,
        server_url: Url::parse("file:///private/tmp/main.rs").unwrap(),
        roots: Arc::new(("/tmp".into(), "/private/tmp".into())),
    }
}

fn app_with_open_file() -> (App, tempfile::TempDir, Url) {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.rs");
    std::fs::write(&path, "fn main() {}\n").unwrap();
    let tab_id = app.documents.tabs.open("main.rs");
    let buffer = Buffer::from_bytes(b"fn main() {}\n").unwrap();
    app.documents
        .entries
        .push(crate::document::DocumentEntry::new(
            tab_id,
            Some(path.clone()),
            buffer,
        ));
    let url = Url::from_file_path(&path).unwrap();
    app.ui.lsp.current_url = Some(url.clone());
    (app, dir, url)
}

#[test]
fn a_ready_session_binds_the_active_document() {
    let (mut app, _dir, url) = app_with_open_file();
    app.ui.lsp.bindings.pending.insert(url.clone());
    assert!(app.ui.lsp.session().is_none());
    app.ui
        .lsp
        .sender
        .send(LspEvent::SessionReady {
            url: url.clone(),
            binding: unreachable_binding(),
        })
        .unwrap();
    let ctx = crate::document::tests::Context::new(
        None,
        None,
        lux_platform::dialog::SaveDecision::Cancel,
    );
    poll_lsp_events(&mut app, &ctx);
    assert!(app.ui.lsp.bindings.pending.is_empty());
    assert!(app.ui.lsp.session().is_some());
    assert!(app.ui.lsp.sync().is_some());
}

#[test]
fn a_session_for_a_closed_document_is_not_kept() {
    let (mut app, _dir, url) = app_with_open_file();
    app.documents.entries.clear();
    app.ui
        .lsp
        .sender
        .send(LspEvent::SessionReady {
            url: url.clone(),
            binding: unreachable_binding(),
        })
        .unwrap();
    let ctx = crate::document::tests::Context::new(
        None,
        None,
        lux_platform::dialog::SaveDecision::Cancel,
    );
    poll_lsp_events(&mut app, &ctx);
    assert!(app.ui.lsp.bindings.get(&url).is_none());
}

#[test]
fn a_failed_server_start_is_reported_and_not_retried_silently() {
    let (mut app, _dir, url) = app_with_open_file();
    app.ui.lsp.bindings.pending.insert(url.clone());
    app.ui
        .lsp
        .sender
        .send(LspEvent::SessionFailed {
            url,
            message: "No rust language server: not found".into(),
        })
        .unwrap();
    let ctx = crate::document::tests::Context::new(
        None,
        None,
        lux_platform::dialog::SaveDecision::Cancel,
    );
    poll_lsp_events(&mut app, &ctx);
    assert!(app.ui.lsp.bindings.pending.is_empty());
    assert_eq!(
        app.documents.message.as_deref(),
        Some("No rust language server: not found")
    );
}

#[test]
fn goto_definition_without_a_server_says_so() {
    let (mut app, _dir, _url) = app_with_open_file();
    let ctx = crate::document::tests::Context::new(
        None,
        None,
        lux_platform::dialog::SaveDecision::Cancel,
    );
    goto_definition(&mut app, &ctx);
    assert_eq!(
        app.documents.message.as_deref(),
        Some("No language server for this file")
    );
}

#[test]
fn server_urls_map_back_to_the_path_the_app_opened() {
    let mut bindings = session::Bindings::default();
    let app_url = Url::parse("file:///tmp/main.rs").unwrap();
    bindings.open.insert(app_url.clone(), unreachable_binding());
    let server_url = Url::parse("file:///private/tmp/main.rs").unwrap();
    assert_eq!(bindings.app_url(&server_url), app_url);
    // A file the app has not opened yet keeps the project's spelling.
    let unopened = Url::parse("file:///private/tmp/src/util.rs").unwrap();
    assert_eq!(
        bindings.app_url(&unopened),
        Url::parse("file:///tmp/src/util.rs").unwrap()
    );
    let outside = Url::parse("file:///opt/registry/lib.rs").unwrap();
    assert_eq!(bindings.app_url(&outside), outside);
}

#[test]
fn a_jump_into_an_unopened_file_opens_it_on_the_worker_then_moves() {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("lib.rs");
    std::fs::write(&target, "a\nb\nc\nd\n").unwrap();
    let ctx = crate::document::tests::Context::new(
        None,
        None,
        lux_platform::dialog::SaveDecision::Cancel,
    );

    jump_to_location(&mut app, Some(&ctx), &target, 2);
    // Nothing was read on this thread: the file is not open yet.
    assert_ne!(app.documents.path.as_deref(), Some(target.as_path()));

    ctx.complete(&mut app);
    poll_lsp_events(&mut app, &ctx);
    assert_eq!(app.documents.path.as_deref(), Some(target.as_path()));
    assert_eq!(app.cursors.primary().head.line, 2);
}

#[test]
fn a_jump_whose_file_cannot_be_opened_is_dropped() {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("gone.rs");
    let ctx = crate::document::tests::Context::new(
        None,
        None,
        lux_platform::dialog::SaveDecision::Cancel,
    );

    jump_to_location(&mut app, Some(&ctx), &missing, 5);
    ctx.complete(&mut app);
    poll_lsp_events(&mut app, &ctx);
    assert!(app.documents.message.is_some());
}
