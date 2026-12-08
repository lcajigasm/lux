//! Sliding-window 1:1 minimap model.
//!
//! Renders `row_count` consecutive visual lines starting at `first_visual_line`
//! at 1 row per line (never crushing dozens of lines into one bar). Scrolling
//! shifts the cached window and inks only the newly exposed lines; a single-line
//! edit re-inks at most that one row; idle frames do zero work.

use lux_core::buffer::Buffer;
use lux_core::folding::FoldState;

use super::ink::{self, LineColors, MinimapSpan};
use super::{LineEdit, Minimap, MinimapStats, fold_stamp};

/// One frame of the sliding-window minimap: `row_count` consecutive visual
/// lines starting at `first_visual_line`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimapWindowFrame {
    pub first_visual_line: usize,
    pub row_count: usize,
    pub spans: Vec<MinimapSpan>,
    span_starts: Vec<u32>,
}

impl MinimapWindowFrame {
    /// The strokes of window row `row` (0-indexed from `first_visual_line`).
    pub fn row_spans(&self, row: usize) -> &[MinimapSpan] {
        let (Some(start), Some(end)) = (self.span_starts.get(row), self.span_starts.get(row + 1))
        else {
            return &[];
        };
        &self.spans[*start as usize..*end as usize]
    }
}

/// Inputs for one sliding-window minimap frame.
pub struct MinimapWindowSample<'a> {
    pub revision: u64,
    pub document: u64,
    pub edit: Option<LineEdit>,
    pub buffer: &'a Buffer,
    pub first_visual_line: usize,
    pub row_count: usize,
    pub folds: Option<&'a FoldState>,
    pub colors: Option<&'a dyn LineColors>,
}

/// Cached strokes for the currently visible minimap window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MinimapWindowModel {
    revision: u64,
    document: u64,
    total_lines: usize,
    fold_stamp: u64,
    ink_stamp: u64,
    first_visual: usize,
    /// Buffer line index for each cached window row.
    buffer_lines: Vec<usize>,
    /// Cached strokes per window row; `None` until inked.
    strokes: Vec<Option<Vec<MinimapSpan>>>,
    stats: MinimapStats,
}

impl MinimapWindowModel {
    pub fn stats(&self) -> MinimapStats {
        self.stats
    }

    pub fn frame(
        &mut self,
        minimap: &Minimap,
        sample: MinimapWindowSample<'_>,
    ) -> Option<MinimapWindowFrame> {
        if !minimap.enabled || sample.row_count == 0 {
            return None;
        }
        let total_lines = sample.buffer.len_lines();
        let total_visual = sample
            .folds
            .map_or(total_lines, |f| f.total_visual_lines(total_lines));
        let first_visual = sample.first_visual_line.min(total_visual);
        let row_count = sample
            .row_count
            .min(total_visual.saturating_sub(first_visual));
        let f_stamp = fold_stamp(sample.folds);
        let i_stamp = sample.colors.map_or(0, |c| c.stamp());

        let doc_matches = !self.buffer_lines.is_empty()
            && self.document == sample.document
            && self.total_lines == total_lines
            && self.fold_stamp == f_stamp;

        let can_keep_strokes = doc_matches
            && (self.revision == sample.revision || self.try_patch_single_line(&sample));

        if !can_keep_strokes {
            self.rebuild_window(first_visual, row_count, total_lines, sample.folds);
        } else if first_visual != self.first_visual || row_count != self.buffer_lines.len() {
            self.shift_window(first_visual, row_count, total_lines, sample.folds);
        }

        if i_stamp != self.ink_stamp {
            self.strokes.iter_mut().for_each(|s| *s = None);
            self.ink_stamp = i_stamp;
        }

        self.revision = sample.revision;
        self.document = sample.document;
        self.total_lines = total_lines;
        self.fold_stamp = f_stamp;

        self.ink_missing(sample.buffer, sample.colors);
        Some(self.build_frame())
    }

    fn try_patch_single_line(&mut self, sample: &MinimapWindowSample<'_>) -> bool {
        let Some(edit) = sample.edit else {
            return false;
        };
        if self.revision != edit.before || sample.revision != edit.after {
            return false;
        }
        if let Some(pos) = self.buffer_lines.iter().position(|&l| l == edit.line) {
            self.strokes[pos] = None;
        }
        true
    }

    fn rebuild_window(
        &mut self,
        first_visual: usize,
        row_count: usize,
        total_lines: usize,
        folds: Option<&FoldState>,
    ) {
        self.first_visual = first_visual;
        self.buffer_lines.clear();
        self.buffer_lines.reserve(row_count);
        for i in 0..row_count {
            let v = first_visual + i;
            let buf_line = folds.map_or(v, |f| f.visual_to_buffer_line(v, total_lines));
            self.buffer_lines.push(buf_line);
        }
        self.strokes.clear();
        self.strokes.resize(row_count, None);
    }

