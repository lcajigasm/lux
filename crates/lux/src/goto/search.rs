//! Candidate collection and query search logic for Goto Anything.

use super::display::{candidate, file_row, home};
use super::{GotoItem, GotoItemKind};
use lux_search::fuzzy::{char_spans, substring_span};
use lux_ui::goto_anything::{self, RecentFiles};

/// Item paths that name the current document when it has no file.
const CURRENT: &str = "current";
const CURRENT_DOCUMENT: &str = "Current document";

pub(super) fn names_unsaved_current(path: &str) -> bool {
    path == CURRENT || path == CURRENT_DOCUMENT
}

pub(super) fn collect_candidates(app: &crate::app::App) -> Vec<String> {
    let mut list = Vec::new();
    // An open tab under the folder is listed by its folder-relative path,
    // the same string the folder index yields, so the file appears once.
    let root = app
        .ui
        .sidebar
        .as_ref()
        .and_then(|sidebar| sidebar.workspace_root.as_deref());

    // 1. Open tabs
    for tab in app.documents.tabs.tabs() {
        if let Some(entry) = app.documents.entries.iter().find(|e| e.tab_id == tab.id) {
            if let Some(path) = &entry.path {
                let s = candidate(path, root);
                if !list.contains(&s) {
                    list.push(s);
                }
            } else if !list.contains(&tab.title) {
                list.push(tab.title.clone());
            }
        }
    }

    // 2. Current document path, or the file the process was asked to
    // open. Goto is built before that buffer exists, so a `--goto file`
    // launch would otherwise list nothing.
    if let Some(path) = app
        .documents
        .path
        .as_ref()
        .or(app.documents.initial_path.as_ref())
    {
        let s = candidate(path, root);
        if !list.contains(&s) {
            list.push(s);
        }
    }

    // 3. Workspace files if folder is opened in sidebar
    if let Some(sidebar) = &app.ui.sidebar
        && let Some(root) = &sidebar.workspace_root
        && let Ok(index) = lux_workspace::WorkspaceIndex::build(root)
    {
        for f in index.files() {
            let rel = f.strip_prefix(root).unwrap_or(f);
            let s = rel.to_string_lossy().to_string();
            if !list.contains(&s) {
                list.push(s);
            }
        }
    }

    list
}

pub(super) fn compute_items(
    app: &crate::app::App,
    raw_query: &str,
    cached_candidates: &[String],
    recent_files: &RecentFiles,
) -> Vec<GotoItem> {
    let query = lux_ui::goto_anything::Query::parse(raw_query);

    // 1. Symbol mode: "@symbol" or "file@symbol"
    if let Some(sym_query) = &query.symbol {
        return compute_symbol_results(app, &query.text, sym_query, cached_candidates);
    }

    // 2. Term search mode: "#term" or "file#term"
    if let Some(term_query) = &query.term {
        return compute_term_results(app, &query.text, term_query, cached_candidates);
    }

    // 3. Line mode: ":line", ":line:col", "file:line", "file:line:col"
    if raw_query.starts_with(':') || query.line.is_some() {
        return compute_line_results(app, &query, cached_candidates, recent_files);
    }

    // 4. File search mode
    let candidate_strs = cached_candidates.iter().map(String::as_str);
    let matches = goto_anything::search_with_recency(raw_query, candidate_strs, recent_files);
    let home = home();
    matches
        .into_iter()
        .map(|m| {
            let hits = char_spans(m.path, &m.indices);
            file_item(m.path, &hits, home.as_deref(), String::new(), m.line, m.col)
        })
        .collect()
}

