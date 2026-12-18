use super::{App, formatting};
use crate::lsp::session::Binding;
use lux_core::buffer::Buffer;
use lux_lsp::{
    FileChange,
    async_lsp::lsp_types::{Url, WorkspaceEdit},
};
use std::path::PathBuf;

pub(super) struct Input {
    path: PathBuf,
    buffer: Buffer,
    dirty: bool,
    id: u64,
}

pub(super) struct Target {
    canonical: PathBuf,
    pub path: PathBuf,
    pub original: Buffer,
    pub id: Option<u64>,
    pub prepared: formatting::Prepared,
}

pub(super) struct Preview {
    pub targets: Vec<Target>,
    pub rows: Vec<String>,
}

pub(super) fn open_files(app: &App) -> Vec<Input> {
    app.documents
        .entries
        .iter()
        .filter_map(|entry| {
            Some(Input {
                path: entry.path.clone()?,
                buffer: entry.buffer.clone(),
                dirty: entry.is_dirty(),
                id: entry.buffer_id,
            })
        })
        .collect()
}

fn visible(text: &str) -> String {
    let mut result = text
        .chars()
        .take(100)
        .flat_map(char::escape_debug)
        .collect::<String>();
    if text.chars().nth(100).is_some() {
        result.push('…');
    }
    result
}

pub(super) fn prepare(
    edit: WorkspaceEdit,
    label: String,
    open: Vec<Input>,
    binding: &Binding,
) -> Result<Preview, String> {
    checked(edit, label, open, &binding.roots, Some(binding), None)
}

type Sources = std::collections::HashMap<(Url, u32), String>;

#[expect(
    clippy::disallowed_methods,
    reason = "only on the workspace-edit planning worker"
)]
fn checked(
    edit: WorkspaceEdit,
    label: String,
    open: Vec<Input>,
    roots: &(PathBuf, PathBuf),
    binding: Option<&Binding>,
    expected: Option<Sources>,
) -> Result<Preview, String> {
    use std::collections::BTreeMap;
    crate::ui_io::assert_off_ui_thread("workspace preview");
    if edit
        .change_annotations
        .as_ref()
        .is_some_and(|a| !a.is_empty())
    {
        return Err("Annotated changes are unsupported".into());
    }
    let versions = lux_lsp::workspace_versions(&edit);
    let mut changes = BTreeMap::new();
    for change in lux_lsp::preview_workspace_edit(&edit) {
        let FileChange::Edit { uri, edits } = change else {
            return Err("File creation, rename and deletion are unsupported".into());
        };
        changes.entry(uri).or_insert_with(Vec::new).extend(edits);
    }
    if changes.len() > 64 {
        return Err("Preview exceeds 64 files".into());
    }
    let mut targets = vec![];
    let mut rows = vec![label];
    let mut seen = std::collections::HashSet::new();
    let mut size = 0;
    for (uri, edits) in changes {
        let raw = uri
            .to_file_path()
            .map_err(|_| "Only local files can be edited")?;
        let path = raw.canonicalize().map_err(|e| e.to_string())?;
        let relative = path
            .strip_prefix(&roots.1)
            .map_err(|_| "Target outside the project")?;
        if !seen.insert(path.clone()) {
            return Err("Duplicate target path".into());
        }
        let meta = raw.symlink_metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.permissions().readonly() {
            return Err(format!("Not writable: {}", raw.display()));
        }
        let mut matches = open
            .iter()
            .filter(|input| input.path.canonicalize().ok().as_ref() == Some(&path));
        let current = matches.next();
        if matches.next().is_some() || current.is_some_and(|doc| doc.dirty) {
            return Err(format!(
                "Save or close duplicate tabs for {}",
                raw.display()
            ));
        }
        let canonical = Url::from_file_path(&path).map_err(|_| "Invalid path")?;
        // gopls uses version zero for a file that has never been opened.
        // Never treat it as a wildcard on an actual open document.
        let version = binding.and_then(|binding| {
            binding.sync.version(&canonical).or_else(|| {
                (current.is_none() && binding.session.language_id() == "go").then_some(0)
            })
        });
        if let Some(expected) = versions.get(&uri)
            && expected.iter().any(|v| Some(*v) != version)
        {
            return Err(format!("Obsolete version: {}", raw.display()));
        }
        let disk = Buffer::open(&path).map_err(|e| e.to_string())?;
        if disk.is_huge_file_mode() {
            return Err("Large files are read-only".into());
        }
        size += disk.len_bytes() + edits.iter().map(|e| e.new_text.len()).sum::<usize>();
        if size > 16 * 1024 * 1024 || rows.len() + edits.len() > 5000 {
            return Err("Workspace preview too large".into());
        }
        if current.is_some_and(|doc| doc.buffer.rope() != disk.rope()) {
            return Err(format!("Changed on disk: {}", raw.display()));
        }
        let original = current.map_or(disk, |doc| doc.buffer.clone());
        if let Some(expected) = &expected {
            for e in &edits {
                let line = e.range.start.line;
                if original.line_content(line as usize).as_ref()
                    != expected.get(&(uri.clone(), line))
                {
                    return Err(format!(
                        "Search result changed at {}:{}",
                        raw.display(),
                        line + 1
                    ));
                }
            }
        }
        let prepared = formatting::prepare(&original, edits.clone())?;
        if prepared.is_empty() {
            continue;
        }
        for e in edits {
            let old = original.text_range(
                formatting::offset(&original, e.range.start)?
                    ..formatting::offset(&original, e.range.end)?,
            );
            rows.push(format!(
                "{}:{}   {} → {}",
                relative.display(),
                e.range.start.line + 1,
                visible(&old),
                visible(&e.new_text)
            ));
        }
        targets.push(Target {
            canonical: path.clone(),
            path: current.map_or_else(|| roots.0.join(relative), |d| d.path.clone()),
            original,
            id: current.map(|d| d.id),
            prepared,
        });
    }
    if targets.is_empty() {
        return Err("No changes proposed".into());
    }
    Ok(Preview { targets, rows })
}

