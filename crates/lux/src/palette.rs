//! Unified Command Palette (G08): command registry, fuzzy search, execution, and state.

use std::collections::HashMap;

use lux_platform::event::KeyEvent;
use lux_platform::{Key, NamedKey, PlatformContext};
use lux_ui::command_palette::{CommandRegistry, Context, PaletteEntry};

pub(crate) struct CommandPaletteState {
    pub(crate) review: Option<Box<crate::lsp::workspace::Review>>,
    pub(crate) query: crate::field::QueryField,
    locale: lux_ui::Locale,
    pub(crate) selected_index: usize,
    pub(crate) registry: CommandRegistry,
    pub(crate) shortcuts: HashMap<String, String>,
    pub(crate) motion: crate::overlay_motion::OverlayMotion,
    /// Set while the palette asks for text instead of a command.
    pub(crate) prompt: Option<PalettePrompt>,
    /// `experimental.*` flags that were on when the palette opened.
    pub(crate) experimental: Vec<&'static str>,
}

impl Default for CommandPaletteState {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandPaletteState {
    pub(crate) fn new() -> Self {
        Self::for_locale(lux_ui::Locale::En)
    }
    pub(crate) fn for_locale(locale: lux_ui::Locale) -> Self {
        let mut registry = CommandRegistry::new();
        registry::populate_registry(&mut registry, locale);
        Self {
            locale,
            query: crate::field::QueryField::new(),
            selected_index: 0,
            registry,
            shortcuts: HashMap::new(),
            motion: crate::overlay_motion::OverlayMotion::open(),
            review: None,
            prompt: None,
            experimental: Vec::new(),
        }
    }

    /// Matching commands; none while the palette is a text prompt.
    pub(crate) fn results<'a>(&'a self, ctx: &Context) -> Vec<PaletteEntry<'a>> {
        if self.prompt.is_some() {
            return Vec::new();
        }
        if self.experimental.is_empty() {
            return self.registry.search(&self.query, ctx);
        }
        let mut ctx = ctx.clone();
        for flag in &self.experimental {
            ctx.set(*flag, true);
        }
        self.registry.search(&self.query, &ctx)
    }

    /// The hint shown in the empty query field.
    pub(crate) fn placeholder(&self) -> &'static str {
        self.prompt.as_ref().map_or(
            if self.locale == lux_ui::Locale::Es {
                "Ejecutar un comando…"
            } else {
                "Execute a command…"
            },
            PalettePrompt::placeholder,
        )
    }

    #[cfg(test)]
    pub(crate) fn select_next(&mut self, total: usize) {
        if total > 0 && self.selected_index + 1 < total {
            self.selected_index += 1;
        }
    }

    #[cfg(test)]
    pub(crate) fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }
}

pub(crate) mod commands;
mod prompt;
mod registry;
mod shortcuts;

pub(crate) use prompt::PalettePrompt;

pub(crate) use shortcuts::{host_platform, shortcut_labels};

fn populate_registry(registry: &mut CommandRegistry) {
    registry::populate_registry(registry, lux_ui::Locale::En);
}

pub(crate) fn command_exists(id: &str) -> bool {
    use std::sync::OnceLock;
    static REGISTRY: OnceLock<CommandRegistry> = OnceLock::new();
    REGISTRY
        .get_or_init(|| {
            let mut registry = CommandRegistry::new();
            populate_registry(&mut registry);
            registry
        })
        .commands()
        .any(|command| command.id == id)
}

