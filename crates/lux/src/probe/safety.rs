//! Read-only evidence for the macOS data-loss regression suite.

use crate::app::App;

pub(super) fn append(out: &mut String, app: &App) {
    let (find, replace) = match &app.ui.search_bar {
        Some(search) => (1, u8::from(search.replace_mode)),
        None => (0, 0),
    };
    out.push_str(&format!(
        "find={find}\nreplace={replace}\nproject_search={}\nsettings={}\nsettings_scroll={}\n",
        u8::from(app.ui.project_search.is_some()),
        u8::from(app.ui.settings.panel.is_some()),
        app.ui
            .settings
            .panel
            .as_ref()
            .map(|panel| panel.scroll.round() as i64)
            .unwrap_or(0),
    ));
    let search = app.ui.project_search.as_ref().filter(|s| s.is_replace);
    let matches = search.map_or(0, |s| s.matches.len());
    let hunks = search
        .and_then(|s| s.preview.as_ref())
        .map_or(0, |p| p.hunks().len());
    out.push_str(&format!(
        "replace_matches={matches}\nreplace_hunks={hunks}\nconflict_prompt={}\ndocument_message={}\n",
        u8::from(app.ui.dialogs.conflict_prompt.is_some()),
        super::escape(app.documents.message.as_deref().unwrap_or_default()),
    ));
}
