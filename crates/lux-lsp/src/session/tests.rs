use std::sync::Arc;

use super::ServerSession;
use crate::discovery::ServerSpec;
use crate::sync::DocumentSync;

#[test]
fn opening_a_session_from_a_plain_thread_does_not_panic() {
    let spec = ServerSpec {
        language_id: "missing",
        command: "lux-lsp-not-installed",
        args: &[],
    };
    std::thread::spawn(move || {
        let session = Arc::new(ServerSession::spawn(spec, std::env::temp_dir()));
        let sync = DocumentSync::new(session.clone());
        drop(sync);
        crate::runtime::block_on(async move {
            let mut rx = session.watch();
            while !rx.borrow().status.is_terminal() {
                rx.changed().await.expect("state channel closed");
            }
        });
    })
    .join()
    .expect("lsp thread panicked");
}

#[test]
fn relative_root_fails_before_discovery_or_spawn() {
    let spec = ServerSpec {
        language_id: "missing",
        command: "lux-lsp-not-installed",
        args: &[],
    };
    let session = ServerSession::spawn(spec, ".".into());
    crate::runtime::block_on(async {
        let mut rx = session.watch();
        while !rx.borrow().status.is_terminal() {
            rx.changed().await.expect("state channel closed");
        }
        assert!(
            matches!(session.status(), super::ServerStatus::Failed { reason } if reason.contains("absolute path"))
        );
        assert!(rx.borrow().pid.is_none());
    });
}
