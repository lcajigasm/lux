//! Streams a Find in Files run into the `Find Results` tab.
//!
//! The search runs on `lux-search` worker threads. Each worker hands over
//! one batch per file and wakes the platform loop through the session
//! waker; `background_event` then calls [`pump`], which drains a bounded
//! slice within the frame budget and appends it to the tab. When more
//! batches remain queued, `pump` re-wakes the loop so no frame stalls.
//! When the workers finish, the summary line (plus any cap or non-UTF-8
//! file report) is written. Starting another run drops this one, which
//! cancels its workers.

use std::path::{Path, PathBuf};
use std::time::Duration;

use lux_search::find_in_files::{SearchMatch, SearchOptions, SearchStream, find_in_files_notify};

use crate::app::App;

use crate::find_results::TAB_TITLE;

/// Maximum batches drained per UI wake so streaming stays well within a 16 ms frame.
const MAX_BATCHES_PER_PUMP: usize = 64;
/// Time budget per UI wake when draining search results.
const PUMP_BUDGET: Duration = Duration::from_millis(4);
/// Maximum non-UTF-8 file paths listed individually in the Find Results footer.
const MAX_REPORTED_NON_UTF8: usize = 20;

#[derive(Debug)]
pub(crate) struct FindRun {
    stream: SearchStream,
    root: PathBuf,
    last_path: Option<PathBuf>,
    last_line: Option<u64>,
    files_with_matches: usize,
    has_context: bool,
}

/// Appends `m` (and any context lines) in Sublime's layout, opening a new
/// path block when the file changes. The block's path is shown relative to
/// `root` when it is under it. Returns true when `m` starts a new file.
pub(crate) fn push_match(
    out: &mut String,
    last_path: &mut Option<PathBuf>,
    last_line: &mut Option<u64>,
    root: Option<&Path>,
    has_context: bool,
    m: &SearchMatch,
) -> bool {
    let new_file = last_path.as_deref() != Some(m.path.as_path());
    if new_file {
        if last_path.is_some() {
            out.push('\n');
        }
        let shown = root
            .and_then(|root| m.path.strip_prefix(root).ok())
            .filter(|relative| !relative.as_os_str().is_empty())
            .unwrap_or(&m.path);
        out.push_str(&format!("{}:\n", shown.display()));
        *last_path = Some(m.path.clone());
        *last_line = None;
    }

    let first_line = m
        .before_context
        .first()
        .map_or(m.line_number, |(num, _)| *num);
    if !new_file
        && has_context
        && let Some(prev) = *last_line
        && first_line > prev + 1
    {
        out.push_str("  ....\n");
    }

    for (num, text) in &m.before_context {
        if last_line.is_none_or(|prev| *num > prev) {
            let trimmed = text.trim_end_matches(['\r', '\n']);
            out.push_str(&format!("  {:>4}  {}\n", num, trimmed));
            *last_line = Some(*num);
        }
    }

    let line = m.line.trim_end_matches(['\r', '\n']);
    out.push_str(&format!("  {:>4}: {}\n", m.line_number, line));
    *last_line = Some(m.line_number);

    for (num, text) in &m.after_context {
        if last_line.is_none_or(|prev| *num > prev) {
            let trimmed = text.trim_end_matches(['\r', '\n']);
            out.push_str(&format!("  {:>4}  {}\n", num, trimmed));
            *last_line = Some(*num);
        }
    }

    new_file
}

pub(crate) fn summary(
    matches: usize,
    files: usize,
    searched: usize,
    capped: bool,
    non_utf8: &[PathBuf],
    root: Option<&Path>,
) -> String {
    let plural =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let lead = if matches == 0 { "" } else { "\n" };
    let cap_note = if capped {
        format!(", capped at {matches}")
    } else {
        String::new()
    };
    let mut out = format!(
        "{lead}{} across {} ({} searched{cap_note})\n",
        plural(matches, "match", "matches"),
        plural(files, "file", "files"),
        plural(searched, "file", "files"),
    );
    if !non_utf8.is_empty() {
        out.push_str(&format!(
            "\nSkipped {} non-UTF-8 {}:\n",
            non_utf8.len(),
            if non_utf8.len() == 1 { "file" } else { "files" }
        ));
        for path in non_utf8.iter().take(MAX_REPORTED_NON_UTF8) {
            let shown = root
                .and_then(|r| path.strip_prefix(r).ok())
                .filter(|rel| !rel.as_os_str().is_empty())
                .unwrap_or(path);
            out.push_str(&format!("  {}\n", shown.display()));
        }
        if non_utf8.len() > MAX_REPORTED_NON_UTF8 {
            out.push_str(&format!(
                "  ... and {} more\n",
                non_utf8.len() - MAX_REPORTED_NON_UTF8
            ));
        }
    }
    out
}

