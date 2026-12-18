//! Local sample lifecycle. No command reads manifests, compiles components
//! or persists a grant on the window thread.
use super::*;
use crate::ui_io;

pub(crate) struct Finished {
    state: PluginState,
    result: Result<String, String>,
}

pub(crate) fn apply(app: &mut App, finished: Finished) {
    let Finished { mut state, result } = finished;
    state.busy = false;
    let message = result.unwrap_or_else(|e| format!("Plugin error: {e}"));
    app.ui.plugin = state;
    app.documents.message = Some(message.clone());
    app.ui.announcement = Some(message);
    app.scheduler.invalidate_all();
}

pub(crate) fn schedule(app: &mut App, ctx: Option<&dyn PlatformContext>, command: &str) {
    if app.ui.plugin.busy {
        return;
    }
    if !app
        .ui
        .settings
        .experimental_flags()
        .contains(&"experimental.plugins")
    {
        app.ui.plugin.deny_grant();
        return;
    }
    let dir = app.ui.plugin.plugins_dir.clone();
    let pending = app.ui.plugin.pending_grant.take();
    let lines = app.buffer.len_lines();
    let root = app.workspace_root();
    let command = command.to_owned();
    let before = app.ui.dialogs.jobs.in_flight();
    ui_io::spawn(app, ctx, move || {
        let mut state = PluginState::new(dir);
        state.pending_grant = pending;
        let result = run(&mut state, &command, lines, root.as_deref()).map_err(|e| e.to_string());
        Some(ui_io::Done::Plugin(Box::new(Finished { state, result })))
    });
    app.ui.plugin.busy = app.ui.dialogs.jobs.in_flight() > before;
}

#[expect(
    clippy::disallowed_methods,
    reason = "plugin disk operations run on the I/O worker"
)]
fn install_samples(state: &mut PluginState) -> Result<String, Box<dyn std::error::Error>> {
    macro_rules! install {
        ($folder:literal,$file:literal) => {{
            let dir = tempfile::tempdir()?;
            for (file, bytes) in [
                (
                    "lux-plugin.json",
                    include_bytes!(concat!(
                        "../../../lux-plugin/examples/",
                        $folder,
                        "/lux-plugin.json"
                    ))
                    .as_slice(),
                ),
                (
                    "trust.json",
                    include_bytes!(concat!(
                        "../../../lux-plugin/examples/",
                        $folder,
                        "/trust.json"
                    ))
                    .as_slice(),
                ),
                (
                    $file,
                    include_bytes!(concat!(
                        "../../../lux-plugin/examples/",
                        $folder,
                        "/",
                        $file
                    ))
                    .as_slice(),
                ),
            ] {
                fs::write(dir.path().join(file), bytes)?;
            }
            let manifest: serde_json::Value = serde_json::from_slice(include_bytes!(concat!(
                "../../../lux-plugin/examples/",
                $folder,
                "/lux-plugin.json"
            )))?;
            let id = manifest["id"].as_str().ok_or("missing sample id")?;
            if !state.plugins_dir.join(id).try_exists()? {
                state.install(dir.path())?;
            }
        }};
    }
    install!("echo", "plugin.wat");
    install!("identity-fmt", "plugin.wat");
    install!("line-count", "plugin.wat");
    install!("theme-lux-dark-plus", "theme.json");
    Ok("Installed missing sample plugins".into())
}

