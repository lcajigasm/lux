//! User shortcuts, evaluated before the preset but after text field and IME
//! handling. Only the user layer may install commands, never a project.
use lux_config::keymap::{Chord, ChordSequence, KeyBinding};
use lux_platform::{Key, KeyEvent, NamedKey, PlatformContext};
use lux_ui::command_palette::{Context, When};
use serde_json::Value;

use crate::app::App;
use crate::palette;

const KEY: &str = "workbench.keybindings";
const SURFACES: [&str; 4] = ["editorFocus", "popupFocus", "terminalFocus", "searchFocus"];

#[derive(Default)]
pub(crate) struct Shortcuts {
    entries: Vec<Binding>,
    pending: Option<(Chord, u8)>,
}

struct Binding {
    keys: ChordSequence,
    command: String,
    mask: u8,
}

fn context(surface: usize, selected: bool) -> u8 {
    1 << (surface * 2 + usize::from(selected))
}

fn active(app: &App) -> u8 {
    let surface = if app.ui.command_palette.is_some()
        || app.ui.lsp.completion_popup.is_some()
        || app.ui.settings.panel.is_some()
        || (crate::modal::is_any_modal_open(app) && app.ui.project_search.is_none())
    {
        1
    } else if app.ui.term.visible && app.ui.term.focused {
        2
    } else if app.ui.search_bar.is_some() || app.ui.project_search.is_some() {
        3
    } else if app.chrome.focus.current() == lux_ui::focus::FocusTarget::Editor {
        0
    } else {
        return 0;
    };
    context(surface, !app.cursors.primary().is_empty())
}

// Compile the condition once. The dispatch path never parses an expression
// or allocates a context for each binding on every keystroke.
fn mask(raw: &str) -> Result<u8, String> {
    if raw.len() > 512 {
        return Err("when clause exceeds 512 bytes".into());
    }
    for key in raw.split(|c: char| c.is_whitespace() || "!&|()".contains(c)) {
        if !key.is_empty() && key != "hasSelection" && !SURFACES.contains(&key) {
            return Err(format!("unknown context {key}"));
        }
    }
    let condition = When::parse(raw).map_err(|e| e.to_string())?;
    let mut result = 0;
    for (index, surface) in SURFACES.iter().enumerate() {
        for selected in [true, false] {
            let mut ctx = Context::new();
            ctx.set(*surface, true).set("hasSelection", selected);
            if condition.is_satisfied(&ctx) {
                result |= context(index, selected);
            }
        }
    }
    Ok(result)
}

pub(super) fn enabled(app: &App, binding: &KeyBinding) -> bool {
    binding
        .when
        .as_deref()
        .is_none_or(|expr| mask(expr).is_ok_and(|m| m & active(app) != 0))
}

fn parse(entry: &Value) -> Result<Binding, String> {
    let binding: KeyBinding = serde_json::from_value(entry.clone()).map_err(|e| e.to_string())?;
    if !palette::command_exists(&binding.command) {
        return Err(format!("unknown command {}", binding.command));
    }
    let keys = binding.resolve(palette::host_platform()).clone();
    if !(1..=2).contains(&keys.0.len()) {
        return Err("use one or two chords".into());
    }
    if keys.0.iter().any(crate::menu::native_equivalent) {
        return Err(format!("{keys} conflicts with a native menu shortcut"));
    }
    let first = &keys.0[0];
    if !first.cmd
        && !first.ctrl
        && !first
            .key
            .strip_prefix('f')
            .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)))
    {
        return Err(format!("{keys} needs Ctrl, Command or a function key"));
    }
    let mask = mask(binding.when.as_deref().unwrap_or("editorFocus"))?;
    Ok(Binding {
        keys,
        mask,
        command: binding.command,
    })
}

pub(crate) fn configure(app: &mut App, user: Option<&Value>) {
    let mut shortcuts = Shortcuts::default();
    if let Some(entries) = user.and_then(|v| v.get(KEY)).and_then(Value::as_array) {
        for (i, entry) in entries.iter().enumerate() {
            match parse(entry) {
                Ok(binding) => shortcuts.entries.push(binding),
                Err(reason) => {
                    app.documents.message = Some(format!("Shortcut {}: {reason}", i + 1))
                }
            }
        }
    }
    app.ui.settings.shortcuts = shortcuts;
}

impl Shortcuts {
    fn candidates<'a>(&'a self, keys: &'a [Chord], focus: u8) -> impl Iterator<Item = &'a Binding> {
        self.entries
            .iter()
            .rev()
            .filter(move |b| b.mask & focus != 0 && b.keys.0.starts_with(keys))
    }
}

