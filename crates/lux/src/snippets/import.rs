//! Import one complete snippet file. No commands or transforms are executed.
use std::io::{Read, Write};
use std::path::Path;

use lux_platform::{FileDialogOptions, PlatformContext};

use super::parser::{RawSnippet, parse_json_snippets, parse_sublime_snippet};
use crate::app::App;
use crate::ui_io::{self, Done};

const EXTENSIONS: [&str; 3] = ["sublime-snippet", "code-snippets", "json"];
const MAX_BYTES: u64 = 4 << 20;

pub(super) fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| EXTENSIONS.contains(&ext))
}

pub(crate) fn pick(app: &mut App, ctx: &dyn PlatformContext) {
    let dialogs = ctx.background_dialogs();
    let options = FileDialogOptions {
        title: Some("Import Snippets".into()),
        starting_directory: app.workspace_root(),
        filters: vec![("Snippets".into(), EXTENSIONS.map(String::from).to_vec())],
    };
    let dir = app.ui.settings.settings_path.with_file_name("snippets");
    ui_io::spawn_serial(app, Some(ctx), move || {
        let path = dialogs.pick_file(&options)?;
        Some(Done::SnippetsImported(import(&path, &dir)))
    });
}

pub(crate) fn finish(app: &mut App, result: Result<Vec<RawSnippet>, String>) {
    let message = match result {
        Ok(entries) => {
            let count = entries.len();
            for entry in entries {
                app.ui.snippets.registry.add_raw(entry);
            }
            format!("Imported {count} snippet entries")
        }
        Err(reason) => format!("Snippets not imported: {reason}"),
    };
    app.documents.message = Some(message.clone());
    app.ui.announcement = Some(message);
    app.scheduler.invalidate_all();
}

#[expect(
    clippy::disallowed_methods,
    reason = "snippet I/O is confined to the serial worker"
)]
fn import(path: &Path, dir: &Path) -> Result<Vec<RawSnippet>, String> {
    ui_io::assert_off_ui_thread("snippet import");
    let source = std::fs::File::open(path).map_err(|e| e.to_string())?;
    if !source.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("select a regular file".into());
    }
    let mut body = String::new();
    source
        .take(MAX_BYTES + 1)
        .read_to_string(&mut body)
        .map_err(|e| e.to_string())?;
    if body.len() as u64 > MAX_BYTES {
        return Err("file exceeds 4 MiB".into());
    }
    let entries = parse(path, &body)?;
    let name = path.file_name().ok_or("missing filename")?;
    let target = dir.join(name);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // Never truncate an existing user file, even when two imports race.
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    file.write_all(body.as_bytes())
        .and_then(|_| file.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    file.persist_noclobber(&target)
        .map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(entries)
}

pub(super) fn parse(path: &Path, body: &str) -> Result<Vec<RawSnippet>, String> {
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("snippet");
    let entries = match path.extension().and_then(|ext| ext.to_str()) {
        Some("sublime-snippet") => {
            vec![parse_sublime_snippet(body, name).ok_or("invalid Sublime snippet")?]
        }
        Some("json" | "code-snippets") => parse_json_snippets(body, name)?,
        _ => return Err("expected .sublime-snippet, .code-snippets or .json".into()),
    };
    if entries.is_empty() {
        return Err("empty file".into());
    }
    for entry in &entries {
        validate(&entry.content).map_err(|e| format!("{}: {e}", entry.name))?;
    }
    Ok(entries)
}

// Accept only the grammar the core can expand. Reject transforms, choices,
// nested tab stops and variables rather than silently deleting their syntax.
fn validate(template: &str) -> Result<(), &'static str> {
    if template.is_empty() {
        return Err("empty snippet body");
    }
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next().ok_or("trailing escape")?;
            }
            '$' => {
                let braced = chars.next_if_eq(&'{').is_some();
                let mut digits = String::new();
                while let Some(d) = chars.next_if(char::is_ascii_digit) {
                    digits.push(d);
                }
                if digits.is_empty() {
                    return Err("unsupported variable or unescaped dollar sign");
                }
                digits
                    .parse::<u32>()
                    .map_err(|_| "placeholder number too large")?;
                if !braced {
                    continue;
                }
                match chars.next() {
                    Some('}') => continue,
                    Some(':') => {}
                    Some('/' | '|') => return Err("unsupported transform or choice"),
                    _ => return Err("invalid placeholder"),
                }
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some('\\') => {
                            chars.next().ok_or("trailing escape")?;
                        }
                        Some('$') => return Err("unsupported nested placeholder or variable"),
                        Some(_) => {}
                        None => return Err("unclosed placeholder"),
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::tests::Context;
    use crate::snippets::{SnippetRegistry, dispatch};
    use lux_core::multicursor::MultiCursor;
    use lux_core::position::Position;
    use lux_core::selection::Selection;
    use lux_platform::dialog::SaveDecision;

    #[test]
    fn command_imports_mirrors_and_escaped_dollars_and_persists_without_overwriting() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("prices.code-snippets");
        let body = r#"{
            // The first placeholder has two occurrences.
            "Price": { "prefix": ["price", "prc"], "body": ["\\$5: ${1:cost}", "$1$0"] }
        }"#;
        std::fs::write(&file, body).unwrap();
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.ui.settings.settings_path = temp.path().join("settings.json");
        let ctx = Context::new(Some(file.clone()), None, SaveDecision::Discard);
        crate::palette::execute_command(&mut app, &ctx, "snippet.import");
        ui_io::finish_all(&mut app, &ctx);
        assert_eq!(
            app.documents.message.as_deref(),
            Some("Imported 2 snippet entries")
        );

        app.buffer = lux_core::buffer::Buffer::from_bytes(b"prc").unwrap();
        app.cursors = MultiCursor::new(Selection::cursor(Position::document_end(&app.buffer)));
        assert!(dispatch::try_expand_snippet_trigger(&mut app));
        assert_eq!(app.buffer.text(), "$5: cost\ncost");
        assert!(dispatch::handle_snippet_text_input(&mut app, "€"));
        assert_eq!(app.buffer.text(), "$5: €\n€");

        let saved = temp.path().join("snippets");
        let mut registry = SnippetRegistry::new();
        registry.load_from_dir(&saved);
        assert!(registry.find_by_trigger("price", None).is_some());
        std::fs::write(&file, body.replace("cost", "other")).unwrap();
        assert!(import(&file, &saved).is_err());
        assert_eq!(
            std::fs::read_to_string(saved.join("prices.code-snippets")).unwrap(),
            body
        );
    }

    #[test]
    fn invalid_entries_abort_the_entire_file_and_explain_why() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("bad.json");
        let dest = temp.path().join("snippets");
        for (invalid, reason) in [
            ("${1|a,b|}", "choice"),
            ("${1/regex/replacement/}", "transform"),
            ("$TM_FILENAME", "variable"),
            ("${1:${2:inner}}", "nested"),
            ("$98765432109", "too large"),
            ("${1:unfinished", "unclosed"),
        ] {
            let entries = serde_json::json!({"A":{"body":"ok"},"B":{"body":invalid}});
            std::fs::write(&file, entries.to_string()).unwrap();
            let error = import(&file, &dest).unwrap_err();
            assert!(error.contains(reason) && error.contains("B:"), "{error}");
            assert!(!dest.exists());
        }
    }
}