pub(crate) fn handle_palette_key(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    event: &KeyEvent,
) -> bool {
    if app.ui.command_palette.is_none() {
        return false;
    }
    let has_selection = !app.cursors.primary().is_empty();
    let total = {
        let Some(palette) = app.ui.command_palette.as_ref() else {
            return false;
        };
        let mut context = Context::new();
        context.set("editorFocus", true);
        context.set("hasSelection", has_selection);
        palette
            .review
            .as_ref()
            .map_or_else(|| palette.results(&context).len(), |r| r.rows.len())
    };
    let metrics = crate::modal::ModalMetrics::from_app(app);
    let visible = crate::overlay_list::visible_rows(
        metrics.vp_height,
        metrics.tab_bar_height,
        metrics.status_bar,
        metrics.scale,
        total,
    );
    let Some(palette) = app.ui.command_palette.as_mut() else {
        return false;
    };

    match &event.key {
        Key::Named(NamedKey::Escape) => {
            app.ui.command_palette = None;
            crate::focus::focus_editor(app);
            app.scheduler.invalidate_all();
            true
        }
        key if crate::overlay_list::nudge(&mut palette.selected_index, total, visible, key) => {
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) if palette.review.is_some() => {
            crate::lsp::workspace::accept(app, ctx);
            app.ui.command_palette = None;
            crate::focus::focus_editor(app);
            app.scheduler.invalidate_all();
            true
        }
        _ if palette.review.is_some() => true,
        Key::Named(NamedKey::Backspace) => {
            palette.query.pop();
            palette.selected_index = 0;
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) if palette.prompt.is_some() => {
            let Some(prompt) = palette.prompt.clone() else {
                return true;
            };
            let text = palette.query.as_str().to_string();
            let submitted = if prompt == PalettePrompt::Rename {
                crate::lsp::workspace::request(app, ctx, Some(&text))
            } else {
                prompt.submit(app, &text)
            };
            if submitted {
                app.ui.command_palette = None;
                crate::focus::focus_editor(app);
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Named(NamedKey::Enter) => {
            let mut context = Context::new();
            context.set("editorFocus", true);
            context.set("hasSelection", has_selection);
            let results = palette.results(&context);
            if let Some(entry) = results.get(palette.selected_index) {
                let cmd_id = entry.command.id.clone();
                palette.registry.record_use(&cmd_id);
                let (uses, clock) = palette.registry.export_usage();
                app.ui.settings.palette_uses = uses;
                app.ui.settings.palette_clock = clock;
                app.ui.command_palette = None;
                crate::focus::focus_editor(app);
                execute_command(app, ctx, &cmd_id);
            } else {
                app.ui.command_palette = None;
                crate::focus::focus_editor(app);
            }
            app.scheduler.invalidate_all();
            true
        }
        Key::Character(s) => {
            if !app.modifiers.meta && !app.modifiers.control {
                palette.query.push_str(s);
                palette.selected_index = 0;
                app.scheduler.invalidate_all();
                return true;
            }
            false
        }
        _ => false,
    }
}

pub(crate) fn execute_command(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    command_id: &str,
) {
    commands::execute_command(app, ctx, command_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_initialization_has_registered_commands() {
        let palette = CommandPaletteState::new();
        let ctx = Context::new();
        let results = palette.results(&ctx);
        assert!(!results.is_empty());
        assert!(results.iter().any(|e| e.command.id == "file.save"));
        assert!(results.iter().any(|e| e.command.id == "edit.undo"));
    }

    #[test]
    fn translated_commands_keep_stable_ids() {
        let mut palette = CommandPaletteState::for_locale(lux_ui::Locale::Es);
        palette.query = crate::field::QueryField::from_text("Guardar");
        assert!(
            palette
                .results(&Context::new())
                .iter()
                .any(|e| e.command.id == "file.save")
        );
    }

    #[test]
    fn one_color_theme_command() {
        let mut palette = CommandPaletteState::new();
        palette.query = crate::field::QueryField::from_text("theme");
        let titles: Vec<_> = palette
            .results(&Context::new())
            .iter()
            .map(|entry| entry.command.title.as_str())
            .filter(|title| {
                let lower = title.to_ascii_lowercase();
                lower.contains("theme") || lower.contains("color scheme")
            })
            .collect();
        assert_eq!(titles, vec!["Color Theme"]);
    }

    #[test]
    fn palette_search_filters_by_query() {
        let mut palette = CommandPaletteState::new();
        let ctx = Context::new();
        palette.query = crate::field::QueryField::from_text("save");
        let results = palette.results(&ctx);
        assert!(!results.is_empty());
        assert!(results[0].command.title.to_lowercase().contains("save"));
        palette.query = crate::field::QueryField::from_text("color theme");
        assert_eq!(
            palette.results(&ctx)[0].command.id,
            "preferences.color_theme"
        );
        palette.query = crate::field::QueryField::from_text("unstage hunk");
        assert_eq!(palette.results(&ctx)[0].command.id, "git.unstage_hunk");
        palette.query = crate::field::QueryField::from_text("go to line");
        let line_ids: Vec<_> = palette
            .results(&ctx)
            .iter()
            .map(|entry| entry.command.id.as_str())
            .take(4)
            .collect();
        assert_eq!(line_ids[0], "status_bar.goto_line");
        assert!(line_ids.contains(&"goto.line"), "{line_ids:?}");
        palette.query = crate::field::QueryField::from_text("open settings ui");
        assert_eq!(
            palette.results(&ctx)[0].command.id,
            "preferences.open_settings_ui"
        );
        palette.query = crate::field::QueryField::from_text("th");
        let results = palette.results(&ctx);
        let theme = results
            .iter()
            .find(|entry| entry.command.title == "Color Theme")
            .expect("Color Theme matches `th`");
        let spans = lux_search::fuzzy::char_spans(&theme.command.title, &theme.indices);
        assert_eq!(spans, vec![6..7, 7..8], "{spans:?}");
    }

    fn plugin_ids(palette: &CommandPaletteState) -> Vec<String> {
        palette
            .results(&Context::new())
            .iter()
            .map(|entry| entry.command.id.clone())
            .filter(|id| id.starts_with("plugin."))
            .collect()
    }

    #[test]
    fn plugin_commands_are_listed_only_with_the_experimental_flag() {
        let mut palette = CommandPaletteState::new();
        palette.query = crate::field::QueryField::from_text("plugin");
        assert!(plugin_ids(&palette).is_empty());
        palette.experimental = vec!["experimental.plugins"];
        assert!(
            plugin_ids(&palette).contains(&"plugin.run_echo".to_string()),
            "{:?}",
            plugin_ids(&palette)
        );
    }

    #[test]
    fn a_flagged_command_does_not_run_while_the_flag_is_off() {
        let font = include_bytes!("../../lux-render/tests/fixtures/ahem.ttf").to_vec();
        let mut app = crate::app::App::new(font);
        let ctx = crate::document::tests::Context::new(
            None,
            None,
            lux_platform::dialog::SaveDecision::Cancel,
        );
        commands::execute_command(&mut app, &ctx, "plugin.run_echo");
        let announcement = app.ui.announcement.clone().unwrap_or_default();
        assert!(
            announcement.contains("experimental.plugins"),
            "{announcement}"
        );
    }

    #[test]
    fn palette_navigation_clamps_bounds() {
        let mut palette = CommandPaletteState::new();
        assert_eq!(palette.selected_index, 0);
        palette.select_prev();
        assert_eq!(palette.selected_index, 0);
        palette.select_next(5);
        assert_eq!(palette.selected_index, 1);
        palette.select_next(2);
        assert_eq!(palette.selected_index, 1);
    }

    #[test]
    fn app_palette_toggle_and_execution() {
        let font_bytes = crate::font::load_system_monospace_font()
            .map(|(_, b)| b)
            .unwrap();
        let mut app = crate::app::App::new(font_bytes);
        assert!(app.ui.command_palette.is_none());

        app.toggle_command_palette();
        assert!(app.ui.command_palette.is_some());

        let esc = KeyEvent {
            key: Key::Named(NamedKey::Escape),
            text: None,
            state: lux_platform::ElementState::Pressed,
            repeat: false,
            physical: None,
        };

        struct DummyDialogs;
        impl lux_platform::FileDialogs for DummyDialogs {
            fn pick_file(&self, _: &lux_platform::FileDialogOptions) -> Option<std::path::PathBuf> {
                None
            }
            fn pick_files(&self, _: &lux_platform::FileDialogOptions) -> Vec<std::path::PathBuf> {
                vec![]
            }
            fn pick_folder(
                &self,
                _: &lux_platform::FileDialogOptions,
            ) -> Option<std::path::PathBuf> {
                None
            }
            fn save_file(&self, _: &lux_platform::FileDialogOptions) -> Option<std::path::PathBuf> {
                None
            }
            fn confirm_save(&self, _: &str) -> lux_platform::dialog::SaveDecision {
                lux_platform::dialog::SaveDecision::Discard
            }
            fn confirm_trash(&self, _: &str) -> bool {
                false
            }
        }
        static DUMMY_DIALOGS: DummyDialogs = DummyDialogs;

        struct DummyContext;
        impl lux_platform::Clipboard for DummyContext {
            fn read_text(&self) -> Result<String, lux_platform::PlatformError> {
                Ok(String::new())
            }
            fn write_text(&self, _: &str) -> Result<(), lux_platform::PlatformError> {
                Ok(())
            }
        }
        impl PlatformContext for DummyContext {
            fn background_waker(&self) -> std::sync::Arc<dyn Fn() + Send + Sync> {
                std::sync::Arc::new(|| {})
            }
            fn background_dialogs(&self) -> std::sync::Arc<dyn lux_platform::FileDialogs> {
                std::sync::Arc::new(DummyDialogs)
            }
            fn file_dialogs(&self) -> &dyn lux_platform::FileDialogs {
                &DUMMY_DIALOGS
            }
            fn clipboard(&self) -> &dyn lux_platform::Clipboard {
                self
            }
            fn create_window(
                &self,
                _: lux_platform::WindowAttributes,
            ) -> Result<Box<dyn lux_platform::PlatformWindow>, lux_platform::PlatformError>
            {
                panic!("unused")
            }
            fn request_wakeup(&self, _: std::time::Instant) {}
            fn exit(&self) {}
        }
        let ctx = DummyContext;
        let handled = handle_palette_key(&mut app, &ctx, &esc);
        assert!(handled);
        assert!(app.ui.command_palette.is_none());

        // Re-open and execute toggle EOL command
        app.toggle_command_palette();
        let eol_before = app.buffer.eol();
        execute_command(&mut app, &ctx, "view.toggle_line_endings");
        assert_ne!(app.buffer.eol(), eol_before);

        execute_command(&mut app, &ctx, "goto.line");
        assert_eq!(
            app.ui
                .goto_anything
                .as_ref()
                .map(|state| state.query.as_str()),
            Some(":")
        );
        app.ui.goto_anything = None;
        execute_command(&mut app, &ctx, lux_ui::status_bar::GOTO_LINE_COMMAND);
        assert_eq!(
            app.ui
                .goto_anything
                .as_ref()
                .map(|state| state.query.as_str()),
            Some(":")
        );
    }
}
