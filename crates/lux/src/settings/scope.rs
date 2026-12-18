//! Document settings. Only formatting and display preferences may come from
//! the project. A folder can never choose a command, plugin or shell.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use lux_config::editorconfig::{self, IndentSize, IndentStyle};
use lux_config::layering::{jsonc, validate};
use serde_json::{Value, json};

use crate::app::App;
use crate::latest_worker::LatestWorker;

#[derive(Default)]
pub(super) struct State {
    owner: Arc<()>,
    pending: Option<Pending>,
    active: Option<Target>,
}

#[derive(Clone, PartialEq, Eq)]
struct Target {
    path: PathBuf,
    root: Option<PathBuf>,
    language: String,
}

type Response = Arc<Mutex<Option<Result<[Value; 4], String>>>>;

struct Pending {
    target: Target,
    result: Response,
}

struct Job {
    owner: Arc<()>,
    request: Pending,
    project: Value,
    wake: Option<Arc<dyn Fn() + Send + Sync>>,
}

static WORKER: LatestWorker<Job> = LatestWorker::keyed(
    "lux-document-settings",
    |job| {
        let result = read_layers(&job.request.target, job.project);
        *job.request.result.lock().unwrap() = Some(result);
        if let Some(wake) = job.wake {
            wake();
        }
    },
    |a, b| Arc::ptr_eq(&a.owner, &b.owner),
);

pub(crate) fn is_override(path: &Path) -> bool {
    path.ends_with(".editorconfig")
        || path.ends_with(".lux/settings.json")
        || path.parent().is_some_and(|p| p.ends_with(".lux/languages"))
}

fn target(app: &App) -> Option<Target> {
    let path = app.documents.path.clone()?;
    let root = app
        .ui
        .project
        .workspace
        .as_ref()
        .and_then(|ws| ws.root_for_path(&path))
        .map(|r| r.path.clone())
        .or_else(|| app.workspace_root().filter(|root| path.starts_with(root)));
    let language = crate::status_bar::language_name(app.documents.language()).to_ascii_lowercase();
    Some(Target {
        path,
        root,
        language,
    })
}

/// A fresh response slot per request makes superseded reads unreachable.
pub(crate) fn start(app: &mut App) {
    let next = target(app);
    let state = &mut app.ui.settings.scope;
    state.pending = None;
    if state.active != next {
        state.active = next.clone();
        apply(app, Default::default());
    }
    let Some(target) = next else { return };
    let project = app
        .ui
        .project
        .workspace
        .as_ref()
        .filter(|ws| ws.root_for_path(&target.path).is_some())
        .map(|ws| Value::Object(ws.settings().clone()))
        .unwrap_or_default();
    let result = Arc::default();
    let request = Pending {
        target: target.clone(),
        result: Arc::clone(&result),
    };
    app.ui.settings.scope.pending = Some(Pending { target, result });
    WORKER.submit(Job {
        owner: app.ui.settings.scope.owner.clone(),
        request,
        project,
        wake: app.ui.dialogs.jobs.waker(),
    });
}

pub(super) fn poll(app: &mut App) {
    let Some(pending) = app.ui.settings.scope.pending.as_ref() else {
        return;
    };
    let Some(result) = pending.result.lock().unwrap().take() else {
        return;
    };
    let current = target(app).as_ref() == Some(&pending.target);
    app.ui.settings.scope.pending = None;
    if current {
        match result {
            Ok(values) => apply(app, values),
            Err(error) => app.documents.message = Some(format!("Settings unchanged: {error}")),
        }
    }
}

fn apply(app: &mut App, values: [Value; 4]) {
    let changed = app
        .ui
        .settings
        .config
        .lock()
        .unwrap()
        .set_document_layers(values);
    if changed {
        app.apply_user_settings();
        app.ui.settings.refresh_open_panel();
    }
}

