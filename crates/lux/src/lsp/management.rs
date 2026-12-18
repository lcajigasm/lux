//! Server launch settings belong exclusively to the user's own settings
//! file. A project may never choose a program to execute on file open.
use std::path::{Path, PathBuf};

use lux_platform::PlatformContext;

use super::session;
use crate::app::App;

pub(super) struct Options {
    pub root: PathBuf,
    pub command: Option<PathBuf>,
}

pub(super) fn options(
    app: &App,
    language: &str,
    file: &Path,
    workspace: Option<&Path>,
) -> Result<Options, String> {
    let settings = app.ui.settings.config.lock().expect("settings poisoned");
    resolve(settings.user_settings(), language, file, workspace)
}

fn resolve(
    user: Option<&serde_json::Value>,
    language: &str,
    file: &Path,
    workspace: Option<&Path>,
) -> Result<Options, String> {
    let read = |key| -> Result<Option<PathBuf>, String> {
        let name = format!("lsp.{language}.{key}");
        let Some(value) = user.and_then(|config| config.get(&name)) else {
            return Ok(None);
        };
        let Some(value) = value.as_str() else {
            return Err(format!("{name} must be a path"));
        };
        if value.trim().is_empty() {
            return Ok(None);
        }
        let path = PathBuf::from(value);
        if !path.is_absolute() || value.contains('\0') {
            return Err(format!("{name} must be an absolute path"));
        }
        Ok(Some(path))
    };
    let command = read("command")?;
    let root = read("root")?
        .filter(|root| file.starts_with(root))
        .unwrap_or_else(|| session::project_root(workspace, file));
    Ok(Options { command, root })
}

pub(crate) fn restart(app: &mut App, ctx: &dyn PlatformContext) {
    let Some(file) = app
        .documents
        .path
        .clone()
        .filter(|path| super::lsp_language_for_path(path).is_some())
    else {
        super::actions::report_no_server(app);
        return;
    };
    let Some(server) = app.ui.lsp.session().filter(|s| !s.is_terminal()) else {
        if let Some(url) = app.ui.lsp.current_url.clone() {
            if app.ui.lsp.bindings.pending.contains(&url) {
                super::actions::report_no_server(app);
                return;
            }
            app.ui.lsp.bindings.close(&url);
        }
        super::sync_opened_document(app, ctx);
        return;
    };
    let language = server.language_id();
    let workspace = app
        .ui
        .sidebar
        .as_ref()
        .and_then(|s| s.workspace_root.as_deref());
    let message = match options(app, language, &file, workspace) {
        Err(err) => err,
        Ok(options) => {
            let root_changed = app
                .ui
                .lsp
                .current_url
                .as_ref()
                .and_then(|url| app.ui.lsp.bindings.get(url))
                .is_some_and(|b| b.roots.0 != options.root);
            if root_changed {
                if let Some(url) = app.ui.lsp.current_url.clone() {
                    app.ui.lsp.bindings.close(&url);
                    app.ui.lsp.update_problems(url, Vec::new());
                    crate::app::view_bind::set_buffer_diagnostics(app, Vec::new());
                }
                super::sync_opened_document(app, ctx);
                return;
            } else if server.restart(options.command.as_deref()) {
                format!("Restarting {language} language server")
            } else {
                "The language server is not running".into()
            }
        }
    };
    app.documents.message = Some(message);
    app.scheduler.invalidate_all();
}

pub(crate) fn logs(app: &mut App) {
    let Some(server) = app.ui.lsp.session() else {
        super::actions::report_no_server(app);
        return;
    };
    let watch = server.watch();
    let state = watch.borrow();
    let body = format!(
        "Language: {}\nCommand: {}\nRoot: {}\nStatus: {:?}\nRestarts: {}\n\n{}",
        server.language_id(),
        state.command,
        server.root().display(),
        state.status,
        state.restarts,
        state
            .logs
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    );
    drop(state);
    crate::git::open_text_tab(app, "Language Server Log", &body);
    app.scheduler.invalidate_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_absolute_executables_and_matching_roots_are_used() {
        let base = std::env::temp_dir();
        let executable = base.join("my language server");
        let root = base.join("project");
        let file = root.join("src/main.rs");
        let prefs = json!({"lsp.rust.command":executable,"lsp.rust.root":root});
        let launch = resolve(Some(&prefs), "rust", &file, None).unwrap();
        assert_eq!(launch.command, Some(executable));
        assert_eq!(launch.root, root);
        let other = base.join("another/main.rs");
        assert_eq!(
            resolve(Some(&prefs), "rust", &other, None).unwrap().root,
            other.parent().unwrap()
        );
        assert!(
            resolve(Some(&prefs), "c", &file, None)
                .unwrap()
                .command
                .is_none()
        );
        for command in ["./tools/server", "bin/clangd", "server --flag"] {
            assert!(
                resolve(
                    Some(&json!({"lsp.rust.command": command})),
                    "rust",
                    &file,
                    None
                )
                .is_err()
            );
        }
    }

    #[test]
    fn project_override_cannot_start_a_different_executable() {
        let dir = tempfile::tempdir().unwrap();
        let executable = dir.path().join("trusted");
        let project_file = dir.path().join("project.json");
        let user_file = dir.path().join("user.json");
        let file = dir.path().join("demo.c");
        std::fs::write(&user_file, json!({"lsp.c.command": executable}).to_string()).unwrap();
        std::fs::write(
            &project_file,
            json!({"lsp.c.command": dir.path().join("untrusted")}).to_string(),
        )
        .unwrap();
        let app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        {
            let mut config = app.ui.settings.config.lock().unwrap();
            config
                .set_layer_path(lux_config::layering::Layer::User, user_file)
                .unwrap();
            config
                .set_layer_path(lux_config::layering::Layer::Project, project_file)
                .unwrap();
        }
        let options = options(&app, "c", &file, None).unwrap();
        assert_eq!(options.command.as_ref(), Some(&executable));
    }
}
