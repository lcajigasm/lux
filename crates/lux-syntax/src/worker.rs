//! The background parse worker: parsing and highlighting run on their own
//! thread so the UI thread never blocks on tree-sitter (rule 6), driven by
//! channels only (rule 5). After the first parse each edit is highlighted
//! incrementally ([`Highlights::apply`]).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::folding::FoldRange;
use crate::{Document, Highlights, InputEdit, LanguageId, VersionedUpdate};

/// Default wall-clock budget for one incremental edit round on the background
/// syntax worker (ADR 0027). Normal and local-error edits on 20k-line files
/// finish in < 2 ms; only pathological giant-`ERROR` recovery hits this cap,
/// keeping shifted last-good colors until a later edit parses within budget.
pub const DEFAULT_INCREMENTAL_PARSE_TIMEOUT: Duration = Duration::from_millis(250);

/// Result returned by the background parse worker to the UI thread: one
/// token update per job it ran, in order, for a [`crate::TokenMirror`].
/// After an edit the tokens come first and the folds follow in a second
/// result, so `None` folds mean "unchanged by this result", not "empty".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightResult {
    pub updates: Vec<VersionedUpdate>,
    pub fold_ranges: Option<Vec<FoldRange>>,
    pub version: usize,
}

/// A unit of work for the background parse worker: either a fresh file/rope or
/// an edit applied to the document it already holds.
#[derive(Debug, Clone)]
pub enum Job {
    SetRope {
        rope: ropey::Rope,
        version: usize,
    },
    Edit {
        edits: Vec<InputEdit>,
        rope: ropey::Rope,
        version: usize,
    },
}

type Waker = std::sync::Arc<dyn Fn() + Send + Sync + 'static>;

