//! Find in Files (Phase 4 deliverable 4 + V-06): the embedded ripgrep engine —
//! `ignore` for `.gitignore`-aware, glob-filterable directory traversal;
//! `grep-searcher` + `grep-regex` for line-oriented regex search with match
//! columns, whole-word matching, context lines, result cap, unsaved buffer
//! search, and non-UTF-8 file reporting.

use std::collections::HashSet;
use std::error::Error as StdError;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use grep_regex::RegexMatcherBuilder;
use ignore::overrides::{Override, OverrideBuilder};
use ignore::{Match as IgnoreMatch, WalkBuilder, WalkState};

#[path = "find_in_files_engine.rs"]
mod engine;

use engine::{FileResult, build_column_regex, build_searcher, search_one_file, search_slice};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub path: PathBuf,
    pub line_number: u64,
    /// 1-based character column of the first match on `line` (0 if unknown).
    pub column: usize,
    pub line: String,
    /// Context lines immediately preceding this match, `(1-based line_number, text)`.
    pub before_context: Vec<(u64, String)>,
    /// Context lines immediately following this match, `(1-based line_number, text)`.
    pub after_context: Vec<(u64, String)>,
}

/// An in-memory buffer whose unsaved edits supersede any file at `path` on disk
/// (or represent an untitled buffer with no file on disk).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsavedBuffer {
    pub path: PathBuf,
    pub text: String,
}

/// `includes`/`excludes` are plain glob patterns (`*.rs`, `src/**`, no
/// leading `!`) — `find_in_files` adds the `!` that marks an exclude glob
/// internally, matching `--iglob`/`--glob !pattern` in ripgrep itself
/// rather than asking callers to know that syntax.
#[derive(Debug, Clone, Default)]
pub struct SearchOptions {
    pub case_insensitive: bool,
    pub whole_word: bool,
    pub context_lines: usize,
    /// Maximum number of matches to collect before stopping (`None` = unlimited).
    pub max_results: Option<usize>,
    pub includes: Vec<String>,
    pub excludes: Vec<String>,
    /// Open dirty/untitled buffers searched in memory instead of disk.
    pub unsaved_buffers: Vec<UnsavedBuffer>,
}

#[derive(Debug)]
pub enum SearchError {
    InvalidPattern(String),
    InvalidGlob(String),
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchError::InvalidPattern(msg) => write!(f, "invalid search pattern: {msg}"),
            SearchError::InvalidGlob(msg) => write!(f, "invalid include/exclude glob: {msg}"),
        }
    }
}

impl StdError for SearchError {}

/// Called from a search worker thread when new results (or the end of the
/// search) are ready to be drained. The desktop shell passes its platform
/// loop waker here, so the UI drains on an event instead of polling.
pub type Notify = Arc<dyn Fn() + Send + Sync>;

enum Batch {
    Matches(Vec<SearchMatch>),
    NonUtf8(PathBuf),
}

/// State shared between a [`SearchStream`] and its worker threads.
pub(super) struct Progress {
    pub(super) cancelled: AtomicBool,
    pub(super) files_searched: AtomicUsize,
    pub(super) matches_found: AtomicUsize,
    pub(super) capped: AtomicBool,
    /// Set by the consumer before it drains; the first worker to deliver a
    /// batch after that clears it and wakes. Wakes are coalesced to one per
    /// drain, however many files report in between.
    wake_armed: AtomicBool,
    notify: Option<Notify>,
}

impl Progress {
    fn batch_ready(&self) {
        if self.wake_armed.swap(false, Ordering::AcqRel) {
            self.wake();
        }
    }

    fn wake(&self) {
        if !self.cancelled.load(Ordering::Acquire)
            && let Some(notify) = &self.notify
        {
            notify();
        }
    }

    /// Wakes on finish unless explicitly cancelled (still wakes when stopped by cap).
    fn wake_finish(&self) {
        if (!self.cancelled.load(Ordering::Acquire) || self.capped.load(Ordering::Acquire))
            && let Some(notify) = &self.notify
        {
            notify();
        }
    }
}

