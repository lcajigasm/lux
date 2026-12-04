//! Keeping the language server's copy of the active document current.

use std::path::Path;

use lux_lsp::async_lsp::lsp_types::Url;

use super::session;
use crate::app::App;

/// Sends `edits`, just applied to the active buffer in this order, as
/// ranged changes: a keystroke sends the keystroke, not the document. If
/// the server's copy no longer matches the buffer's length afterwards it
/// is replaced whole, so a missed edit cannot leave it wrong for good.
pub(crate) fn sync_document_edits(app: &mut App, path: &Path, edits: &[lux_core::edit::Edit]) {
    if app.ui.settings.is_settings_path(path) {
        validate_settings(app, path);
    }
    let Some(binding) = binding_for(app, path) else {
        return;
    };
    let changes: Vec<lux_lsp::CharEdit<'_>> = edits
        .iter()
        .map(|edit| match edit {
            lux_core::edit::Edit::Insert { char_idx, text } => lux_lsp::CharEdit {
                start: *char_idx,
                removed: 0,
                inserted: text,
            },
            lux_core::edit::Edit::Delete { char_idx, text } => lux_lsp::CharEdit {
                start: *char_idx,
                removed: text.chars().count(),
                inserted: "",
            },
        })
        .collect();
    if let Ok(len) = binding.sync.edit(&binding.server_url, &changes)
        && len != app.buffer.len_chars()
    {
        let _ = binding
            .sync
            .replace_all(&binding.server_url, app.buffer.text());
    }
}

fn binding_for<'a>(app: &'a App, path: &Path) -> Option<&'a session::Binding> {
    let url = Url::from_file_path(path).ok()?;
    app.ui.lsp.bindings.get(&url)
}

/// Settings files are checked against the schema as they are typed; they
/// are small, so this reads the whole text.
fn validate_settings(app: &mut App, path: &Path) {
    let text = app.buffer.text();
    crate::settings::SettingsState::validate_buffer(app, path, &text);
}