/// Runs parsing and highlighting on a dedicated thread, so the caller (the
/// UI thread, per golden rule #6) never blocks on tree-sitter work. Driven
/// entirely by non-blocking / event-driven channels (golden rule #5).
pub struct BackgroundHighlighter {
    snapshot: Arc<Mutex<Option<crate::Structure>>>,
    jobs: Option<crossbeam_channel::Sender<Job>>,
    results: crossbeam_channel::Receiver<HighlightResult>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl BackgroundHighlighter {
    #[must_use]
    pub fn spawn(language: LanguageId, waker: Option<Waker>) -> Self {
        Self::spawn_with_timeout(language, waker, Some(DEFAULT_INCREMENTAL_PARSE_TIMEOUT))
    }

    /// Like [`Self::spawn`], with an explicit incremental parse timeout
    /// (`None` disables the timeout).
    #[must_use]
    pub fn spawn_with_timeout(
        language: LanguageId,
        waker: Option<Waker>,
        parse_timeout: Option<Duration>,
    ) -> Self {
        let (job_tx, job_rx) = crossbeam_channel::unbounded::<Job>();
        let (result_tx, result_rx) = crossbeam_channel::unbounded::<HighlightResult>();
        let snapshot = Arc::new(Mutex::new(None));
        let published = Arc::clone(&snapshot);
        let worker = std::thread::spawn(move || {
            let mut doc = Document::new(language);
            let mut highlights = Highlights::default();
            highlights.set_parse_timeout(parse_timeout);
            while let Ok(job) = job_rx.recv() {
                // Everything queued is handled in one round: the edits of
                // consecutive jobs are applied together, one reparse for
                // all of them (a reparse can take seconds when an error
                // makes tree-sitter rebuild a large file).
                let mut jobs = vec![job];
                jobs.extend(job_rx.try_iter());
                let rope = match jobs.last().unwrap() {
                    Job::SetRope { rope, .. } | Job::Edit { rope, .. } => rope.clone(),
                };
                let updates = run_all(&mut doc, &mut highlights, jobs);
                // Trees retained after a timeout still have old node shapes.
                let next = if highlights.is_current() {
                    doc.tree()
                        .cloned()
                        .map(|tree| crate::Structure::new(tree, rope))
                } else {
                    None
                };
                *published.lock().unwrap() = next;
                let version = updates.last().map_or(0, |update| update.version);
                // A fresh parse has its folds already; send them together.
                let fold_ranges = (!highlights.folds_stale()).then(|| highlights.folds().to_vec());
                if !send(
                    &result_tx,
                    waker.as_ref(),
                    HighlightResult {
                        updates,
                        fold_ranges,
                        version,
                    },
                ) {
                    break;
                }
                // Folds after an edit: skipped while more edits wait, since
                // the next round recomputes them anyway.
                if job_rx.is_empty() && highlights.refresh_folds(&doc) {
                    let folds = HighlightResult {
                        updates: Vec::new(),
                        fold_ranges: Some(highlights.folds().to_vec()),
                        version,
                    };
                    if !send(&result_tx, waker.as_ref(), folds) {
                        break;
                    }
                }
            }
        });
        Self {
            snapshot,
            jobs: Some(job_tx),
            results: result_rx,
            worker: Some(worker),
        }
    }

    /// An exact, nonblocking structural snapshot of the requested rope.
    /// No parser runs on the input thread. A queued edit invalidates the
    /// previous snapshot immediately because the rope changed identity.
    #[must_use]
    pub fn structure(&self, rope: &ropey::Rope) -> Option<crate::Structure> {
        self.snapshot
            .try_lock()
            .ok()?
            .as_ref()
            .filter(|s| s.matches(rope))
            .cloned()
    }

    /// Queues a job via non-blocking channel. Never blocks the caller.
    pub fn submit(&self, job: Job) -> bool {
        if let Some(jobs) = self.jobs.as_ref() {
            jobs.send(job).is_ok()
        } else {
            false
        }
    }

    /// Non-blocking check for parse results: drains the queue and returns
    /// every token update in it, in order, with the newest folds and
    /// version.
    pub fn try_recv(&self) -> Option<HighlightResult> {
        let mut latest: Option<HighlightResult> = None;
        while let Ok(res) = self.results.try_recv() {
            latest = Some(match latest {
                None => res,
                Some(mut older) => {
                    older.updates.extend(res.updates);
                    HighlightResult {
                        updates: older.updates,
                        fold_ranges: res.fold_ranges.or(older.fold_ranges),
                        version: res.version,
                    }
                }
            });
        }
        latest
    }

    /// Blocks until the worker finishes the next queued job (for initial loads or tests).
    pub fn recv(&self) -> Option<HighlightResult> {
        self.results.recv().ok()
    }
}

/// Sends `result` and wakes the UI; false once the UI side is gone.
fn send(
    results: &crossbeam_channel::Sender<HighlightResult>,
    waker: Option<&Waker>,
    result: HighlightResult,
) -> bool {
    if results.send(result).is_err() {
        return false;
    }
    if let Some(waker) = waker {
        waker();
    }
    true
}

/// Runs `jobs` in order and returns one update per parse. A fresh rope
/// makes the edits queued before it moot; the edits of consecutive edit
/// jobs are applied in one call, under the last job's version. A
/// [`crate::TokenMirror`] drops every pending edit up to an update's
/// version, so it needs no update for the versions in between.
fn run_all(
    doc: &mut Document,
    highlights: &mut Highlights,
    jobs: Vec<Job>,
) -> Vec<VersionedUpdate> {
    let mut updates = Vec::new();
    let mut edits: Vec<InputEdit> = Vec::new();
    let mut last: Option<(ropey::Rope, usize)> = None;
    for job in jobs {
        match job {
            Job::SetRope { rope, version } => {
                edits.clear();
                last = None;
                let timeout = highlights.parse_timeout();
                *highlights = Highlights::full(doc, &rope);
                highlights.set_parse_timeout(timeout);
                updates.push(VersionedUpdate {
                    version,
                    update: highlights.update(),
                });
            }
            Job::Edit {
                edits: more,
                rope,
                version,
            } => {
                edits.extend(more);
                last = Some((rope, version));
            }
        }
    }
    if let Some((rope, version)) = last {
        highlights.apply(doc, &edits, &rope);
        updates.push(VersionedUpdate {
            version,
            update: highlights.update(),
        });
    }
    updates
}

impl Drop for BackgroundHighlighter {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Point, TokenMirror};