impl fmt::Debug for Progress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Progress")
            .field("cancelled", &self.cancelled)
            .field("files_searched", &self.files_searched)
            .field("capped", &self.capped)
            .finish_non_exhaustive()
    }
}

/// One project-wide search: results stream in on a background thread pool
/// (`ignore::WalkParallel`) as they're found, one batch per file, so a
/// file's matches always arrive together. `poll` drains whatever has
/// arrived without blocking; `poll_budgeted` bounds per-frame drain time;
/// `wait_until_done` blocks until the whole tree has been searched.
#[derive(Debug)]
pub struct SearchStream {
    rx: Receiver<Batch>,
    progress: Arc<Progress>,
    matches: Vec<SearchMatch>,
    non_utf8: Vec<PathBuf>,
    current: Option<usize>,
    finished: bool,
}

impl Drop for SearchStream {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl SearchStream {
    /// Drains whatever matches have arrived since the last call, without
    /// blocking. Returns just the newly received matches (also appended to
    /// what `matches()` returns).
    pub fn poll(&mut self) -> &[SearchMatch] {
        let start = self.matches.len();
        // Arm before draining: a batch sent after the drain ends wakes again.
        self.progress.wake_armed.store(true, Ordering::Release);
        loop {
            match self.rx.try_recv() {
                Ok(Batch::Matches(batch)) => self.matches.extend(batch),
                Ok(Batch::NonUtf8(path)) => self.non_utf8.push(path),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.finished = true;
                    break;
                }
            }
        }
        self.settle_current();
        &self.matches[start..]
    }

    /// Drains up to `max_batches` batches or until `budget` elapses so the UI
    /// thread stays within its frame budget on huge result floods. Returns
    /// `(newly_drained_matches, more_pending)` where `more_pending` is `true`
    /// when the drain stopped due to budget/limit rather than emptying the
    /// channel.
    pub fn poll_budgeted(
        &mut self,
        max_batches: usize,
        budget: Duration,
    ) -> (&[SearchMatch], bool) {
        let start = self.matches.len();
        let started_at = Instant::now();
        self.progress.wake_armed.store(true, Ordering::Release);
        let mut batches = 0usize;
        let mut more_pending = false;
        loop {
            if batches >= max_batches || (batches > 0 && started_at.elapsed() >= budget) {
                more_pending = true;
                break;
            }
            match self.rx.try_recv() {
                Ok(Batch::Matches(batch)) => {
                    self.matches.extend(batch);
                    batches += 1;
                }
                Ok(Batch::NonUtf8(path)) => {
                    self.non_utf8.push(path);
                    batches += 1;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.finished = true;
                    break;
                }
            }
        }
        self.settle_current();
        (&self.matches[start..], more_pending)
    }

    /// Blocks until the search has fully finished (every worker thread's
    /// sender has been dropped), pulling in every remaining match.
    pub fn wait_until_done(&mut self) {
        while let Ok(batch) = self.rx.recv() {
            match batch {
                Batch::Matches(m) => self.matches.extend(m),
                Batch::NonUtf8(p) => self.non_utf8.push(p),
            }
        }
        self.finished = true;
        self.settle_current();
    }

    fn settle_current(&mut self) {
        if self.current.is_none() && !self.matches.is_empty() {
            self.current = Some(0);
        }
    }

    pub fn matches(&self) -> &[SearchMatch] {
        &self.matches
    }

    /// Paths skipped because they contained binary or non-UTF-8 data.
    pub fn non_utf8_files(&self) -> &[PathBuf] {
        &self.non_utf8
    }

