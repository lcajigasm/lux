//! Keep completion rows inside the editor and documentation outside the rows.
use crate::overlay_list::{ListFrame, anchored_frame};

pub(super) fn completion(
    [cursor_x, cursor_y, line_height]: [f32; 3],
    [viewport_width, window_right, editor_top, window_height]: [f32; 4],
    scale: f32,
    total: usize,
    selected: usize,
) -> Option<ListFrame> {
    let margin = 8.0 * scale;
    let width = (viewport_width * 0.46)
        .clamp(320.0 * scale, 560.0 * scale)
        .min(window_right - 2.0 * margin);
    let top = editor_top + margin;
    let bottom = window_height - margin;
    let below = (cursor_y + line_height).max(top);
    let above = cursor_y.min(bottom);
    let space = (bottom - below).max(above - top);
    // anchored_frame requires one row and two 8pt insets.
    if width < 80.0 * scale || space < 52.0 * scale || total == 0 {
        return None;
    }
    let x = cursor_x.clamp(margin, (window_right - width - margin).max(margin));
    let cap = (window_height * 0.4).max(144.0 * scale).min(space);
    let mut frame = anchored_frame(x, below, width, cap, scale, total, selected);
    if below + frame.height > bottom {
        frame = anchored_frame(
            x,
            (above - frame.height).max(top),
            width,
            cap,
            scale,
            total,
            selected,
        );
    }
    Some(frame)
}

pub(super) fn documentation(
    [x, y, w, h]: [f32; 4],
    [width, height]: [f32; 2],
    [right, bottom]: [f32; 2],
    scale: f32,
) -> Option<[f32; 4]> {
    let margin = 8.0 * scale;
    let gap = 6.0 * scale;
    let max_x = right - width - margin;
    let max_y = bottom - height - margin;
    if max_x < margin || max_y < margin {
        return None;
    }
    let side_y = y.min(max_y).max(margin);
    let stacked_x = x.min(max_x).max(margin);
    let (left, top) = if x + w + gap <= max_x {
        (x + w + gap, side_y)
    } else if x - gap - width >= margin {
        (x - gap - width, side_y)
    } else if y + h + gap <= max_y {
        (stacked_x, y + h + gap)
    } else if y - gap - height >= margin {
        (stacked_x, y - gap - height)
    } else {
        return None;
    };
    Some([left, top, width, height])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completion_and_documentation_fit_or_defer_in_narrow_windows() {
        for s in [1.0, 2.0] {
            for (width, height) in [(240.0, 300.0), (600.0, 350.0), (1000.0, 800.0)] {
                let w = width * s;
                let h = height * s;
                for y in [40.0 * s, h / 2.0, h - 28.0 * s] {
                    let f =
                        completion([w - 2.0, y, 20.0 * s], [w, w, 32.0 * s, h], s, 80, 40).unwrap();
                    let rect = [f.left, f.top, f.width, f.height];
                    assert!(f.left >= 0.0 && f.left + f.width <= w);
                    assert!(f.top >= 32.0 * s && f.top + f.height <= h);
                    assert!(f.top + f.height <= y || f.top >= y + 20.0 * s);
                    if let Some([dx, dy, dw, dh]) =
                        documentation(rect, [180.0 * s, 80.0 * s], [w, h], s)
                    {
                        assert!(dx >= 0.0 && dy >= 0.0 && dx + dw <= w && dy + dh <= h);
                        assert!(
                            super::super::super::clip::clip_rect([dx, dy, dw, dh], rect).is_none()
                        );
                    }
                }
            }
        }
        assert!(completion([10.0, 20.0, 20.0], [40.0, 40.0, 0.0, 50.0], 1.0, 20, 0).is_none());
        assert!(
            documentation([8.0, 8.0, 200.0, 100.0], [180.0, 80.0], [220.0, 120.0], 1.0).is_none()
        );
    }
}
