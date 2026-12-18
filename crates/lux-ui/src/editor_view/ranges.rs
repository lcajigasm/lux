//! Highlight rectangles for a text range on the visible lines.
//!
//! Selections and find matches share this geometry, so a match box sits
//! exactly where a selection of the same range would. Positions come from
//! the shaped clusters, so tabs, wide characters and soft-wrap rows are
//! placed as the text is drawn.

use lux_core::buffer::Buffer;
use lux_core::position::Position;
use lux_render::LineLayout;

use super::wrap::place_byte;
use super::{EditorViewFrame, SelectionRect, VisibleLine};

impl EditorViewFrame {
    /// Byte ranges from language servers do not need a grapheme count from
    /// line start. Avoid scanning and allocating long line prefixes per frame.
    pub fn byte_range_rects(
        &self,
        buffer: &Buffer,
        bytes: std::ops::Range<usize>,
        line_height: f32,
    ) -> Vec<SelectionRect> {
        let mut out = Vec::new();
        if bytes.start <= bytes.end && bytes.end <= buffer.len_bytes() {
            append(
                &self.lines,
                buffer,
                (buffer.byte_to_line(bytes.start), bytes.start),
                (buffer.byte_to_line(bytes.end), bytes.end),
                line_height,
                &mut out,
            );
        }
        out
    }

    /// Rectangles covering `start..end` on the lines of this frame, in
    /// document pixels (before scroll and the text origin are applied).
    /// Lines outside the frame produce nothing.
    pub fn range_rects(
        &self,
        buffer: &Buffer,
        start: Position,
        end: Position,
        line_height: f32,
    ) -> Vec<SelectionRect> {
        let mut out = Vec::new();
        push_range_rects(&self.lines, buffer, start, end, line_height, &mut out);
        out
    }
}

/// Appends the rectangles of `start..end` (ordered) to `out`.
pub(super) fn push_range_rects(
    lines: &[VisibleLine],
    buffer: &Buffer,
    start: Position,
    end: Position,
    line_height: f32,
    out: &mut Vec<SelectionRect>,
) {
    append(
        lines,
        buffer,
        (start.line, start.byte),
        (end.line, end.byte),
        line_height,
        out,
    );
}

fn append(
    lines: &[VisibleLine],
    buffer: &Buffer,
    (start_line, start_byte): (usize, usize),
    (end_line, end_byte): (usize, usize),
    line_height: f32,
    out: &mut Vec<SelectionRect>,
) {
    let first = lines.partition_point(|line| line.index < start_line);
    for line in &lines[first..] {
        if line.index > end_line {
            break;
        }
        let Some(line_start) = buffer.line_start_byte(line.index) else {
            continue;
        };
        if line.layout.has_rtl() && start_byte < end_byte {
            // A logical selection can consist of multiple non-contiguous
            // visual intervals, even when it occupies a single row.
            let lo = start_byte.saturating_sub(line_start);
            let hi = end_byte.saturating_sub(line_start);
            let mut active: Option<SelectionRect> = None;
            for cluster in line.layout.clusters() {
                let y = line.top + cluster.row as f32 * line_height;
                let selected = cluster.byte_range.start < hi && cluster.byte_range.end > lo;
                if (!selected || active.as_ref().is_some_and(|r| r.y != y))
                    && let Some(rect) = active.take()
                {
                    out.push(rect);
                }
                if selected {
                    let rect = active.get_or_insert(SelectionRect {
                        line: line.index,
                        visual_row: line.visual_index,
                        x_start: cluster.x,
                        x_end: cluster.x,
                        y,
                    });
                    rect.x_end = cluster.x + cluster.advance;
                }
            }
            if let Some(rect) = active {
                out.push(rect);
            }
            continue;
        }
        let (x_start, row_start) = if line.index == start_line {
            place_byte(&line.layout, start_byte - line_start)
        } else {
            (0.0, 0)
        };
        let (x_end, row_end) = if line.index == end_line {
            place_byte(&line.layout, end_byte - line_start)
        } else {
            (line.layout.width(), last_row(&line.layout))
        };
        let rect = |row: u32, x_start: f32, x_end: f32| SelectionRect {
            line: line.index,
            visual_row: line.visual_index,
            x_start,
            x_end,
            y: line.top + row as f32 * line_height,
        };
        if row_end <= row_start {
            out.push(rect(row_start, x_start, x_end));
            continue;
        }
        // A range that crosses soft-wrap rows: the tail of the first row,
        // whole middle rows, and the head of the last row.
        out.push(rect(row_start, x_start, row_width(&line.layout, row_start)));
        for row in row_start + 1..row_end {
            out.push(rect(row, 0.0, row_width(&line.layout, row)));
        }
        if x_end > 0.0 {
            out.push(rect(row_end, 0.0, x_end));
        }
    }
}

fn last_row(layout: &LineLayout) -> u32 {
    layout.clusters().last().map_or(0, |cluster| cluster.row)
}

fn row_width(layout: &LineLayout, row: u32) -> f32 {
    layout
        .clusters()
        .iter()
        .filter(|cluster| cluster.row == row)
        .map(|cluster| cluster.x + cluster.advance)
        .fold(0.0, f32::max)
}