    /// Whether the search stopped early because `SearchOptions::max_results`
    /// was reached.
    pub fn is_capped(&self) -> bool {
        self.progress.capped.load(Ordering::Acquire)
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Files the workers have opened and searched so far (not just those
    /// with matches). Final once `is_finished` is true.
    pub fn files_searched(&self) -> usize {
        self.progress.files_searched.load(Ordering::Acquire)
    }

    /// Stops the workers: the walk quits and in-flight files stop at their
    /// next match. No further wakes are sent.
    pub fn cancel(&self) {
        self.progress.cancelled.store(true, Ordering::Release);
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current(&self) -> Option<SearchMatch> {
        self.current.map(|i| self.matches[i].clone())
    }

    /// Moves to the next match, wrapping past the last back to the first.
    /// `None` if nothing has arrived yet.
    pub fn next_match(&mut self) -> Option<SearchMatch> {
        let len = self.matches.len();
        if len == 0 {
            return None;
        }
        let i = self.current.map_or(0, |i| (i + 1) % len);
        self.current = Some(i);
        Some(self.matches[i].clone())
    }

    /// Moves to the previous match, wrapping past the first back to the
    /// last. `None` if nothing has arrived yet.
    pub fn previous_match(&mut self) -> Option<SearchMatch> {
        let len = self.matches.len();
        if len == 0 {
            return None;
        }
        let i = self.current.map_or(len - 1, |i| (i + len - 1) % len);
        self.current = Some(i);
        Some(self.matches[i].clone())
    }
}

/// Starts a `.gitignore`-aware, glob-filterable regex search over `root`
/// for `pattern`, streaming matches back through the returned
/// [`SearchStream`] as a real multi-threaded traversal finds them.
pub fn find_in_files(
    root: impl AsRef<Path>,
    pattern: &str,
    options: &SearchOptions,
) -> Result<SearchStream, SearchError> {
    find_in_files_notify(root, pattern, options, None)
}

/// [`find_in_files`] that also calls `notify` from a worker thread whenever
/// a batch is ready after the last [`SearchStream::poll`], and once more
/// when the whole search has finished.
pub fn find_in_files_notify(
    root: impl AsRef<Path>,
    pattern: &str,
    options: &SearchOptions,
    notify: Option<Notify>,
) -> Result<SearchStream, SearchError> {
    let matcher = RegexMatcherBuilder::new()
        .case_insensitive(options.case_insensitive)
        .word(options.whole_word)
        .build(pattern)
        .map_err(|e| SearchError::InvalidPattern(e.to_string()))?;
    let column_re = Arc::new(build_column_regex(
        pattern,
        options.case_insensitive,
        options.whole_word,
    ));
    let root_path = root.as_ref().to_path_buf();
    let overrides = build_overrides(&root_path, &options.includes, &options.excludes)?;
    let buf_overrides = build_overrides(&root_path, &options.includes, &options.excludes)?;
    let has_includes = !options.includes.is_empty();
    let context_lines = options.context_lines;
    let max_results = options.max_results;
    let unsaved = options.unsaved_buffers.clone();

    let (tx, rx) = mpsc::channel();
    let walker = WalkBuilder::new(&root_path)
        .overrides(overrides)
        .require_git(false)
        .build_parallel();

    let progress = Arc::new(Progress {
        cancelled: AtomicBool::new(false),
        files_searched: AtomicUsize::new(0),
        matches_found: AtomicUsize::new(0),
        capped: AtomicBool::new(false),
        wake_armed: AtomicBool::new(true),
        notify,
    });
    let shared = Arc::clone(&progress);
    thread::spawn(move || {
        let mut unsaved_paths: HashSet<PathBuf> = HashSet::new();
        for buf in &unsaved {
            unsaved_paths.insert(buf.path.clone());
            if let Ok(canon) = std::fs::canonicalize(&buf.path) {
                unsaved_paths.insert(canon);
            }
        }
        let unsaved_paths = Arc::new(unsaved_paths);

        // Search dirty/untitled in-memory buffers first on the worker thread.
        if !unsaved.is_empty() && !shared.cancelled.load(Ordering::Acquire) {
            let mut searcher = build_searcher(context_lines);
            for buf in &unsaved {
                if shared.cancelled.load(Ordering::Acquire) {
                    break;
                }
                if !unsaved_matches_overrides(&buf.path, &root_path, &buf_overrides, has_includes) {
                    continue;
                }
                let result = search_slice(
                    &mut searcher,
                    &matcher,
                    column_re.as_ref().as_ref(),
                    &buf.path,
                    buf.text.as_bytes(),
                    &shared,
                    max_results,
                );
                shared.files_searched.fetch_add(1, Ordering::AcqRel);
                if let FileResult::Matches(batch) = result {
                    if tx.send(Batch::Matches(batch)).is_err() {
                        drop(tx);
                        shared.wake_finish();
                        return;
                    }
                    shared.batch_ready();
                }
            }
        }

        walker.run(|| {
            let tx = tx.clone();
            let matcher = matcher.clone();
            let column_re = Arc::clone(&column_re);
            let progress = Arc::clone(&shared);
            let unsaved_paths = Arc::clone(&unsaved_paths);
            let mut searcher = build_searcher(context_lines);
            Box::new(move |entry| {
                if progress.cancelled.load(Ordering::Acquire) {
                    return WalkState::Quit;
                }
                let Ok(entry) = entry else {
                    return WalkState::Continue;
                };
                if entry.file_type().is_some_and(|t| t.is_file()) {
                    let path = entry.path();
                    if !unsaved_paths.is_empty() && is_unsaved_override(path, &unsaved_paths) {
                        return WalkState::Continue;
                    }
                    let result = search_one_file(
                        &mut searcher,
                        &matcher,
                        column_re.as_ref().as_ref(),
                        path,
                        &progress,
                        max_results,
                    );
                    progress.files_searched.fetch_add(1, Ordering::AcqRel);
                    let (sent, send_res) = match result {
                        FileResult::Matches(batch) => (true, tx.send(Batch::Matches(batch))),
                        FileResult::NonUtf8 => (true, tx.send(Batch::NonUtf8(path.to_path_buf()))),
                        FileResult::Empty => (false, Ok(())),
                    };
                    if send_res.is_err() {
                        return WalkState::Quit;
                    }
                    if sent {
                        progress.batch_ready();
                    }
                }
                WalkState::Continue
            })
        });
        drop(tx);
        shared.wake_finish();
    });

    Ok(SearchStream {
        rx,
        progress,
        matches: Vec::new(),
        non_utf8: Vec::new(),
        current: None,
        finished: false,
    })
}

fn is_unsaved_override(path: &Path, unsaved_paths: &HashSet<PathBuf>) -> bool {
    if unsaved_paths.contains(path) {
        return true;
    }
    std::fs::canonicalize(path)
        .ok()
        .is_some_and(|canon| unsaved_paths.contains(&canon))
}

fn unsaved_matches_overrides(
    path: &Path,
    root: &Path,
    overrides: &Override,
    has_includes: bool,
) -> bool {
    if overrides.is_empty() {
        return true;
    }
    let rel = path.strip_prefix(root).unwrap_or(path);
    match overrides.matched(rel, false) {
        IgnoreMatch::Whitelist(_) => true,
        IgnoreMatch::Ignore(_) => false,
        IgnoreMatch::None => !has_includes,
    }
}

fn build_overrides(
    root: &Path,
    includes: &[String],
    excludes: &[String],
) -> Result<Override, SearchError> {
    if includes.is_empty() && excludes.is_empty() {
        return Ok(Override::empty());
    }
    let mut builder = OverrideBuilder::new(root);
    for glob in includes {
        builder
            .add(glob)
            .map_err(|e| SearchError::InvalidGlob(e.to_string()))?;
    }
    for glob in excludes {
        builder
            .add(&format!("!{glob}"))
            .map_err(|e| SearchError::InvalidGlob(e.to_string()))?;
    }
    builder
        .build()
        .map_err(|e| SearchError::InvalidGlob(e.to_string()))
}

#[cfg(test)]
#[path = "find_in_files_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "find_in_files_notify_tests.rs"]
mod notify_tests;