/// Starts a run: cancels the previous one, resets the tab to the header,
/// and lets the workers fill it in.
pub(crate) fn start(app: &mut App, root: &Path, query: &str, options: &SearchOptions) {
    app.ui.find_results_nav.run = None;
    app.ui.find_results_nav.matches.clear();
    app.ui.find_results_nav.active_index = None;
    app.ui.find_results_nav.highlight = None;
    let header = crate::find_results::header::header(
        query,
        Some(root),
        options.case_insensitive,
        options.whole_word,
    );
    let waker = app.ui.session.waker();
    match find_in_files_notify(root, query, options, waker) {
        Ok(stream) => {
            crate::find_results::open_find_results_tab(app, &header);
            app.ui.find_results_nav.run = Some(FindRun {
                stream,
                root: root.to_path_buf(),
                last_path: None,
                last_line: None,
                files_with_matches: 0,
                has_context: options.context_lines > 0,
            });
            pump(app);
        }
        Err(error) => {
            let text = format!("{header}{error}\n");
            crate::find_results::open_find_results_tab(app, &text);
        }
    }
}

/// Drains a bounded slice of whatever the workers have delivered. Called on
/// every background wake; does nothing when no run is active or nothing new
/// arrived. If more batches remain queued after the frame budget slice,
/// re-wakes the platform loop so streaming finishes without stalling frames.
pub(crate) fn pump(app: &mut App) {
    let Some(run) = app.ui.find_results_nav.run.as_mut() else {
        return;
    };
    let (fresh_slice, more_pending) = run.stream.poll_budgeted(MAX_BATCHES_PER_PUMP, PUMP_BUDGET);
    let fresh = fresh_slice.to_vec();
    let finished = run.stream.is_finished();
    if fresh.is_empty() && !finished && !more_pending {
        return;
    }
    let mut text = String::new();
    for m in &fresh {
        if push_match(
            &mut text,
            &mut run.last_path,
            &mut run.last_line,
            Some(&run.root),
            run.has_context,
            m,
        ) {
            run.files_with_matches += 1;
        }
    }
    if finished {
        let total = run.stream.matches().len();
        let capped = run.stream.is_capped();
        let non_utf8 = run.stream.non_utf8_files().to_vec();
        let root = run.root.clone();
        text.push_str(&summary(
            total,
            run.files_with_matches,
            run.stream.files_searched(),
            capped,
            &non_utf8,
            Some(&root),
        ));
        app.ui.find_results_nav.run = None;
    }
    app.ui.find_results_nav.matches.extend(fresh);
    if !text.is_empty() && !append_to_tab(app, &text) {
        // The tab was closed mid-run: dropping the run cancels the workers.
        app.ui.find_results_nav.run = None;
    } else if more_pending
        && app.ui.find_results_nav.run.is_some()
        && let Some(waker) = app.ui.session.waker()
    {
        waker();
    }
    app.scheduler.invalidate_all();
    if let Some(gpu) = &app.gpu_window {
        gpu.window.request_redraw();
    }
}

#[cfg(test)]
pub(crate) fn is_running(app: &App) -> bool {
    app.ui.find_results_nav.run.is_some()
}

fn append_to_tab(app: &mut App, text: &str) -> bool {
    let Some(tab_id) = app
        .documents
        .tabs
        .tabs()
        .iter()
        .find(|t| t.title == TAB_TITLE)
        .map(|t| t.id)
    else {
        return false;
    };
    if app.documents.active_tab == Some(tab_id) {
        let end = app.buffer.len_chars();
        app.buffer.insert(end, text);
        return true;
    }
    let Some(entry) = app
        .documents
        .entries
        .iter_mut()
        .find(|e| e.tab_id == tab_id)
    else {
        return false;
    };
    let end = entry.buffer.len_chars();
    entry.buffer.insert(end, text);
    true
}

/// Drains the Find/Replace panel's live result list on a background wake.
pub(crate) fn pump_panel(app: &mut App) {
    let Some(state) = app.ui.project_search.as_mut() else {
        return;
    };
    if state.stream.is_none() {
        return;
    }
    state.poll_stream();
    app.scheduler.invalidate_all();
    if let Some(gpu) = &app.gpu_window {
        gpu.window.request_redraw();
    }
}
