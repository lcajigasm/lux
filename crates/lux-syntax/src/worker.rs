//! The background parse worker: parsing and highlighting run on their own
//! thread so the UI thread never blocks on tree-sitter (rule 6), driven by
//! channels only (rule 5). After the first parse each edit is highlighted
//! incrementally ([`Highlights::apply`]).

use crate::folding::FoldRange;
use crate::{Document, Highlights, InputEdit, LanguageId, VersionedUpdate};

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
    jobs: Option<crossbeam_channel::Sender<Job>>,
    results: crossbeam_channel::Receiver<HighlightResult>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl BackgroundHighlighter {
    #[must_use]
    pub fn spawn(language: LanguageId, waker: Option<Waker>) -> Self {
        let (job_tx, job_rx) = crossbeam_channel::unbounded::<Job>();
        let (result_tx, result_rx) = crossbeam_channel::unbounded::<HighlightResult>();
        let worker = std::thread::spawn(move || {
            let mut doc = Document::new(language);
            let mut highlights = Highlights::default();
            while let Ok(job) = job_rx.recv() {
                // Every queued job is applied, since each edit's dirty lines
                // must be re-highlighted; one result carries their updates.
                let mut updates = vec![run(&mut doc, &mut highlights, job)];
                while let Ok(next) = job_rx.try_recv() {
                    updates.push(run(&mut doc, &mut highlights, next));
                }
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
            jobs: Some(job_tx),
            results: result_rx,
            worker: Some(worker),
        }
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

fn run(doc: &mut Document, highlights: &mut Highlights, job: Job) -> VersionedUpdate {
    let version = match job {
        Job::SetRope { rope, version } => {
            *highlights = Highlights::full(doc, &rope);
            version
        }
        Job::Edit {
            edits,
            rope,
            version,
        } => {
            highlights.apply(doc, &edits, &rope);
            version
        }
    };
    VersionedUpdate {
        version,
        update: highlights.update(),
    }
}

impl Drop for BackgroundHighlighter {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