pub(crate) fn handle(app: &mut App, ctx: &dyn PlatformContext, event: &KeyEvent) -> bool {
    if app.ui.settings.shortcuts.entries.is_empty()
        || app.ime.is_composing()
        || app.ui.pending_chord.is_some()
        || app.editing_blocked()
    {
        return false;
    }
    let Some(key) = super::motion::key_event_to_chord(event, &app.modifiers) else {
        return false;
    };
    let focus = active(app);
    let state = &mut app.ui.settings.shortcuts;
    if let Some((previous, started)) = state.pending.take() {
        app.ui.announcement = None;
        app.scheduler.invalidate_all();
        if matches!(event.key, Key::Named(NamedKey::Escape)) {
            return true;
        }
        if started == focus {
            let seq = [previous, key.clone()];
            let winner = state
                .candidates(&seq, focus)
                .next()
                .map(|b| b.command.clone());
            if let Some(command) = winner {
                return run(app, ctx, &command, focus);
            }
        }
    }
    let winner = state.candidates(std::slice::from_ref(&key), focus).next();
    let Some(winner) = winner else { return false };
    if winner.keys.0.len() > 1 {
        app.ui.announcement = Some(format!("({key}) Waiting for second key…"));
        state.pending = Some((key, focus));
        app.scheduler.invalidate_all();
        return true;
    }
    let command = winner.command.clone();
    run(app, ctx, &command, focus)
}

fn run(app: &mut App, ctx: &dyn PlatformContext, command: &str, focus: u8) -> bool {
    // A field or terminal shortcut must never modify the document behind it.
    if focus & 3 == 0
        && !["view.", "terminal.", "find.", "keys.", "preferences."]
            .iter()
            .any(|prefix| command.starts_with(prefix))
    {
        app.documents.message = Some(format!("{command} requires editor focus"));
    } else if app.buffer.is_huge_file_mode()
        && (command.starts_with("edit.") || command.starts_with("snippet."))
    {
        app.documents.message = Some("Read-only document".into());
    } else {
        palette::execute_command(app, ctx, command);
    }
    app.scheduler.invalidate_all();
    true
}

fn inspect(app: &App, text: &str) -> Result<String, String> {
    let (surface, keys) = text.split_once(':').unwrap_or(("editorFocus", text));
    let idx = SURFACES
        .iter()
        .position(|k| *k == surface.trim())
        .ok_or("Unknown focus context")?;
    let focus = context(idx, !app.cursors.primary().is_empty());
    let seq = keys
        .trim()
        .parse::<ChordSequence>()
        .map_err(|e| e.to_string())?;
    let mut matches: Vec<String> = app
        .ui
        .settings
        .shortcuts
        .candidates(&seq.0, focus)
        .map(|b| format!("{} ({}, user)", b.command, b.keys))
        .collect();
    if idx == 0 {
        for binding in &app.keymap.bindings {
            let keys = binding.resolve(palette::host_platform());
            if keys.0.starts_with(&seq.0)
                && binding
                    .when
                    .as_deref()
                    .is_none_or(|expr| mask(expr).is_ok_and(|m| m & focus != 0))
            {
                matches.push(format!("{} ({keys}, {})", binding.command, app.keymap.name));
            }
        }
    }
    let Some(first) = matches.first() else {
        return Ok(format!("{surface}: no matching keymap entry for {seq}"));
    };
    let other = if matches.len() == 1 {
        String::new()
    } else {
        format!("; also {}", matches[1..].join(", "))
    };
    Ok(format!("{surface}: {first}{other}"))
}

