//! Starting language servers and binding open documents to them.
//!
//! A worker thread starts (or reuses) the server for a language and
//! project root, sends `didOpen`, and hands the session back to the UI
//! thread as [`LspEvent::SessionReady`]. Each server gets one
//! [`DocumentSync`] shared by every document it serves, and one thread that
//! forwards its diagnostics as they change (no polling, rule 5).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;

use lux_lsp::async_lsp::lsp_types::Url;
use lux_lsp::{DocumentSync, ServerRegistry, ServerSession, ServerStatus};

use super::{DiagnosticItem, LspEvent};

pub(crate) type Wake = Arc<dyn Fn() + Send + Sync>;

/// One running server and the change channel all its documents share.
#[derive(Clone)]
pub(crate) struct Server {
    pub(crate) session: Arc<ServerSession>,
    pub(crate) sync: Arc<DocumentSync>,
}

/// The server one open document talks to, and the name it has there.
#[derive(Clone)]
pub(crate) struct Binding {
    pub(crate) session: Arc<ServerSession>,
    pub(crate) sync: Arc<DocumentSync>,
    /// The document's canonical `file://` URL. Servers resolve symlinks
    /// (macOS `/var` is `/private/var`) and only analyze files under their
    /// canonical root, so every message about this document uses this name.
    pub(crate) server_url: Url,
    /// The project root as the app spells it, and as the server resolved
    /// it, so a location in a file that is not open yet maps back too.
    pub(crate) roots: Arc<(std::path::PathBuf, std::path::PathBuf)>,
}

/// Documents bound to a server, and documents whose server is starting.
#[derive(Default)]
pub(crate) struct Bindings {
    pub(crate) open: HashMap<Url, Binding>,
    pub(crate) pending: HashSet<Url>,
    /// One `DocumentSync` per running server, shared across its documents.
    pub(crate) servers: Arc<Mutex<Vec<Server>>>,
}

impl Bindings {
    pub(crate) fn get(&self, url: &Url) -> Option<&Binding> {
        self.open.get(url)
    }

    /// Sends `didClose` and forgets `url`.
    pub(crate) fn close(&mut self, url: &Url) {
        self.pending.remove(url);
        if let Some(binding) = self.open.remove(url) {
            let _ = binding.sync.close(&binding.server_url);
        }
    }

    /// The app's name for a URL a server sent (a diagnostic's document, a
    /// definition's location). An open document keeps its own name; a file
    /// under a project root gets the app's spelling of that root; anything
    /// else is returned unchanged.
    pub(crate) fn app_url(&self, server_url: &Url) -> Url {
        if let Some((url, _)) = self
            .open
            .iter()
            .find(|(_, binding)| &binding.server_url == server_url)
        {
            return url.clone();
        }
        let Ok(path) = server_url.to_file_path() else {
            return server_url.clone();
        };
        self.open
            .values()
            .find_map(|binding| {
                let (app_root, server_root) = binding.roots.as_ref();
                let rest = path.strip_prefix(server_root).ok()?;
                Url::from_file_path(app_root.join(rest)).ok()
            })
            .unwrap_or_else(|| server_url.clone())
    }
}

pub(crate) struct OpenRequest {
    pub(crate) registry: Arc<ServerRegistry>,
    pub(crate) servers: Arc<Mutex<Vec<Server>>>,
    pub(crate) sender: Sender<LspEvent>,
    pub(crate) wake: Wake,
    pub(crate) language: &'static str,
    pub(crate) root: std::path::PathBuf,
    pub(crate) command: Option<std::path::PathBuf>,
    pub(crate) url: Url,
    pub(crate) text: String,
}

/// Starts the server on a worker and opens the document there.
pub(crate) fn spawn_open(request: OpenRequest) {
    thread::Builder::new()
        .name("lux-lsp-spawn".into())
        .spawn(move || open_on_worker(request))
        .ok();
}