#[expect(
    clippy::disallowed_methods,
    reason = "canonicalize the search root on the planning worker"
)]
pub(super) fn excerpts(
    root: PathBuf,
    changes: Vec<super::Excerpt>,
    open: Vec<Input>,
) -> Result<Preview, String> {
    use lux_lsp::async_lsp::lsp_types::{Position, Range, TextEdit};
    let canonical = root.canonicalize().map_err(|e| e.to_string())?;
    let mut expected = Sources::new();
    let mut edits = std::collections::HashMap::<Url, Vec<TextEdit>>::new();
    for change in changes {
        if change.after.contains([
            '\n', '\r', '\0', '\u{000b}', '\u{000c}', '\u{0085}', '\u{2028}', '\u{2029}',
        ]) {
            return Err("Each excerpt must fit on one line".into());
        }
        let line = u32::try_from(change.line.checked_sub(1).ok_or("Missing source line")?)
            .map_err(|_| "Invalid line")?;
        let url = Url::from_file_path(change.path).map_err(|_| "Invalid search path")?;
        let range = Range::new(
            Position::new(line, 0),
            Position::new(line, change.before.encode_utf16().count() as u32),
        );
        if expected
            .insert((url.clone(), line), change.before)
            .is_some()
        {
            return Err("Conflicting edits to the same source line".into());
        }
        edits
            .entry(url)
            .or_default()
            .push(TextEdit::new(range, change.after));
    }
    let edit = WorkspaceEdit {
        changes: Some(edits),
        ..Default::default()
    };
    checked(
        edit,
        "Edit search excerpts".into(),
        open,
        &(root, canonical),
        None,
        Some(expected),
    )
}

#[expect(
    clippy::disallowed_methods,
    reason = "Recheck on the acceptance worker before touching tabs"
)]
pub(super) fn revalidate(plan: Preview) -> Result<Preview, String> {
    crate::ui_io::assert_off_ui_thread("workspace accept");
    for target in &plan.targets {
        let path = &target.path;
        let meta = path.symlink_metadata().map_err(|e| e.to_string())?;
        if !meta.is_file()
            || meta.permissions().readonly()
            || path.canonicalize().ok().as_ref() != Some(&target.canonical)
        {
            return Err(format!(
                "Target unavailable during review: {}",
                path.display()
            ));
        }
        let disk = Buffer::open(path).map_err(|e| e.to_string())?;
        if disk.is_huge_file_mode()
            || disk.rope() != target.original.rope()
            || disk.encoding() != target.original.encoding()
            || disk.eol() != target.original.eol()
        {
            return Err(format!("Changed during review: {}", path.display()));
        }
    }
    Ok(plan)
}
