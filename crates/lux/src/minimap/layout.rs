//! Shared sliding-window geometry for painting and dragging the minimap.
//!
//! Both `render::minimap` and `minimap::drag` read their coordinates from
//! [`MinimapLayout`], so the viewport box is always hit-tested exactly where
//! it is drawn, and the strokes inside the box always match the lines
//! currently visible in the editor.

/// Computed layout for one minimap strip in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MinimapLayout {
    pub(crate) total_visual: usize,
    pub(crate) available_rows: usize,
    pub(crate) row_h: f32,
    pub(crate) strip_h: f32,
    pub(crate) line_height: f32,
    pub(crate) viewport_h: f32,
    pub(crate) max_scroll: f32,
    /// True when the entire document fits inside the minimap without scrolling.
    pub(crate) fits: bool,
    /// Viewport box top offset below the strip's top edge.
    pub(crate) box_top: f32,
    /// Viewport box height.
    pub(crate) box_h: f32,
    /// First visual line drawn at the top of the minimap strip.
    pub(crate) first_visual_line: usize,
    /// Sub-row vertical pixel shift for smooth sliding-window scrolling.
    pub(crate) sub_row_y: f32,
    /// Number of visual lines to request from the sliding-window model.
    pub(crate) window_rows: usize,
}

impl MinimapLayout {
    pub(crate) fn compute(
        total_visual: usize,
        strip_h: f32,
        row_h: f32,
        line_height: f32,
        viewport_h: f32,
        scroll_y: f32,
    ) -> Self {
        let total_visual = total_visual.max(1);
        let row_h = row_h.max(1.0);
        let strip_h = strip_h.max(0.0);
        let line_height = line_height.max(1.0);
        let available_rows = (strip_h / row_h).floor().max(0.0) as usize;
        let max_scroll = total_visual.saturating_sub(1) as f32 * line_height;
        let effective_scroll = scroll_y.clamp(0.0, max_scroll);
        let fits = total_visual <= available_rows;
        let scale = row_h / line_height;

        if fits {
            let box_top = (effective_scroll * scale)
                .min((strip_h - row_h).max(0.0))
                .max(0.0);
            let box_h = (viewport_h * scale)
                .max(row_h * 2.0)
                .min((strip_h - box_top).max(0.0));
            Self {
                total_visual,
                available_rows,
                row_h,
                strip_h,
                line_height,
                viewport_h,
                max_scroll,
                fits: true,
                box_top,
                box_h,
                first_visual_line: 0,
                sub_row_y: 0.0,
                window_rows: total_visual,
            }
        } else {
            let min_box = (row_h * 4.0).min(strip_h);
            let max_box = (strip_h * 0.5).max(min_box).min(strip_h);
            let box_h = (viewport_h * scale).clamp(min_box, max_box);
            let travel = (strip_h - box_h).max(0.0);
            let fraction = if max_scroll > 0.0 {
                (effective_scroll / max_scroll).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let box_top = fraction * travel;
            let editor_top_line = effective_scroll / line_height;
            let minimap_top_line = (editor_top_line - box_top / row_h).max(0.0);
            let first_visual_line = (minimap_top_line.floor() as usize).min(total_visual);
            let sub_row_y = (minimap_top_line - first_visual_line as f32) * row_h;
            let remaining = total_visual.saturating_sub(first_visual_line);
            let window_rows = (available_rows + 2).min(remaining);
            Self {
                total_visual,
                available_rows,
                row_h,
                strip_h,
                line_height,
                viewport_h,
                max_scroll,
                fits: false,
                box_top,
                box_h,
                first_visual_line,
                sub_row_y,
                window_rows,
            }
        }
    }

    /// Editor `scroll_y` corresponding to placing the viewport box's top edge at
    /// `local_box_top` pixels below the strip's top edge.
    pub(crate) fn scroll_for_box_top(&self, local_box_top: f32) -> f32 {
        if self.fits {
            let scale = self.row_h / self.line_height;
            (local_box_top / scale).clamp(0.0, self.max_scroll)
        } else {
            let travel = (self.strip_h - self.box_h).max(1.0);
            let fraction = (local_box_top / travel).clamp(0.0, 1.0);
            fraction * self.max_scroll
        }
    }

    /// Editor `scroll_y` when clicking outside the viewport box at `local_y`
    /// pixels below the strip's top edge.
    pub(crate) fn scroll_for_click(&self, local_y: f32) -> f32 {
        if self.fits {
            let max_line = self.total_visual.saturating_sub(1) as f32;
            let row = (local_y / self.row_h).floor().clamp(0.0, max_line);
            (row * self.line_height - self.viewport_h * 0.5).clamp(0.0, self.max_scroll)
        } else {
            self.scroll_for_box_top(local_y - self.box_h * 0.5)
        }
    }

    /// Vertical offset below the strip's top edge for a document-wide mark
    /// (git hunk, bookmark, or search match) at `visual_line`.
    pub(crate) fn mark_y(&self, visual_line: usize, mark_h: f32) -> f32 {
        let max_y = (self.strip_h - mark_h).max(0.0);
        if self.fits {
            (visual_line as f32 * self.row_h).min(max_y)
        } else {
            let denom = self.total_visual.saturating_sub(1).max(1) as f32;
            let fraction = (visual_line as f32 / denom).clamp(0.0, 1.0);
            fraction * max_y
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MinimapLayout;

    #[test]
    fn short_document_fits_one_to_one_without_scrolling() {
        let l = MinimapLayout::compute(50, 600.0, 2.0, 20.0, 600.0, 0.0);
        assert!(l.fits);
        assert_eq!(l.first_visual_line, 0);
        assert_eq!(l.window_rows, 50);
        assert_eq!(l.box_top, 0.0);
        assert_eq!(l.box_h, 60.0);
    }

    #[test]
    fn crossing_available_rows_has_no_height_jump() {
        // 300 lines fits; 301 lines enters sliding window seamlessly.
        let at_300 = MinimapLayout::compute(300, 600.0, 2.0, 20.0, 600.0, 0.0);
        let at_301 = MinimapLayout::compute(301, 600.0, 2.0, 20.0, 600.0, 0.0);
        assert!(at_300.fits);
        assert!(!at_301.fits);
        assert_eq!(at_300.first_visual_line, 0);
        assert_eq!(at_301.first_visual_line, 0);
        assert_eq!(at_300.box_h, at_301.box_h);
        assert_eq!(at_300.box_top, at_301.box_top);
        assert!(at_301.window_rows >= 300);
    }

    #[test]
    fn sliding_window_keeps_editor_top_line_aligned_with_box_top() {
        let total = 5_000;
        let strip_h = 600.0;
        let row_h = 2.0;
        let line_h = 20.0;
        let viewport_h = 600.0;
        let max_s = (total - 1) as f32 * line_h;

        for pct in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
            let scroll = max_s * pct;
            let l = MinimapLayout::compute(total, strip_h, row_h, line_h, viewport_h, scroll);
            assert!(!l.fits);
            // Viewport box stays readable (60px = 30 visible lines * 2px), never 4px.
            assert!((l.box_h - 60.0).abs() < 0.01);
            // The editor's top line sits right at `box_top`.
            let editor_top_line = scroll / line_h;
            let rendered_line_y =
                (editor_top_line - l.first_visual_line as f32) * row_h - l.sub_row_y;
            assert!(
                (rendered_line_y - l.box_top).abs() < 0.01,
                "pct={pct}: line_y={rendered_line_y} box_top={}",
                l.box_top
            );
            // Round-trip: dragging the box to `box_top` yields the same scroll_y.
            let round_trip = l.scroll_for_box_top(l.box_top);
            assert!(
                (round_trip - scroll).abs() < 0.5,
                "pct={pct}: round_trip={round_trip} scroll={scroll}"
            );
        }
    }

    #[test]
    fn scroll_past_eof_clamps_box_to_document_end() {
        let l = MinimapLayout::compute(20, 600.0, 2.0, 20.0, 600.0, 50_000.0);
        assert!(l.fits);
        // Max scroll is 19 * 20 = 380 -> box_top = 380 * 0.1 = 38.0, not 598.0!
        assert!((l.box_top - 38.0).abs() < 0.01);
    }
}