    /// Shifts the cached window from `[old_first .. old_end)` to
    /// `[first_visual .. first_visual + row_count)`, moving existing cached
    /// strokes for any overlapping visual lines so scrolling never re-inks them.
    fn shift_window(
        &mut self,
        first_visual: usize,
        row_count: usize,
        total_lines: usize,
        folds: Option<&FoldState>,
    ) {
        let old_first = self.first_visual;
        let old_len = self.buffer_lines.len();
        let mut old_strokes = std::mem::take(&mut self.strokes);
        let mut new_lines = Vec::with_capacity(row_count);
        let mut new_strokes = Vec::with_capacity(row_count);

        for i in 0..row_count {
            let v = first_visual + i;
            if v >= old_first && v < old_first + old_len {
                let old_idx = v - old_first;
                new_lines.push(self.buffer_lines[old_idx]);
                new_strokes.push(old_strokes[old_idx].take());
            } else {
                let buf_line = folds.map_or(v, |f| f.visual_to_buffer_line(v, total_lines));
                new_lines.push(buf_line);
                new_strokes.push(None);
            }
        }
        self.first_visual = first_visual;
        self.buffer_lines = new_lines;
        self.strokes = new_strokes;
    }

    fn ink_missing(&mut self, buffer: &Buffer, colors: Option<&dyn LineColors>) {
        let mut runs = Vec::new();
        for (&buf_line, slot) in self.buffer_lines.iter().zip(self.strokes.iter_mut()) {
            if slot.is_some() {
                continue;
            }
            let mut out = Vec::new();
            ink::line_spans(buffer, buf_line, colors, &mut runs, &mut out);
            self.stats.lines_inked += 1;
            *slot = Some(out);
        }
    }

    fn build_frame(&self) -> MinimapWindowFrame {
        let mut spans = Vec::new();
        let mut span_starts = Vec::with_capacity(self.strokes.len() + 1);
        for row in &self.strokes {
            span_starts.push(spans.len() as u32);
            spans.extend_from_slice(row.as_deref().unwrap_or(&[]));
        }
        span_starts.push(spans.len() as u32);
        MinimapWindowFrame {
            first_visual_line: self.first_visual,
            row_count: self.buffer_lines.len(),
            spans,
            span_starts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(lines: usize) -> Buffer {
        let text: String = (0..lines)
            .map(|i| format!("    let v_{i} = {i};\n"))
            .collect();
        Buffer::from_bytes(text.as_bytes()).unwrap()
    }

    fn sample<'a>(
        buffer: &'a Buffer,
        first_visual_line: usize,
        row_count: usize,
        edit: Option<LineEdit>,
    ) -> MinimapWindowSample<'a> {
        MinimapWindowSample {
            revision: buffer.revision(),
            document: 1,
            edit,
            buffer,
            first_visual_line,
            row_count,
            folds: None,
            colors: None,
        }
    }

    #[test]
    fn sliding_window_reuses_overlapping_rows_on_scroll() {
        let buffer = buf(1_000);
        let minimap = Minimap::new();
        let mut model = MinimapWindowModel::default();

        let f1 = model
            .frame(&minimap, sample(&buffer, 0, 100, None))
            .unwrap();
        assert_eq!(f1.row_count, 100);
        assert_eq!(model.stats().lines_inked, 100);

        // Idle frame: 0 lines inked.
        let _ = model
            .frame(&minimap, sample(&buffer, 0, 100, None))
            .unwrap();
        assert_eq!(model.stats().lines_inked, 100);

        // Scroll down by 5 lines: only 5 new lines inked.
        let f2 = model
            .frame(&minimap, sample(&buffer, 5, 100, None))
            .unwrap();
        assert_eq!(f2.first_visual_line, 5);
        assert_eq!(f2.row_count, 100);
        assert_eq!(model.stats().lines_inked, 105);

        // Scroll up by 3 lines: only 3 new lines inked.
        let f3 = model
            .frame(&minimap, sample(&buffer, 2, 100, None))
            .unwrap();
        assert_eq!(f3.first_visual_line, 2);
        assert_eq!(model.stats().lines_inked, 108);
    }

    #[test]
    fn single_line_edit_reinks_only_that_line() {
        let mut buffer = buf(200);
        let minimap = Minimap::new();
        let mut model = MinimapWindowModel::default();

        model.frame(&minimap, sample(&buffer, 0, 50, None)).unwrap();
        let inked = model.stats().lines_inked;

        let before = buffer.revision();
        let at = buffer.rope().line_to_char(10);
        buffer.insert(at, "pub ");
        let edit = LineEdit {
            line: 10,
            before,
            after: buffer.revision(),
        };
        model
            .frame(&minimap, sample(&buffer, 0, 50, Some(edit)))
            .unwrap();
        assert_eq!(model.stats().lines_inked, inked + 1);

        // Edit outside the visible minimap window inks 0 lines.
        let before2 = buffer.revision();
        let at2 = buffer.rope().line_to_char(150);
        buffer.insert(at2, "pub ");
        let edit2 = LineEdit {
            line: 150,
            before: before2,
            after: buffer.revision(),
        };
        model
            .frame(&minimap, sample(&buffer, 0, 50, Some(edit2)))
            .unwrap();
        assert_eq!(model.stats().lines_inked, inked + 1);
    }

    #[test]
    fn fifty_thousand_line_file_only_inks_visible_window() {
        let buffer = buf(50_000);
        let minimap = Minimap::new();
        let mut model = MinimapWindowModel::default();

        let frame = model
            .frame(&minimap, sample(&buffer, 25_000, 300, None))
            .unwrap();
        assert_eq!(frame.row_count, 300);
        assert_eq!(model.stats().lines_inked, 300);
    }
}