/// A file result: its name over its folder-relative or `~` path.
fn file_item(
    path: &str,
    hits: &[std::ops::Range<usize>],
    home: Option<&str>,
    detail: String,
    line: Option<u32>,
    col: Option<u32>,
) -> GotoItem {
    let row = file_row(path, hits, home);
    GotoItem {
        label: row.name,
        hits: row.name_hits,
        detail,
        subtitle: row.path,
        subtitle_hits: row.path_hits,
        path: path.to_string(),
        line,
        col,
        kind: GotoItemKind::File { line, col },
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "Goto Anything interactive search: reads file not in entries; spawn worker + generation counter (TODO.md Q-02)"
)]
fn compute_symbol_results(
    app: &crate::app::App,
    file_filter: &str,
    sym_query: &str,
    cached_candidates: &[String],
) -> Vec<GotoItem> {
    let (target_path, symbols) = if file_filter.is_empty() {
        let path = app
            .documents
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| CURRENT.to_string());
        let lang = app
            .syntax
            .as_ref()
            .map(|s| s.language)
            .or_else(|| app.documents.language());
        let syms = if let Some(lang) = lang {
            let mut doc = lux_syntax::Document::new(lang);
            let text = app.buffer.text();
            doc.set_text(&text);
            lux_syntax::symbols::document_symbols(&doc, &text)
        } else {
            lux_syntax::symbols::extract_symbols_from_source(&app.buffer.text(), Some(&path))
        };
        (path, syms)
    } else {
        let best_file = best_file_candidate(file_filter, cached_candidates);
        let path = best_file.unwrap_or_else(|| file_filter.to_string());
        let syms = if let Some(entry) = app
            .documents
            .entries
            .iter()
            .find(|e| e.path.as_ref().is_some_and(|p| p.to_string_lossy() == path))
        {
            lux_syntax::symbols::extract_symbols_from_source(&entry.buffer.text(), Some(&path))
        } else if let Ok(content) = std::fs::read_to_string(&path) {
            lux_syntax::symbols::extract_symbols_from_source(&content, Some(&path))
        } else {
            Vec::new()
        };
        (path, syms)
    };

    let sym_query_lower = sym_query.to_lowercase();
    symbols
        .into_iter()
        .filter(|s| {
            if sym_query.is_empty() {
                true
            } else {
                s.name.to_lowercase().contains(&sym_query_lower)
            }
        })
        .map(|s| GotoItem {
            subtitle: String::new(),
            subtitle_hits: Vec::new(),
            hits: substring_span(&s.name, sym_query).into_iter().collect(),
            label: s.name,
            detail: format!("{} :{}", s.kind.badge(), s.line),
            path: target_path.clone(),
            line: Some(s.line),
            col: Some(s.column),
            kind: GotoItemKind::Symbol {
                kind_badge: s.kind.badge(),
                line: s.line,
                col: s.column,
            },
        })
        .collect()
}

#[expect(
    clippy::disallowed_methods,
    reason = "Goto Anything interactive search: reads file not in entries; spawn worker + generation counter (TODO.md Q-02)"
)]
fn compute_term_results(
    app: &crate::app::App,
    file_filter: &str,
    term_query: &str,
    cached_candidates: &[String],
) -> Vec<GotoItem> {
    let (target_path, content) = if file_filter.is_empty() {
        let path = app
            .documents
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| CURRENT.to_string());
        (path, app.buffer.text())
    } else {
        let best_file = best_file_candidate(file_filter, cached_candidates);
        let path = best_file.unwrap_or_else(|| file_filter.to_string());
        let text = if let Some(entry) = app
            .documents
            .entries
            .iter()
            .find(|e| e.path.as_ref().is_some_and(|p| p.to_string_lossy() == path))
        {
            entry.buffer.text()
        } else {
            std::fs::read_to_string(&path).unwrap_or_default()
        };
        (path, text)
    };

    let term_lower = term_query.to_lowercase();
    let mut items = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let line_num = (idx + 1) as u32;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if term_query.is_empty() || trimmed.to_lowercase().contains(&term_lower) {
            items.push(GotoItem {
                subtitle: String::new(),
                subtitle_hits: Vec::new(),
                label: trimmed.to_string(),
                hits: substring_span(trimmed, term_query).into_iter().collect(),
                detail: format!(":{}", line_num),
                path: target_path.clone(),
                line: Some(line_num),
                col: Some(1),
                kind: GotoItemKind::Term {
                    line: line_num,
                    col: 1,
                    preview: trimmed.to_string(),
                },
            });
            if items.len() >= 60 {
                break;
            }
        }
    }
    items
}

fn compute_line_results(
    app: &crate::app::App,
    query: &lux_ui::goto_anything::Query,
    cached_candidates: &[String],
    recent_files: &RecentFiles,
) -> Vec<GotoItem> {
    if query.text.is_empty() {
        let path = app
            .documents
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| CURRENT_DOCUMENT.to_string());
        let detail = match (query.line, query.col) {
            (Some(l), Some(c)) => format!(":line {l}:{c}"),
            (Some(l), None) => format!(":line {l}"),
            _ => ":line".to_string(),
        };
        vec![file_item(
            &path,
            &[],
            home().as_deref(),
            detail,
            query.line,
            query.col,
        )]
    } else {
        let candidate_strs = cached_candidates.iter().map(String::as_str);
        let matches = goto_anything::search_with_recency(&query.text, candidate_strs, recent_files);
        let detail = match (query.line, query.col) {
            (Some(l), Some(c)) => format!(":line {l}:{c}"),
            (Some(l), None) => format!(":line {l}"),
            _ => ":line".to_string(),
        };
        let home = home();
        matches
            .into_iter()
            .map(|m| {
                let hits = char_spans(m.path, &m.indices);
                file_item(
                    m.path,
                    &hits,
                    home.as_deref(),
                    detail.clone(),
                    query.line,
                    query.col,
                )
            })
            .collect()
    }
}

fn best_file_candidate(file_filter: &str, cached_candidates: &[String]) -> Option<String> {
    let candidate_strs = cached_candidates.iter().map(String::as_str);
    let matches = goto_anything::search(file_filter, candidate_strs);
    matches.first().map(|m| m.path.to_string())
}