pub(crate) fn prompt(app: &mut App, text: &str, reset: bool) -> bool {
    if reset {
        use crate::ui_io::Done;
        use lux_config::layering::{Layer, LayeredConfig};
        let command = text.to_owned();
        if command.is_empty() {
            app.documents.message = Some("Enter a command ID".into());
            return false;
        }
        let path = app.ui.settings.settings_path.clone();
        let config = app.ui.settings.config.clone();
        crate::ui_io::spawn_serial(app, None, move || {
            let result = crate::settings::reset_shortcuts(&path, KEY, &command).and_then(|_| {
                LayeredConfig::reload_layer_shared(&config, Layer::User).map_err(|e| e.to_string())
            });
            Some(match result {
                Ok(()) => Done::Imported(format!("Reset shortcuts for {command}")),
                Err(reason) => Done::SettingsFailed(reason),
            })
        });
        return true;
    }
    let result = inspect(app, text);
    let accepted = result.is_ok();
    app.documents.message = Some(result.unwrap_or_else(|e| e));
    accepted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::tests::Context as TestContext;
    use lux_platform::{ElementState, dialog::SaveDecision};
    use serde_json::json;

    fn setup() -> (App, TestContext) {
        let app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        (app, TestContext::new(None, None, SaveDecision::Discard))
    }

    fn key(s: &str) -> KeyEvent {
        KeyEvent {
            key: Key::Character(s.into()),
            text: None,
            repeat: false,
            physical: None,
            state: ElementState::Pressed,
        }
    }

    #[test]
    fn four_surfaces_resolve_overlapping_shortcuts_and_report_the_winner() {
        let (mut app, ctx) = setup();
        let data = json!({"workbench.keybindings":[
            {"key":"ctrl+u","command":"edit.duplicate_line"},
            {"key":"ctrl+u","command":"edit.select_all","when":"editorFocus && !hasSelection"},
            {"key":"ctrl+u","command":"terminal.clear","when":"terminalFocus"},
            {"key":"ctrl+u","command":"find.next","when":"searchFocus"},
            {"key":"ctrl+u","command":"keys.inspect","when":"popupFocus"}
        ]});
        configure(&mut app, Some(&data));
        let win = |app: &App| {
            let seq: ChordSequence = "ctrl+u".parse().unwrap();
            app.ui
                .settings
                .shortcuts
                .candidates(&seq.0, active(app))
                .next()
                .unwrap()
                .command
                .clone()
        };
        assert_eq!(win(&app), "edit.select_all");
        let report = inspect(&app, "ctrl+u").unwrap();
        assert!(
            report.starts_with("editorFocus: edit.select_all"),
            "{report}"
        );
        assert!(report.contains("edit.duplicate_line"));
        app.insert_at_cursor("hello");
        app.modifiers.control = true;
        app.handle_keyboard_event(&ctx, &key("u"));
        assert_eq!(app.cursors.primary().char_range(), 0..5);
        assert_eq!(win(&app), "edit.duplicate_line");
        app.ui.term.visible = true;
        app.ui.term.focused = true;
        assert_eq!(win(&app), "terminal.clear");
        assert!(
            inspect(&app, "terminalFocus:ctrl+u")
                .unwrap()
                .contains("terminal.clear")
        );
        app.ui.term.focused = false;
        crate::search::open_find(&mut app, false);
        assert_eq!(win(&app), "find.next");
        app.open_command_palette("");
        assert_eq!(win(&app), "keys.inspect");
        assert_eq!(app.buffer.text(), "hello");
    }

    #[test]
    fn prefix_cannot_survive_a_focus_change_or_invalid_condition() {
        let (mut app, ctx) = setup();
        app.modifiers.control = true;
        configure(
            &mut app,
            Some(&json!({"workbench.keybindings":[
                {"key":"ctrl+k ctrl+q","command":"edit.select_all","when":"editorFocus || searchFocus"},
                {"key":"ctrl+k","command":"edit.undo","when":"!unknownFocus"}
            ]})),
        );
        assert!(
            app.documents
                .message
                .as_deref()
                .unwrap()
                .contains("unknownFocus")
        );
        assert!(handle(&mut app, &ctx, &key("k")));
        crate::search::open_find(&mut app, false);
        assert!(!handle(&mut app, &ctx, &key("q")));
        assert!(app.ui.settings.shortcuts.pending.is_none());
        assert!(parse(&json!({"key":"a","command":"edit.undo"})).is_err());
        assert!(parse(&json!({"key":"ctrl+k","command":"unknown"})).is_err());
    }

    #[test]
    fn reset_reloads_the_user_file_without_touching_other_commands() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let data = json!({"workbench.keybindings":[
            {"key":"ctrl+k ctrl+u","command":"edit.undo"},
            {"key":"ctrl+k ctrl+r","command":"edit.redo"},
            {"key":"ctrl+e","command":"edit.undo"}
        ]});
        std::fs::write(&path, data.to_string()).unwrap();
        let (mut app, ctx) = setup();
        app.ui.settings = crate::settings::SettingsState::new(path.clone());
        app.apply_user_settings();
        assert_eq!(app.ui.settings.shortcuts.entries.len(), 3);
        assert!(prompt(&mut app, "edit.undo", true));
        crate::ui_io::finish_all(&mut app, &ctx);
        assert_eq!(app.ui.settings.shortcuts.entries.len(), 1);
        assert_eq!(app.ui.settings.shortcuts.entries[0].command, "edit.redo");
        let saved = std::fs::read_to_string(path).unwrap();
        assert!(!saved.contains("edit.undo"));
        assert!(saved.contains("edit.redo"));
    }
}