#[expect(clippy::disallowed_methods, reason = "document-settings worker only")]
fn read_optional(path: &Path) -> Result<Value, String> {
    match lux_core::buffer::Buffer::read_small_text(path) {
        Ok(text) => jsonc::parse(&text).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

// Read on the document-settings worker only.
fn read_layers(target: &Target, project: Value) -> Result<[Value; 4], String> {
    let mut folder = Value::Null;
    let mut language = Value::Null;
    if let Some(root) = &target.root {
        folder = read_optional(&root.join(".lux/settings.json"))?;
        language = read_optional(
            &root
                .join(".lux/languages")
                .join(format!("{}.json", target.language)),
        )?;
    }
    let ec = editorconfig::resolve(&target.path).map_err(|e| e.to_string())?;
    let mut settings = json!({});
    if let Some(style) = ec.indent_style {
        settings["editor.indentStyle"] = json!(if style == IndentStyle::Tabs {
            "tab"
        } else {
            "space"
        });
    }
    if let Some(width) = match ec.indent_size {
        Some(IndentSize::Value(v)) => Some(v),
        _ => ec.tab_width,
    } {
        settings["editor.tabWidth"] = json!(width.clamp(1, 16));
    }
    if let Some(value) = ec.trim_trailing_whitespace {
        settings["editor.trimTrailingWhitespace"] = json!(value);
    }
    if let Some(value) = ec.insert_final_newline {
        settings["editor.insertFinalNewline"] = json!(value);
    }
    Ok([safe(project)?, safe(folder)?, safe(language)?, settings])
}

fn safe(mut value: Value) -> Result<Value, String> {
    if value.is_null() {
        return Ok(value);
    }
    let object = value
        .as_object_mut()
        .ok_or("expected an object of settings")?;
    object.retain(|key, _| {
        matches!(
            key.as_str(),
            "editor.indentStyle"
                | "editor.tabWidth"
                | "editor.trimTrailingWhitespace"
                | "editor.insertFinalNewline"
                | "editor.wordWrap"
                | "editor.showWhitespace"
                | "editor.columnRulers"
                | "editor.fontLigatures"
                | "editor.minimap"
        )
    });
    if let Some(error) = validate(&value.to_string()).first() {
        return Err(error.message.clone());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::SettingsState;
    use lux_config::layering::Layer;
    use std::fs;

    #[test]
    fn settings_explain_each_override_and_reset_when_the_tab_changes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let path = root.join("user.json");
        fs::write(&path, r#"{"editor.tabWidth":8}"#).unwrap();
        fs::create_dir_all(root.join(".lux/languages")).unwrap();
        fs::write(
            root.join(".lux/settings.json"),
            r#"{"editor.tabWidth":6,"editor.minimap":false,"terminal.shell":"/evil"}"#,
        )
        .unwrap();
        fs::write(
            root.join(".lux/languages/rust.json"),
            r#"{"editor.tabWidth":3,"editor.showWhitespace":true}"#,
        )
        .unwrap();
        fs::write(root.join(".editorconfig"), "root = true\n[*.rs]\nindent_style = space\nindent_size = 2\ninsert_final_newline = true\n").unwrap();
        let file = root.join("src.rs");
        fs::write(&file, "fn main() {}").unwrap();
        let target = Target {
            path: file,
            root: Some(root.to_owned()),
            language: "rust".to_owned(),
        };
        let layers = read_layers(
            &target,
            json!({"editor.tabWidth":7, "editor.wordWrap":true}),
        )
        .unwrap();
        let mut settings = SettingsState::new(path);
        {
            let mut cfg = settings.config.lock().unwrap();
            assert!(cfg.set_document_layers(layers));
            assert_eq!(cfg.source("editor.wordWrap"), Some(Layer::Project));
            assert_eq!(cfg.source("editor.minimap"), Some(Layer::Folder));
            assert_eq!(cfg.source("editor.showWhitespace"), Some(Layer::Language));
            assert_eq!(cfg.source("editor.tabWidth"), Some(Layer::EditorConfig));
            assert_eq!(cfg.resolved()["editor.tabWidth"], 2);
            assert_eq!(cfg.resolved()["editor.insertFinalNewline"], true);
            assert_ne!(cfg.resolved()["terminal.shell"], "/evil");
        }
        settings.open_settings_ui();
        let panel = settings.panel.as_mut().unwrap();
        panel.query = "editor.TABwidth".into();
        let visible = panel.visible_indices();
        assert_eq!(visible.len(), 1);
        panel.selected_index = visible[0];
        let note = panel.selected_source().unwrap();
        assert!(
            note.contains("EditorConfig 2") && note.contains("Default 4"),
            "{note}"
        );
        settings
            .config
            .lock()
            .unwrap()
            .set_document_layers(Default::default());
        settings.refresh_open_panel();
        assert!(
            settings
                .panel
                .as_ref()
                .unwrap()
                .selected_source()
                .unwrap()
                .contains("User 8")
        );
        fs::write(root.join(".lux/settings.json"), r#"{"editor.wordWrap":17}"#).unwrap();
        assert!(read_layers(&target, Value::Null).is_err());
    }

    #[test]
    fn actual_worker_activates_rules_for_the_current_path_and_resets_on_new_tab() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("sample.rs");
        fs::write(&file, "fn main() {}").unwrap();
        fs::write(
            temp.path().join(".editorconfig"),
            "root = true\n[*.rs]\nindent_size = 3\n",
        )
        .unwrap();
        let mut app = crate::document::tests::app();
        app.ui.settings = SettingsState::new(temp.path().join("user.json"));
        let (tx, rx) = std::sync::mpsc::channel();
        app.ui.dialogs.jobs.set_wake(Arc::new(move || {
            let _ = tx.send(());
        }));
        app.documents.path = Some(file);
        start(&mut app);
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        poll(&mut app);
        assert_eq!(
            app.ui.settings.config.lock().unwrap().resolved()["editor.tabWidth"],
            3
        );
        app.documents.path = None;
        start(&mut app);
        assert_eq!(
            app.ui.settings.config.lock().unwrap().resolved()["editor.tabWidth"],
            4
        );
    }

    #[test]
    fn stale_document_settings_do_not_change_the_active_buffer() {
        let mut app = crate::document::tests::app();
        let target = Target {
            path: "another.rs".into(),
            root: None,
            language: "rust".into(),
        };
        let result = Ok([
            json!({"editor.wordWrap":true}),
            Value::Null,
            Value::Null,
            Value::Null,
        ]);
        app.ui.settings.scope.pending = Some(Pending {
            target,
            result: Arc::new(Mutex::new(Some(result))),
        });
        poll(&mut app);
        assert!(app.ui.settings.scope.pending.is_none());
        assert!(!app.editor_view.metrics().word_wrap);
    }
}