#[expect(clippy::disallowed_methods, reason = "runs on a worker thread")]
fn open_on_worker(request: OpenRequest) {
    let OpenRequest {
        registry,
        servers,
        sender,
        wake,
        language,
        root,
        command,
        url,
        text,
    } = request;
    // Resolved here, off the UI thread (rule 6).
    let canonical = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let roots = Arc::new((root.clone(), canonical(&root)));
    let root = roots.1.clone();
    let server_url = url
        .to_file_path()
        .ok()
        .and_then(|path| Url::from_file_path(canonical(&path)).ok())
        .unwrap_or_else(|| url.clone());
    let session =
        match lux_lsp::block_on(registry.get_or_start_with(language, &root, command.as_deref())) {
            Ok(session) => session,
            Err(error) => {
                let _ = sender.send(LspEvent::SessionFailed {
                    url,
                    message: format!("No {language} language server: {error}"),
                });
                wake();
                return;
            }
        };
    // `get_or_start` returns while the server is still initializing; a
    // `didOpen` sent then fails with "not connected".
    if let Err(reason) = wait_until_running(&session) {
        let _ = sender.send(LspEvent::SessionFailed {
            url,
            message: format!("{language} language server: {reason}"),
        });
        wake();
        return;
    }
    let server = server_for(&servers, &session, &sender, &wake);
    if !server.sync.is_open(&server_url)
        && let Err(error) = server.sync.open(server_url.clone(), language, text)
    {
        let _ = sender.send(LspEvent::SessionFailed {
            url,
            message: format!("{language} language server: {error}"),
        });
        wake();
        return;
    }
    let binding = Binding {
        session: server.session,
        sync: server.sync,
        server_url,
        roots,
    };
    let _ = sender.send(LspEvent::SessionReady { url, binding });
    wake();
}

/// Blocks this worker, on the session's state channel (no polling), until
/// the server answered `initialize`, or reports why it never will.
fn wait_until_running(session: &ServerSession) -> Result<(), String> {
    let mut state = session.watch();
    loop {
        let status = state.borrow_and_update().status.clone();
        match status {
            ServerStatus::Running => return Ok(()),
            ServerStatus::Failed { reason } => return Err(reason),
            ServerStatus::Stopped => return Err("stopped".into()),
            _ => {}
        }
        if lux_lsp::block_on(state.changed()).is_err() {
            return Err("stopped".into());
        }
    }
}

/// The shared handle for `session`, created with its diagnostics
/// forwarder the first time the server is seen.
fn server_for(
    servers: &Mutex<Vec<Server>>,
    session: &Arc<ServerSession>,
    sender: &Sender<LspEvent>,
    wake: &Wake,
) -> Server {
    let mut servers = servers.lock().expect("lsp servers poisoned");
    if let Some(found) = servers
        .iter()
        .find(|server| Arc::ptr_eq(&server.session, session))
    {
        return found.clone();
    }
    let server = Server {
        session: Arc::clone(session),
        sync: DocumentSync::new(Arc::clone(session)),
    };
    servers.push(server.clone());
    forward_diagnostics(Arc::clone(session), sender.clone(), Arc::clone(wake));
    server
}

/// Publishes every document's diagnostics each time the server changes
/// them, including an empty list when a document's problems are fixed.
fn forward_diagnostics(session: Arc<ServerSession>, sender: Sender<LspEvent>, wake: Wake) {
    thread::Builder::new()
        .name("lux-lsp-diagnostics".into())
        .spawn(move || {
            let mut updates = lux_lsp::Diagnostics::new(session).watch();
            // `lux-lsp` drops a document from the map when its list goes
            // empty, so a document that had problems and is now missing
            // gets an explicit empty update.
            let mut reported: HashSet<Url> = HashSet::new();
            loop {
                let snapshot = Arc::clone(&updates.borrow_and_update());
                let cleared: Vec<Url> = reported
                    .iter()
                    .filter(|url| !snapshot.contains_key(*url))
                    .cloned()
                    .collect();
                let updates_now = snapshot
                    .iter()
                    .map(|(url, list)| {
                        (url.clone(), list.iter().map(DiagnosticItem::from).collect())
                    })
                    .chain(cleared.into_iter().map(|url| (url, Vec::new())));
                for (url, diagnostics) in updates_now {
                    if diagnostics.is_empty() {
                        reported.remove(&url);
                    } else {
                        reported.insert(url.clone());
                    }
                    if sender
                        .send(LspEvent::DiagnosticsUpdated { url, diagnostics })
                        .is_err()
                    {
                        return;
                    }
                }
                wake();
                if lux_lsp::block_on(updates.changed()).is_err() {
                    return;
                }
            }
        })
        .ok();
}

/// The folder a document's server is started in: the open project, else
/// the file's own directory.
pub(crate) fn project_root(workspace: Option<&Path>, path: &Path) -> std::path::PathBuf {
    workspace
        .map(Path::to_path_buf)
        .or_else(|| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_project_root_wins_over_the_file_folder() {
        let file = Path::new("/work/repo/src/main.rs");
        assert_eq!(
            project_root(Some(Path::new("/work/repo")), file),
            Path::new("/work/repo")
        );
        assert_eq!(project_root(None, file), Path::new("/work/repo/src"));
    }

    #[test]
    fn closing_an_unknown_document_is_a_no_op() {
        let mut bindings = Bindings::default();
        let url = Url::parse("file:///tmp/a.rs").unwrap();
        bindings.pending.insert(url.clone());
        bindings.close(&url);
        assert!(bindings.pending.is_empty());
        assert!(bindings.get(&url).is_none());
    }
}
