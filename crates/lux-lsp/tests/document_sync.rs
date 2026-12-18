//! Wire-level regression tests using the scripted subprocess in tests/support.

use std::{path::Path, sync::Arc, time::Duration};

use async_lsp::lsp_types::{DidChangeTextDocumentParams, DidOpenTextDocumentParams, Position, Url};
use lux_lsp::{
    CharEdit, Diagnostics, DocumentSync, Hover, ServerSession, ServerSpec, ServerStatus,
};

const SPEC: ServerSpec = ServerSpec {
    language_id: "fake",
    command: env!("CARGO_BIN_EXE_lux-lsp-fake-server"),
    args: &[],
};

async fn running(session: &ServerSession, restarts: u32) {
    tokio::time::timeout(Duration::from_secs(10), async {
        let mut rx = session.watch();
        loop {
            {
                let state = rx.borrow_and_update();
                if state.restarts == restarts && state.status == ServerStatus::Running {
                    return;
                }
                assert!(!state.status.is_terminal(), "{:?}", state.status);
            }
            rx.changed().await.unwrap();
        }
    })
    .await
    .expect("server did not start");
}

async fn start(root: &Path) -> (Arc<ServerSession>, Arc<DocumentSync>, Url) {
    let session = Arc::new(ServerSession::spawn(SPEC, root.to_owned()));
    running(&session, 0).await;
    let sync = DocumentSync::new(session.clone());
    let uri = Url::from_file_path(root.join("test.txt")).unwrap();
    sync.open(uri.clone(), "fake", "😀a\r\nb".into()).unwrap();
    (session, sync, uri)
}

fn edit(sync: &DocumentSync, uri: &Url) {
    let changes = [
        CharEdit {
            start: 1,
            removed: 1,
            inserted: "é",
        },
        CharEdit {
            start: 4,
            removed: 1,
            inserted: "β",
        },
    ];
    assert_eq!(sync.edit(uri, &changes).unwrap(), 5);
}

// A request on the same connection fences all preceding notifications.
async fn fence(session: &Arc<ServerSession>, uri: &Url) {
    tokio::time::timeout(
        Duration::from_secs(5),
        Hover::new(session.clone()).hover(uri, Position::default()),
    )
    .await
    .unwrap()
    .unwrap()
    .unwrap();
}

#[tokio::test]
async fn negotiated_changes_use_utf16_or_full_text_and_ignore_old_clears() {
    for incremental in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        if incremental {
            std::fs::write(root.join("fake-lsp-incremental"), "").unwrap();
        }
        std::fs::write(root.join("fake-lsp-stale-diagnostics"), "").unwrap();
        let (session, sync, uri) = start(root).await;
        edit(&sync, &uri);
        fence(&session, &uri).await;
        let change: DidChangeTextDocumentParams =
            serde_json::from_slice(&std::fs::read(root.join("fake-lsp-change.json")).unwrap())
                .unwrap();
        assert_eq!(change.text_document.version, 1);
        let events = change.content_changes;
        if incremental {
            assert_eq!(events.len(), 2);
            let first = events[0].range.unwrap();
            assert_eq!(first.start, Position::new(0, 2));
            assert_eq!(first.end, Position::new(0, 3));
            assert_eq!(events[0].text, "é");
            assert_eq!(events[1].range.unwrap().start, Position::new(1, 0));
            assert_eq!(events[1].text, "β");
        } else {
            assert_eq!(events.len(), 1);
            assert!(events[0].range.is_none());
            assert_eq!(events[0].text, "😀é\r\nβ");
        }
        let diagnostics = Diagnostics::new(session.clone()).for_document(&uri);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "current");
        session.stop().await;
    }
}

#[tokio::test]
async fn cancelling_a_request_then_losing_the_server_preserves_unsaved_edits() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let (session, sync, uri) = start(root).await;
    let hover = Hover::new(session.clone());
    std::fs::write(root.join("fake-lsp-hover-delay-ms"), "500").unwrap();
    assert!(
        tokio::time::timeout(
            Duration::from_millis(50),
            hover.hover(&uri, Position::default())
        )
        .await
        .is_err()
    );
    std::fs::remove_file(root.join("fake-lsp-hover-delay-ms")).unwrap();
    edit(&sync, &uri);
    fence(&session, &uri).await;
    std::fs::write(root.join("fake-lsp-exit-during-hover"), "").unwrap();
    let failed = tokio::time::timeout(
        Duration::from_secs(5),
        hover.hover(&uri, Position::default()),
    )
    .await
    .unwrap();
    assert!(failed.is_err());
    running(&session, 1).await;
    fence(&session, &uri).await;
    let reopened: DidOpenTextDocumentParams =
        serde_json::from_slice(&std::fs::read(root.join("fake-lsp-open.json")).unwrap()).unwrap();
    assert_eq!(reopened.text_document.version, 1);
    assert_eq!(reopened.text_document.text, "😀é\r\nβ");
    session.stop().await;
}

#[tokio::test]
#[ignore = "requires clangd on PATH"]
async fn clangd_sees_an_unsaved_rename_after_an_emoji_and_crlf() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let path = root.join("source.cpp");
    let prefix = "// header\r\n/*😀*/ int ";
    let original = format!("{prefix}before = 42;\r\n");
    std::fs::write(&path, &original).unwrap();
    let uri = Url::from_file_path(path).unwrap();
    let session = Arc::new(ServerSession::spawn(
        ServerSpec {
            language_id: "cpp",
            command: "clangd",
            args: &["--background-index=false"],
        },
        root,
    ));
    running(&session, 0).await;
    let sync = DocumentSync::new(session.clone());
    sync.open(uri.clone(), "cpp", original).unwrap();
    sync.edit(
        &uri,
        &[CharEdit {
            start: prefix.chars().count(),
            removed: 6,
            inserted: "after",
        }],
    )
    .unwrap();
    let col = prefix.rsplit('\n').next().unwrap().encode_utf16().count() as u32;
    let result = tokio::time::timeout(
        Duration::from_secs(10),
        Hover::new(session.clone()).hover(&uri, Position::new(1, col + 1)),
    )
    .await
    .unwrap()
    .unwrap()
    .unwrap();
    assert!(result.text.contains("after"), "{:?}", result.text);
    session.stop().await;
}

#[tokio::test]
async fn manual_restart_replays_edits_and_bounds_server_logs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("fake-lsp-logs"), "").unwrap();
    let (session, sync, uri) = start(root).await;
    edit(&sync, &uri);
    fence(&session, &uri).await;
    assert!(!session.restart(Some(Path::new("./relative-command"))));
    assert!(session.restart(Some(Path::new(SPEC.command))));
    running(&session, 1).await;
    fence(&session, &uri).await;
    let reopened: DidOpenTextDocumentParams =
        serde_json::from_slice(&std::fs::read(root.join("fake-lsp-open.json")).unwrap()).unwrap();
    assert_eq!(reopened.text_document.text, "😀é\r\nβ");
    {
        let watch = session.watch();
        let state = watch.borrow();
        assert_eq!(state.logs.len(), 100);
        assert!(state.logs.back().unwrap().contains("104"));
        assert!(
            state
                .logs
                .iter()
                .all(|line| line.len() < 550 && !line.contains('\n'))
        );
    }
    session.stop().await;
}