#[expect(
    clippy::disallowed_methods,
    reason = "plugin disk operations run on the I/O worker"
)]
fn run(
    state: &mut PluginState,
    command: &str,
    lines: usize,
    workspace: Option<&Path>,
) -> Result<String, Box<dyn std::error::Error>> {
    ui_io::assert_off_ui_thread("plugin worker");
    let dir = state.plugins_dir.join("line-count");
    match command {
        "plugin.install_samples" => return install_samples(state),
        "plugin.disable_count" | "plugin.enable_count" | "plugin.remove_count" => {
            if !dir.symlink_metadata()?.is_dir() {
                return Err("invalid sample folder".into());
            }
            let marker = dir.join(".disabled");
            match command {
                "plugin.disable_count" => {
                    fs::File::create_new(marker)?;
                }
                "plugin.enable_count" => {
                    fs::remove_file(marker)?;
                }
                _ => {
                    // Keep the user's local copy recoverable outside discovery.
                    let removed = state.plugins_dir.join(".removed");
                    fs::create_dir_all(&removed)?;
                    if !removed.symlink_metadata()?.is_dir() {
                        return Err("invalid archive folder".into());
                    }
                    let dest = tempfile::tempdir_in(removed)?;
                    fs::rename(&dir, dest.path().join("line-count"))?;
                    let _ = dest.keep();
                }
            }
            state.discover();
            return Ok(match command {
                "plugin.disable_count" => "Line Count disabled",
                "plugin.enable_count" => "Line Count enabled",
                _ => "Line Count moved to .removed",
            }
            .into());
        }
        "plugin.line_count" => {
            let plugin = state
                .get("line-count")
                .ok_or("Install or enable Line Count first")?;
            let manifest: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("lux-plugin.json"))?)?;
            if manifest["capabilities"] != serde_json::json!(["file-read"])
                || !plugin.commands.iter().any(|c| c == "line-count")
            {
                return Err("unsupported command or capabilities".into());
            }
            state.pending_grant = Some(PendingGrant {
                plugin_id: "line-count".into(),
                command: "line-count".into(),
                capabilities: vec![Capability::FileRead],
            });
            return Ok("Allow this invocation to read the line count?".into());
        }
        "confirm"
            if state
                .pending_grant
                .as_ref()
                .is_some_and(|p| p.plugin_id == "line-count") =>
        {
            state.deny_grant();
            let plugin = state
                .get("line-count")
                .ok_or("Plugin no longer available")?;
            let manifest: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("lux-plugin.json"))?)?;
            if manifest["capabilities"] != serde_json::json!(["file-read"])
                || !plugin.commands.iter().any(|c| c == "line-count")
            {
                return Err("unsupported command or capabilities".into());
            }
            let output = PluginHost::new(PermissionSet::new([Capability::FileRead]))?
                .with_line_count(lines.try_into()?)?
                .run_file(&plugin.wasm_path)?;
            state.last_output = Some(output.clone());
            return Ok(format!("Document lines: {output}"));
        }
        _ => {}
    }
    let output = match command {
        "confirm" => state.confirm_grant(workspace)?,
        "plugin.run_echo" => state.request_run("echo", "echo", &[], workspace)?,
        "plugin.run_fmt" => state.request_run("identity-fmt", "identity", &[], workspace)?,
        _ => return Err("Unknown plugin command".into()),
    };
    Ok(output.map_or_else(
        || "Awaiting permission".into(),
        |s| format!("Plugin returned {s}"),
    ))
}

#[test]
fn sample_lifecycle_and_grant_denial() {
    let root = tempfile::tempdir().unwrap();
    let mut state = PluginState::new(root.path().to_owned());
    let invoke = |state: &mut PluginState, cmd: &str| run(state, cmd, 77, None);
    invoke(&mut state, "plugin.install_samples").unwrap();
    invoke(&mut state, "plugin.line_count").unwrap();
    state.deny_grant();
    assert!(state.last_output.is_none());
    invoke(&mut state, "plugin.line_count").unwrap();
    assert_eq!(invoke(&mut state, "confirm").unwrap(), "Document lines: 77");
    invoke(&mut state, "plugin.disable_count").unwrap();
    assert!(invoke(&mut state, "plugin.line_count").is_err());
    invoke(&mut state, "plugin.enable_count").unwrap();
    invoke(&mut state, "plugin.remove_count").unwrap();
    assert!(state.get("line-count").is_none());
    assert!(state.get("echo").is_some());
}
