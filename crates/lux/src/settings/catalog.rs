//! The settings page rows. Values come from the resolved user config.

use serde_json::Value;

use super::panel::{SettingItem, SettingKind};

/// The Font Family row's description. The settings page draws it in the
/// editor face with the editor's ligature setting, so it is a live preview.
pub(crate) const FONT_PREVIEW: &str = "fn eq(a: u8) -> bool { a != 0 } // => 0O 1lI";

pub(crate) fn page_items(resolved: &Value) -> Vec<SettingItem> {
    let font_family =
        crate::font::bundled::canonical(resolved["editor.fontFamily"].as_str()).unwrap_or("system");
    let font_size = resolved["editor.fontSize"].as_f64().unwrap_or(13.0);
    let line_height = resolved["editor.lineHeight"].as_f64().unwrap_or(1.4);
    let font_ligatures = resolved["editor.fontLigatures"].as_bool().unwrap_or(true);
    let tab_width = resolved["editor.tabWidth"].as_f64().unwrap_or(4.0);
    let indent_style = resolved["editor.indentStyle"]
        .as_str()
        .unwrap_or("space")
        .to_string();
    let trim_ws = resolved["editor.trimTrailingWhitespace"]
        .as_bool()
        .unwrap_or(false);
    let preserve_cursor = resolved["editor.trimTrailingWhitespacePreserveCursor"]
        .as_bool()
        .unwrap_or(false);
    let final_nl = resolved["editor.insertFinalNewline"]
        .as_bool()
        .unwrap_or(false);
    let word_wrap = resolved["editor.wordWrap"].as_bool().unwrap_or(false);
    let df_col = resolved["editor.distractionFreeColumnWidth"]
        .as_f64()
        .unwrap_or(80.0);
    let minimap = resolved["editor.minimap"].as_bool().unwrap_or(true);
    let theme = resolved["workbench.colorTheme"]
        .as_str()
        .unwrap_or("lux-dark")
        .to_string();
    let keymap = resolved["workbench.keymap"]
        .as_str()
        .unwrap_or("sublime")
        .to_string();
    let icon = crate::app_icon::canonical(resolved["workbench.icon"].as_str()).to_string();
    let git_gutter = resolved["git.gutterIndicators"].as_bool().unwrap_or(true);
    let git_badges = resolved["git.fileTreeBadges"].as_bool().unwrap_or(true);
    let git_branch = resolved["git.statusBarBranch"].as_bool().unwrap_or(true);

    vec![
        enumeration(
            "Editor",
            "editor.fontFamily",
            "Font Family",
            FONT_PREVIEW,
            font_family.to_string(),
            crate::font::bundled::FAMILY_OPTIONS,
        ),
        number(
            "Editor",
            "editor.fontSize",
            "Font Size",
            "Typeface size in points (10 to 24)",
            font_size,
            &[10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 20.0, 24.0],
        ),
        number(
            "Editor",
            "editor.lineHeight",
            "Line Height",
            "Multiplier of font size (1.2 to 2.0)",
            line_height,
            &[1.2, 1.3, 1.4, 1.5, 1.6, 1.8, 2.0],
        ),
        boolean(
            "Editor",
            "editor.fontLigatures",
            "Font Ligatures",
            "Enable or disable programming ligatures",
            font_ligatures,
        ),
        number(
            "Editor",
            "editor.tabWidth",
            "Tab Size",
            "Number of columns a tab character occupies",
            tab_width,
            &[2.0, 4.0, 8.0],
        ),
        enumeration(
            "Editor",
            "editor.indentStyle",
            "Indent Style",
            "Indentation character (space or tab)",
            indent_style,
            &["space", "tab"],
        ),
        boolean(
            "Editor",
            "editor.showWhitespace",
            "Show Whitespace",
            "Mark spaces with dots and tabs with horizontal strokes",
            resolved["editor.showWhitespace"].as_bool().unwrap_or(false),
        ),
        boolean(
            "Editor",
            "editor.wordWrap",
            "Word Wrap",
            "Wrap lines exceeding the viewport",
            word_wrap,
        ),
        number(
            "Editor",
            "editor.distractionFreeColumnWidth",
            "Distraction Free Column Width",
            "Character width of centered text in distraction free mode",
            df_col,
            &[72.0, 80.0, 90.0, 100.0, 120.0],
        ),
        enumeration(
            "Appearance",
            "workbench.colorTheme",
            "Color Theme",
            "Visual color palette. \"system\" follows the OS appearance",
            theme,
            crate::color_scheme::theme_setting_options(),
        ),
        enumeration(
            "Appearance",
            "workbench.icon",
            "App Icon",
            "Dock icon. corner is the mark. classic is the previous icon",
            icon,
            &["corner", "classic"],
        ),
        boolean(
            "Appearance",
            "editor.minimap",
            "Show Minimap",
            "Display the code overview rail on the right edge of the editor",
            minimap,
        ),
        boolean(
            "Appearance",
            "workbench.reduceMotion",
            "Reduce Motion",
            "Keep carets steady and skip overlay transitions",
            resolved["workbench.reduceMotion"]
                .as_bool()
                .unwrap_or(false),
        ),
        action(
            "Appearance",
            "Color Theme Picker",
            "Preview and compare all 20 bundled themes live over your code",
            "Open Picker",
            "preferences.color_theme",
            true,
        ),
        enumeration(
            "Keys",
            "workbench.keymap",
            "Keymap Preset",
            "Keyboard shortcut mapping profile",
            keymap,
            &["sublime", "vscode", "jetbrains"],
        ),
        action(
            "Keys",
            "Command Palette & Shortcuts",
            "Search every command and inspect its active keyboard shortcut",
            "Browse Commands",
            "palette.open",
            true,
        ),
        boolean(
            "Files",
            "editor.trimTrailingWhitespace",
            "Trim Trailing Whitespace",
            "Remove whitespace at end of lines on save",
            trim_ws,
        ),
        boolean(
            "Files",
            "editor.trimTrailingWhitespacePreserveCursor",
            "Preserve Whitespace On Caret",
            "Keep trailing whitespace on lines with active cursors",
            preserve_cursor,
        ),
        boolean(
            "Files",
            "editor.insertFinalNewline",
            "Insert Final Newline",
            "Ensure file ends with a trailing newline",
            final_nl,
        ),
        action(
            "Files",
            "User Settings File",
            "Edit ~/.config/lux/settings.json directly with schema completion",
            "Open JSON",
            "preferences.open_settings_json",
            true,
        ),
        action(
            "Files",
            "Import from VS Code",
            "Copy compatible font, indentation, and save settings from VS Code",
            "Import",
            "preferences.import_vscode",
            false,
        ),
        action(
            "Files",
            "Import from Sublime Text",
            "Copy compatible font, indentation, and save settings from Sublime Text",
            "Import",
            "preferences.import_sublime",
            false,
        ),
        action(
            "Files",
            "Undo Last Settings Import",
            "Restore the previous JSONC file if no later edits were made in this session",
            "Undo Import",
            "preferences.undo_import",
            false,
        ),
        boolean(
            "Git",
            "git.gutterIndicators",
            "Gutter Change Indicators",
            "Show added, modified, and removed line bars in the gutter and minimap",
            git_gutter,
        ),
        boolean(
            "Git",
            "git.fileTreeBadges",
            "File Tree Status Badges",
            "Show Git status letters (M, A, U, D, C) and dim ignored paths in sidebar",
            git_badges,
        ),
        boolean(
            "Git",
            "git.statusBarBranch",
            "Status Bar Branch Indicator",
            "Show the active Git branch name and switcher in the status bar",
            git_branch,
        ),
        action(
            "Git",
            "Refresh Repository Status",
            "Re-scan working tree status, gutter diffs, and sidebar badges",
            "Refresh",
            "git.status",
            false,
        ),
        action(
            "Git",
            "Switch Branch",
            "Open the branch picker to checkout another branch",
            "Switch Branch",
            "git.switch_branch",
            true,
        ),
        action(
            "Git",
            "Commit Staged Changes",
            "Open the commit prompt for currently staged repository changes",
            "Commit",
            "git.commit_staged",
            true,
        ),
        action(
            "Git",
            "View Current File Diff",
            "Open a unified diff tab comparing the active file against HEAD",
            "View Diff",
            "git.view_diff",
            true,
        ),
        action(
            "Git",
            "Git Blame",
            "Inspect line-by-line commit authorship for the active file",
            "Show Blame",
            "git.blame",
            true,
        ),
        action(
            "Git",
            "File History",
            "Open recent Git commit history for the active file in a new tab",
            "Show History",
            "git.history",
            true,
        ),
        action(
            "CLI",
            "Install 'lux' Command in PATH",
            "Link Lux.app/Contents/SharedSupport/bin/lux into /usr/local/bin or ~/.local/bin",
            "Install",
            "cli.install",
            false,
        ),
        action(
            "CLI",
            "Remove 'lux' Command from PATH",
            "Remove the installed lux command symlink from PATH",
            "Remove",
            "cli.uninstall",
            false,
        ),
    ]
}

fn number(
    category: &'static str,
    key: &'static str,
    label: &'static str,
    description: &'static str,
    value: f64,
    options: &'static [f64],
) -> SettingItem {
    SettingItem {
        category,
        key,
        label,
        description,
        kind: SettingKind::Number { value, options },
    }
}

fn boolean(
    category: &'static str,
    key: &'static str,
    label: &'static str,
    description: &'static str,
    value: bool,
) -> SettingItem {
    SettingItem {
        category,
        key,
        label,
        description,
        kind: SettingKind::Boolean { value },
    }
}

fn action(
    category: &'static str,
    label: &'static str,
    description: &'static str,
    button: &'static str,
    command: &'static str,
    close_panel: bool,
) -> SettingItem {
    SettingItem {
        category,
        key: command,
        label,
        description,
        kind: SettingKind::Action {
            button,
            command,
            close_panel,
        },
    }
}

fn enumeration(
    category: &'static str,
    key: &'static str,
    label: &'static str,
    description: &'static str,
    value: String,
    options: &'static [&'static str],
) -> SettingItem {
    SettingItem {
        category,
        key,
        label,
        description,
        kind: SettingKind::Enum { value, options },
    }
}
