//! Worker-side search sink and file/slice execution for `find_in_files`.

use std::io;
use std::path::Path;
use std::sync::atomic::Ordering;

use grep_regex::RegexMatcher;
use grep_searcher::{
    BinaryDetection, Searcher, SearcherBuilder, Sink, SinkContext, SinkContextKind, SinkFinish,
    SinkMatch,
};
use regex::{Regex, RegexBuilder};

use super::{Progress, SearchMatch};

/// Files up to 1 MiB are read once and UTF-8 validated in full so non-UTF-8
/// files are always reported even when the pattern does not match.
const FULL_UTF8_CHECK_LIMIT: u64 = 1_048_576;

pub(super) enum FileResult {
    Matches(Vec<SearchMatch>),
    NonUtf8,
    Empty,
}

pub(super) fn build_searcher(context_lines: usize) -> Searcher {
    SearcherBuilder::new()
        .line_number(true)
        .before_context(context_lines)
        .after_context(context_lines)
        .binary_detection(BinaryDetection::quit(b'\x00'))
        .build()
}

/// Builds a line-level regex used only on already-matched lines to compute the
/// 1-based character column of the first match.
pub(super) fn build_column_regex(
    pattern: &str,
    case_insensitive: bool,
    whole_word: bool,
) -> Option<Regex> {
    let effective = if whole_word {
        format!(r"\b(?:{pattern})\b")
    } else {
        pattern.to_string()
    };
    RegexBuilder::new(&effective)
        .case_insensitive(case_insensitive)
        .build()
        .ok()
}

struct MatchSink<'a> {
    path: &'a Path,
    column_re: Option<&'a Regex>,
    progress: &'a Progress,
    max_results: Option<usize>,
    matches: Vec<SearchMatch>,
    pending_before: Vec<(u64, String)>,
    non_utf8: bool,
}

impl<'a> MatchSink<'a> {
    fn new(
        path: &'a Path,
        column_re: Option<&'a Regex>,
        progress: &'a Progress,
        max_results: Option<usize>,
    ) -> Self {
        Self {
            path,
            column_re,
            progress,
            max_results,
            matches: Vec::new(),
            pending_before: Vec::new(),
            non_utf8: false,
        }
    }

    fn compute_column(&self, line: &str) -> usize {
        self.column_re
            .and_then(|re| re.find(line))
            .map(|m| line[..m.start()].chars().count() + 1)
            .unwrap_or(1)
    }
}

impl Sink for MatchSink<'_> {
    type Error = io::Error;

    fn matched(&mut self, _searcher: &Searcher, mat: &SinkMatch<'_>) -> Result<bool, Self::Error> {
        if self.progress.cancelled.load(Ordering::Acquire) {
            return Ok(false);
        }
        let Ok(line) = std::str::from_utf8(mat.bytes()) else {
            self.non_utf8 = true;
            return Ok(false);
        };
        if let Some(cap) = self.max_results {
            let prev = self.progress.matches_found.fetch_add(1, Ordering::AcqRel);
            if prev >= cap {
                self.progress.capped.store(true, Ordering::Release);
                self.progress.cancelled.store(true, Ordering::Release);
                return Ok(false);
            }
        }
        let line_number = mat.line_number().unwrap_or(1);
        let column = self.compute_column(line);
        let before_context = std::mem::take(&mut self.pending_before);
        self.matches.push(SearchMatch {
            path: self.path.to_path_buf(),
            line_number,
            column,
            line: line.to_string(),
            before_context,
            after_context: Vec::new(),
        });
        Ok(!self.progress.cancelled.load(Ordering::Acquire))
    }

    fn context(
        &mut self,
        _searcher: &Searcher,
        ctx: &SinkContext<'_>,
    ) -> Result<bool, Self::Error> {
        if self.progress.cancelled.load(Ordering::Acquire) {
            return Ok(false);
        }
        let Ok(line) = std::str::from_utf8(ctx.bytes()) else {
            self.non_utf8 = true;
            return Ok(false);
        };
        let line_number = ctx.line_number().unwrap_or(1);
        match ctx.kind() {
            SinkContextKind::Before => {
                self.pending_before.push((line_number, line.to_string()));
            }
            SinkContextKind::After => {
                if let Some(last) = self.matches.last_mut() {
                    last.after_context.push((line_number, line.to_string()));
                }
            }
            SinkContextKind::Other => {}
        }
        Ok(true)
    }

    fn context_break(&mut self, _searcher: &Searcher) -> Result<bool, Self::Error> {
        self.pending_before.clear();
        Ok(true)
    }

    fn finish(&mut self, _searcher: &Searcher, finish: &SinkFinish) -> Result<(), Self::Error> {
        if finish.binary_byte_offset().is_some() {
            self.non_utf8 = true;
        }
        Ok(())
    }
}

pub(super) fn search_slice(
    searcher: &mut Searcher,
    matcher: &RegexMatcher,
    column_re: Option<&Regex>,
    path: &Path,
    bytes: &[u8],
    progress: &Progress,
    max_results: Option<usize>,
) -> FileResult {
    let mut sink = MatchSink::new(path, column_re, progress, max_results);
    let _ = searcher.search_slice(matcher, bytes, &mut sink);
    if sink.non_utf8 {
        FileResult::NonUtf8
    } else if !sink.matches.is_empty() {
        FileResult::Matches(sink.matches)
    } else {
        FileResult::Empty
    }
}

/// Searches one file on disk. Small/medium files (<= 1 MiB) are validated as
/// UTF-8 in full so non-UTF-8 files are always reported rather than silently
/// skipped; larger files stream through `grep_searcher` with binary detection.
pub(super) fn search_one_file(
    searcher: &mut Searcher,
    matcher: &RegexMatcher,
    column_re: Option<&Regex>,
    path: &Path,
    progress: &Progress,
    max_results: Option<usize>,
) -> FileResult {
    if let Ok(meta) = std::fs::metadata(path)
        && meta.len() <= FULL_UTF8_CHECK_LIMIT
    {
        let Ok(bytes) = std::fs::read(path) else {
            return FileResult::Empty;
        };
        if bytes.contains(&0) || std::str::from_utf8(&bytes).is_err() {
            return FileResult::NonUtf8;
        }
        return search_slice(
            searcher,
            matcher,
            column_re,
            path,
            &bytes,
            progress,
            max_results,
        );
    }

    let mut sink = MatchSink::new(path, column_re, progress, max_results);
    let _ = searcher.search_path(matcher, path, &mut sink);
    if sink.non_utf8 {
        FileResult::NonUtf8
    } else if !sink.matches.is_empty() {
        FileResult::Matches(sink.matches)
    } else {
        FileResult::Empty
    }
}
