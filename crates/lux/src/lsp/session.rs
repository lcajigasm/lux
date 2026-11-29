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
use lux_lsp::{DocumentSync, ServerRegistry, ServerSession};

use super::{DiagnosticItem, LspEvent};

pub(crate) type Wake = Arc<dyn Fn() + Send + Sync>;

/// The server and change channel one open document talks to.
#[derive(Clone)]
pub(crate) struct Binding {
    pub(crate) session: Arc<ServerSession>,
    pub(crate) sync: Arc<DocumentSync>,
}

/// Documents bound to a server, and documents whose server is starting.
#[derive(Default)]
pub(crate) struct Bindings {
    pub(crate) open: HashMap<Url, Binding>,
    pub(crate) pending: HashSet<Url>,
    /// One `DocumentSync` per running server, shared across its documents.
    pub(crate) servers: Arc<Mutex<Vec<Binding>>>,
}

impl Bindings {
    pub(crate) fn get(&self, url: &Url) -> Option<&Binding> {
        self.open.get(url)
    }

    /// Sends `didClose` and forgets `url`.
    pub(crate) fn close(&mut self, url: &Url) {
        self.pending.remove(url);
        if let Some(binding) = self.open.remove(url) {
            let _ = binding.sync.close(url);
        }
    }
}

pub(crate) struct OpenRequest {
    pub(crate) registry: Arc<ServerRegistry>,
    pub(crate) servers: Arc<Mutex<Vec<Binding>>>,
    pub(crate) sender: Sender<LspEvent>,
    pub(crate) wake: Wake,
    pub(crate) language: &'static str,
    pub(crate) root: std::path::PathBuf,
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

fn open_on_worker(request: OpenRequest) {
    let OpenRequest {
        registry,
        servers,
        sender,
        wake,
        language,
        root,
        url,
        text,
    } = request;
    let session = match lux_lsp::block_on(registry.get_or_start(language, &root)) {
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
    let binding = server_binding(&servers, &session, &sender, &wake);
    if !binding.sync.is_open(&url)
        && let Err(error) = binding.sync.open(url.clone(), language, text)
    {
        let _ = sender.send(LspEvent::SessionFailed {
            url,
            message: format!("{language} language server: {error}"),
        });
        wake();
        return;
    }
    let _ = sender.send(LspEvent::SessionReady { url, binding });
    wake();
}

/// The shared binding for `session`, created with its diagnostics
/// forwarder the first time the server is seen.
fn server_binding(
    servers: &Mutex<Vec<Binding>>,
    session: &Arc<ServerSession>,
    sender: &Sender<LspEvent>,
    wake: &Wake,
) -> Binding {
    let mut servers = servers.lock().expect("lsp servers poisoned");
    if let Some(found) = servers
        .iter()
        .find(|binding| Arc::ptr_eq(&binding.session, session))
    {
        return found.clone();
    }
    let binding = Binding {
        session: Arc::clone(session),
        sync: DocumentSync::new(Arc::clone(session)),
    };
    servers.push(binding.clone());
    forward_diagnostics(Arc::clone(session), sender.clone(), Arc::clone(wake));
    binding
}

/// Publishes every document's diagnostics each time the server changes
/// them, including an empty list when a document's problems are fixed.
fn forward_diagnostics(session: Arc<ServerSession>, sender: Sender<LspEvent>, wake: Wake) {
    thread::Builder::new()
        .name("lux-lsp-diagnostics".into())
        .spawn(move || {
            let mut updates = lux_lsp::Diagnostics::new(session).watch();
            loop {
                let snapshot = Arc::clone(&updates.borrow_and_update());
                for (url, diagnostics) in snapshot.iter() {
                    let items = diagnostics.iter().map(DiagnosticItem::from).collect();
                    if sender
                        .send(LspEvent::DiagnosticsUpdated {
                            url: url.clone(),
                            diagnostics: items,
                        })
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
