//! Exercise the real session and synchronization state with controlled LSP replies.
use async_lsp::lsp_types::{Url, WorkspaceEdit};
use lux_lsp::{
    ApplyError, CodeActions, DocumentSync, Rename, RenameApplyError, ServerSession, ServerSpec,
    ServerStatus, SyncError, preview_rename,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};

#[tokio::test]
async fn stale_or_invalid_second_target_never_mutates_first() {
    let dir = tempfile::tempdir().unwrap();
    let session = Arc::new(ServerSession::spawn(
        ServerSpec {
            language_id: "fake",
            command: env!("CARGO_BIN_EXE_lux-lsp-fake-server"),
            args: &[],
        },
        dir.path().to_owned(),
    ));
    let mut watch = session.watch();
    tokio::time::timeout(
        Duration::from_secs(30),
        watch.wait_for(|s| s.status == ServerStatus::Running),
    )
    .await
    .unwrap()
    .unwrap();
    let sync = DocumentSync::new(session.clone());
    let actions = CodeActions::new(session.clone());
    let rename = Rename::new(session);
    let a = Url::from_file_path(dir.path().join("a.rs")).unwrap();
    let b = Url::from_file_path(dir.path().join("b.rs")).unwrap();
    for uri in [&a, &b] {
        sync.open(uri.clone(), "rust", "😀".into()).unwrap();
    }
    let change = |v: i32, column: u32| -> WorkspaceEdit {
        let insertion = |c: u32, t: &str| json!({"range":{"start":{"line":0,"character":c},"end":{"line":0,"character":c}},"newText":t});
        serde_json::from_value(json!({"documentChanges":[
            {"textDocument":{"uri":a,"version":0},"edits":[insertion(0,"one"),insertion(0,"two")]},
            {"textDocument":{"uri":b,"version":v},"edits":[insertion(column,"!")] }
        ]}))
        .unwrap()
    };
    let stale = change(1, 2);
    assert!(matches!(
        actions.apply(&sync, &stale),
        Err(ApplyError::Sync(SyncError::StaleVersion(_)))
    ));
    assert!(matches!(
        rename.apply(&sync, &preview_rename(&stale), &[0, 1, 2].into()),
        Err(RenameApplyError::Sync(SyncError::StaleVersion(_)))
    ));
    assert!(matches!(
        actions.apply(&sync, &change(0, 1)),
        Err(ApplyError::Sync(SyncError::InvalidRange(_)))
    ));
    assert_eq!(sync.text(&a).unwrap(), "😀");
    assert_eq!(sync.text(&b).unwrap(), "😀");
    actions.apply(&sync, &change(0, 2)).unwrap();
    assert_eq!(sync.text(&a).unwrap(), "onetwo😀");
    assert_eq!(sync.text(&b).unwrap(), "😀!");
    assert!(actions.apply(&sync, &change(0, 2)).is_err());
}