    #[test]
    fn queued_edits_reach_the_mirror_in_one_reparse_and_match_a_full_highlight() {
        // Large enough that the edits queue up while the first parse runs.
        let mut rope = ropey::Rope::from_str(&"fn item() -> u8 { 1 }\n".repeat(5_000));
        let highlighter = BackgroundHighlighter::spawn_with_timeout(LanguageId::Rust, None, None);
        let mut mirror = TokenMirror::default();
        assert!(highlighter.submit(Job::SetRope {
            rope: rope.clone(),
            version: 0,
        }));
        // Type at the top of the file without waiting for the worker.
        for (k, ch) in "let x = \"é\";".chars().enumerate() {
            let at = rope.char_to_byte(k);
            rope.insert(k, &ch.to_string());
            let start = Point { row: 0, column: at };
            let edit = InputEdit {
                start_byte: at,
                old_end_byte: at,
                new_end_byte: at + ch.len_utf8(),
                start_position: start,
                old_end_position: start,
                new_end_position: Point {
                    row: 0,
                    column: at + ch.len_utf8(),
                },
            };
            mirror.edit(k + 1, vec![edit]);
            assert!(highlighter.submit(Job::Edit {
                edits: vec![edit],
                rope: rope.clone(),
                version: k + 1,
            }));
        }
        let last = "let x = \"é\";".chars().count();
        let mut parses = 0;
        loop {
            let result = highlighter.recv().expect("the worker is running");
            parses += result.updates.len();
            for update in result.updates {
                assert!(mirror.apply(update));
            }
            if result.version == last && result.fold_ranges.is_some() {
                break;
            }
        }
        assert!(parses < last, "{parses} parses for {last} queued edits");
        let mut doc = Document::new(LanguageId::Rust);
        doc.set_rope(&rope);
        assert_eq!(&*mirror, doc.highlight_rope(&rope).as_slice());
    }

    #[test]
    fn timed_out_worker_edit_keeps_last_good_colors_in_mirror() {
        let mut rope = ropey::Rope::from_str("fn a() -> i32 {\n    let x = 1;\n    x\n}\n");
        let highlighter =
            BackgroundHighlighter::spawn_with_timeout(LanguageId::Rust, None, Some(Duration::ZERO));
        let mut mirror = TokenMirror::default();
        assert!(highlighter.submit(Job::SetRope {
            rope: rope.clone(),
            version: 0,
        }));
        let initial = highlighter.recv().expect("initial parse");
        for update in initial.updates {
            assert!(mirror.apply(update));
        }
        assert!(!mirror.is_empty());
        let mut expected = mirror.to_vec();

        // Submit an edit while parse_timeout is zero: the worker times out
        // and emits a no-op splice so the mirror keeps shifted last-good colors.
        let at = rope.line_to_byte(1) + 12;
        rope.insert(rope.byte_to_char(at), "(");
        let start = Point { row: 1, column: 12 };
        let edit = InputEdit {
            start_byte: at,
            old_end_byte: at,
            new_end_byte: at + 1,
            start_position: start,
            old_end_position: start,
            new_end_position: Point { row: 1, column: 13 },
        };
        crate::shift_tokens(&mut expected, &edit);
        mirror.edit(1, vec![edit]);
        assert!(highlighter.submit(Job::Edit {
            edits: vec![edit],
            rope: rope.clone(),
            version: 1,
        }));
        let res = highlighter.recv().expect("timed-out result");
        assert_eq!(res.version, 1);
        for update in res.updates {
            assert!(mirror.apply(update));
        }
        assert_eq!(&*mirror, expected.as_slice());
    }
}
