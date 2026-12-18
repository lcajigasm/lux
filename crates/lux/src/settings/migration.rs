//! Settings edits and a session-local, byte-exact undo for the last import.
//! Calls run on the serial settings worker. The UI never waits on the lock.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use lux_config::layering::{Layer, LayeredConfig, jsonc};
use lux_platform::PlatformContext;

use crate::app::App;
use crate::ui_io::Done;

pub(super) type Undo = Arc<Mutex<Option<Snapshot>>>;

pub(super) struct Snapshot {
    path: PathBuf,
    before: Option<String>,
    after: String,
}

#[expect(clippy::disallowed_methods, reason = "serial settings worker only")]
fn read(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

// Use a sibling temporary file and compare the original again just before
// replacing it. Preserve symlinks to dotfiles managed outside the config dir.
#[expect(clippy::disallowed_methods, reason = "serial settings worker only")]
fn replace(path: &Path, old: Option<&str>, new: &str) -> Result<(), String> {
    let save = || -> std::io::Result<()> {
        let target = match fs::symlink_metadata(path) {
            Ok(m) if m.is_symlink() => fs::canonicalize(path)?,
            Ok(_) => path.to_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => path.to_owned(),
            Err(e) => return Err(e),
        };
        let mut file = tempfile::NamedTempFile::new_in(target.parent().unwrap_or(Path::new(".")))?;
        if old.is_some() {
            let permissions = fs::metadata(&target)?.permissions();
            if permissions.readonly() {
                return Err(std::io::Error::other("settings file is read-only"));
            }
            file.as_file().set_permissions(permissions)?;
        }
        file.write_all(new.as_bytes())?;
        file.as_file().sync_all()?;
        if old.is_some() {
            if read(&target).map_err(std::io::Error::other)?.as_deref() != old {
                return Err(std::io::Error::other("settings changed on disk"));
            }
            file.persist(&target)?;
        } else {
            file.persist_noclobber(&target)?;
        }
        Ok(())
    };
    save().map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub(super) fn write(
    path: &Path,
    pairs: &[(String, serde_json::Value)],
    undo: Option<&Undo>,
) -> Result<(), String> {
    let text = read(path)?;
    let edited = jsonc::set_top_level(text.as_deref().unwrap_or(""), pairs)
        .map_err(|error| format!("{} was not changed: {error}", path.display()))?;
    if text.as_deref() == Some(&edited) {
        return Ok(());
    }
    replace(path, text.as_deref(), &edited)?;
    if let Some(undo) = undo {
        *undo.lock().unwrap() = Some(Snapshot {
            path: path.to_owned(),
            before: text,
            after: edited,
        });
    }
    Ok(())
}

/// Read the latest file on the serial worker, so two consecutive resets
/// cannot restore the first command from an outdated in-memory snapshot.
pub(crate) fn reset_shortcuts(path: &Path, key: &str, command: &str) -> Result<(), String> {
    let source = read(path)?.ok_or("Missing user settings")?;
    let mut json = jsonc::parse(&source).map_err(|e| e.to_string())?;
    let Some(entries) = json[key].as_array_mut() else {
        return Err("Missing shortcuts".into());
    };
    let old_len = entries.len();
    entries.retain(|entry| entry["command"].as_str() != Some(command));
    if old_len == entries.len() {
        return Err(format!("No user shortcuts for {command}"));
    }
    let edited = jsonc::set_top_level(&source, &[(key.to_string(), json[key].take())])
        .map_err(|e| e.to_string())?;
    replace(path, Some(&source), &edited)
}

#[expect(clippy::disallowed_methods, reason = "serial settings worker only")]
fn restore(undo: &Undo, path: &Path) -> Result<(), String> {
    let mut slot = undo.lock().unwrap();
    let snapshot = slot
        .as_ref()
        .filter(|s| s.path == path)
        .ok_or("No settings import to undo in this session")?;
    if read(path)?.as_deref() != Some(&snapshot.after) {
        return Err("Settings changed since import. Undo cancelled to preserve later edits".into());
    }
    if let Some(before) = &snapshot.before {
        replace(path, Some(&snapshot.after), before)?;
    } else {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    *slot = None;
    Ok(())
}

pub(super) fn undo(app: &mut App, ctx: &dyn PlatformContext) {
    let settings = &app.ui.settings;
    let undo = settings.undo_import.clone();
    let config = settings.config.clone();
    let path = settings.settings_path.clone();
    crate::ui_io::spawn_serial(app, Some(ctx), move || {
        let message = match restore(&undo, &path) {
            Ok(()) => match LayeredConfig::reload_layer_shared(&config, Layer::User) {
                Ok(()) => "Settings import undone".to_owned(),
                Err(error) => format!("Settings restored but could not reload: {error}"),
            },
            Err(error) => error,
        };
        Some(Done::Imported(message))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_import_preserves_exact_comments_and_refuses_newer_edits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let text = "{\r\n  // retain\r\n  \"editor.wordWrap\": false,\r\n}";
        fs::write(&path, text).unwrap();
        let undo = Undo::default();
        write(
            &path,
            &[("editor.wordWrap".into(), true.into())],
            Some(&undo),
        )
        .unwrap();
        let imported = fs::read_to_string(&path).unwrap();
        assert!(imported.contains("// retain") && imported.contains("true"));
        fs::write(&path, "{/* later */}").unwrap();
        assert!(restore(&undo, &path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{/* later */}");
        fs::write(&path, imported).unwrap();
        restore(&undo, &path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        assert!(restore(&undo, &path).is_err());
    }
}
