//! Render pass for the minimap overview widget: syntax-colored word
//! strokes, the viewport box, and git, bookmark and search marks.

use crate::app::SyntaxState;
use crate::git::colors::{GutterKind, gutter_color};
use crate::minimap::SyntaxColors;
use crate::minimap::layout::MinimapLayout;
use crate::minimap::{MINIMAP_ROW_HEIGHT, MinimapState};
use crate::render::paint::{color, faint_rule};
use crate::search::SearchBarState;
use crate::ui::UiOverlays;
use lux_core::bookmarks::BookmarkState;
use lux_core::buffer::Buffer;
use lux_core::folding::FoldState;
use lux_git::gutter::{GutterMarker, HunkKind};
use lux_render::QuadInstance;
use lux_ui::minimap::{LineColors, MinimapWindowFrame};
use lux_ui::{Theme, Viewport};

/// The document the minimap shows.
pub(crate) struct MinimapDoc<'a> {
    pub(crate) id: u64,
    pub(crate) buffer: &'a Buffer,
    pub(crate) colors: Option<&'a dyn LineColors>,
    pub(crate) bookmarks: &'a BookmarkState,
    pub(crate) folds: &'a FoldState,
}

/// Marks that belong to the focused file only: its git hunks and its
/// Cmd+F matches.
pub(crate) struct Marks<'a> {
    pub(crate) git: &'a [GutterMarker],
    pub(crate) search: Option<&'a SearchBarState>,
}

/// Where one minimap goes and which cache it reads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Placement {
    /// `[x, y, width, height]` in physical pixels.
    pub(crate) rect: [f32; 4],
    /// Split group index; the single layout is group 0.
    pub(crate) group: usize,
    pub(crate) scale_factor: f32,
    pub(crate) line_height: f32,
}

/// Where the strip sits and how big one row is, in physical pixels.
struct Strip {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    row_h: f32,
    stroke: f32,
}

#[cfg(test)]
impl Strip {
    fn row_y(&self, row: usize) -> f32 {
        self.y + row as f32 * self.row_h
    }
}

/// Bookmark marks take the gutter's bookmark cyan.
const BOOKMARK: [f32; 4] = [0.25, 0.70, 0.95, 0.95];

impl Placement {
    /// The single layout's minimap: the editor column's right edge, from
    /// the tab row to the editor's bottom, above the find bar and the dock.
    pub(crate) fn single(
        minimap_w: f32,
        window_w: f32,
        (tab_bar_height, editor_bottom): (f32, f32),
        scale_factor: f32,
        line_height: f32,
    ) -> Self {
        let h = (editor_bottom - tab_bar_height).max(0.0);
        Self {
            rect: [window_w - minimap_w, tab_bar_height, minimap_w, h],
            group: 0,
            scale_factor,
            line_height,
        }
    }
}

pub(crate) fn render_minimap(
    minimap: &mut MinimapState,
    doc: &MinimapDoc<'_>,
    marks: Option<&Marks<'_>>,
    viewport: &Viewport,
    at: Placement,
    theme: &Theme,
    quad_instances: &mut Vec<QuadInstance>,
) {
    let [x, y, minimap_w, minimap_h] = at.rect;
    let row_h = MINIMAP_ROW_HEIGHT * at.scale_factor;
    let available_rows = (minimap_h / row_h).floor() as usize;
    if minimap_w <= 0.0 || available_rows == 0 {
        return;
    }
    let strip = Strip {
        x,
        y,
        w: minimap_w,
        h: minimap_h,
        row_h,
        stroke: at.scale_factor,
    };
    let line_height = at.line_height.max(1.0);
    let total_visual = doc.folds.total_visual_lines(doc.buffer.len_lines()).max(1);
    let layout = MinimapLayout::compute(
        total_visual,
        strip.h,
        strip.row_h,
        line_height,
        viewport.height,
        viewport.scroll_y,
    );
    let dragging = minimap.drag.is_some();
    let hovered = minimap.hovered;
    let Some(frame) = minimap.group_window_frame(
        at.group,
        doc.id,
        doc.buffer,
        layout.first_visual_line,
        layout.window_rows,
        Some(doc.folds),
        doc.colors,
    ) else {
        return;
    };

    let bg = color(theme.background);
    let well = [bg[0] * 0.95, bg[1] * 0.95, bg[2] * 0.95, bg[3]];
    quad_instances.push(QuadInstance::solid(
        [strip.x, strip.y, strip.w, strip.h],
        well,
    ));
    quad_instances.push(QuadInstance::solid(
        [strip.x, strip.y, strip.stroke, strip.h],
        faint_rule(theme),
    ));
    paint_viewport_box(&layout, &strip, theme, hovered, dragging, quad_instances);
    paint_strokes(&frame, &layout, &strip, theme, quad_instances);
    paint_marks(marks, doc, &strip, theme, quad_instances);
}

/// The focused document's minimap, with its git and search marks.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_focused(
    ui: &mut UiOverlays,
    id: u64,
    buffer: &Buffer,
    syntax: Option<&SyntaxState>,
    (bookmarks, folds): (&BookmarkState, &FoldState),
    viewport: &Viewport,
    at: Placement,
    theme: &Theme,
    quad_instances: &mut Vec<QuadInstance>,
) {
    let colors = syntax.map(SyntaxColors);
    let doc = MinimapDoc {
        id,
        buffer,
        colors: colors.as_ref().map(|c| c as &dyn LineColors),
        bookmarks,
        folds,
    };
    let marks = Marks {
        git: if ui.git.settings.gutter_indicators {
            &ui.git.markers
        } else {
            &[]
        },
        search: ui.search_bar.as_ref(),
    };
    render_minimap(
        &mut ui.minimap,
        &doc,
        Some(&marks),
        viewport,
        at,
        theme,
        quad_instances,
    );
}

/// Each visible window row's words, in their syntax colors, one column per
/// 0.9 points so ~78 columns fit cleanly inside the 80 pt rail. All strokes
/// join the frame's one instanced quad batch and are clipped to the strip.
fn paint_strokes(
    frame: &MinimapWindowFrame,
    layout: &MinimapLayout,
    strip: &Strip,
    theme: &Theme,
    quad_instances: &mut Vec<QuadInstance>,
) {
    let char_w = 0.9 * strip.stroke;
    let left = strip.x + 6.0 * strip.stroke;
    let right = strip.x + strip.w - 4.0 * strip.stroke;
    let plain = density_bar(color(theme.foreground), color(theme.background));
    let h = (strip.row_h - strip.stroke).max(1.0);
    // Offset each row's stroke inside its `row_h` cell (1 physical pixel on
    // both 1x and 2x displays) so row 0 sits clear of the top viewport-box
    // hairline and tab-bar border instead of colliding with `strip.y`.
    let row_pad = ((strip.row_h - h) * 0.5).ceil();
    // A half-pixel radius makes the quad shader's coverage soften each
    // stroke's ends, so a word reads as a smudge of text, not a hard block.
    let radius = 0.5 * strip.stroke;
    let strip_bottom = strip.y + strip.h;
    for row in 0..frame.row_count {
        let raw_y = strip.y + row as f32 * strip.row_h + row_pad - layout.sub_row_y;
        let top = raw_y.max(strip.y);
        let bottom = (raw_y + h).min(strip_bottom);
        let clipped_h = bottom - top;
        if clipped_h <= 0.0 {
            continue;
        }
        for span in frame.row_spans(row) {
            let x = left + span.start as f32 * char_w;
            if x >= right {
                break;
            }
            let w = (span.len as f32 * char_w).min(right - x);
            let ink = span.color.map_or(plain, |[r, g, b]| {
                [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 0.85]
            });
            quad_instances.push(QuadInstance::rounded([x, top, w, clipped_h], ink, radius));
        }
    }
}

/// The translucent "you are here" box. Its top follows the scroll offset
/// continuously, so a drag moves it smoothly rather than a row at a time.
fn paint_viewport_box(
    layout: &MinimapLayout,
    strip: &Strip,
    theme: &Theme,
    hovered: bool,
    dragging: bool,
    quad_instances: &mut Vec<QuadInstance>,
) {
    let vy = strip.y + layout.box_top;
    let vh = layout.box_h;
    if vh <= 0.0 {
        return;
    }
    let sel = color(theme.selection);
    let mut band = viewport_band(theme);
    if dragging {
        let dark =
            color(theme.background)[0] + color(theme.background)[1] + color(theme.background)[2]
                < 1.5;
        band[3] = if dark { 0.18 } else { 0.14 };
    } else if hovered {
        let dark =
            color(theme.background)[0] + color(theme.background)[1] + color(theme.background)[2]
                < 1.5;
        band[3] = if dark { 0.13 } else { 0.10 };
    }
    quad_instances.push(QuadInstance::solid([strip.x, vy, strip.w, vh], band));
    let edge_h = 1.0_f32;
    let edge_color = [sel[0], sel[1], sel[2], 0.55];
    for edge in [vy, (vy + vh - edge_h).max(vy)] {
        quad_instances.push(QuadInstance::solid(
            [strip.x, edge, strip.w, edge_h],
            edge_color,
        ));
    }
}

/// The visible-region band: the foreground at 8% on a dark page and 6%
/// on a light one. An 18% tint of Lux Dark's amber selection painted a
/// strong brown block over the top of the strip.
fn viewport_band(theme: &Theme) -> [f32; 4] {
    let ink = color(theme.foreground);
    let page = color(theme.background);
    let dark = page[0] + page[1] + page[2] < 1.5;
    [ink[0], ink[1], ink[2], if dark { 0.08 } else { 0.06 }]
}

/// Git changes on the left edge (green added, orange modified, red
/// removed), bookmarks on the right edge, and Cmd+F matches as gold ticks
/// across the strip. Mapped proportionally across the full document height so
/// every mark in a long file is visible and clickable.
fn paint_marks(
    marks: Option<&Marks<'_>>,
    doc: &MinimapDoc<'_>,
    strip: &Strip,
    theme: &Theme,
    quad_instances: &mut Vec<QuadInstance>,
) {
    let total_visual = doc.folds.total_visual_lines(doc.buffer.len_lines()).max(1);
    let layout = MinimapLayout::compute(total_visual, strip.h, strip.row_h, 1.0, strip.h, 0.0);
    let visual_of = |line: usize| doc.folds.buffer_to_visual_line(line);
    let edge_w = 2.0 * strip.stroke;
    let git = marks.map_or(&[][..], |m| m.git);
    for marker in git {
        let Some(visual) = visual_of((marker.line as usize).saturating_sub(1)) else {
            continue;
        };
        let kind = match marker.kind {
            HunkKind::Added => GutterKind::Added,
            HunkKind::Modified => GutterKind::Modified,
            HunkKind::Removed => GutterKind::Removed,
        };
        let y = strip.y + layout.mark_y(visual, strip.row_h);
        quad_instances.push(QuadInstance::solid(
            [strip.x, y, edge_w, strip.row_h],
            color(gutter_color(kind, theme.background)),
        ));
    }
    for line in doc.bookmarks.iter() {
        if let Some(visual) = visual_of(line) {
            let y = strip.y + layout.mark_y(visual, strip.row_h);
            quad_instances.push(QuadInstance::solid(
                [strip.x + strip.w - edge_w, y, edge_w, strip.row_h],
                BOOKMARK,
            ));
        }
    }
    let Some(search) = marks.and_then(|m| m.search) else {
        return;
    };
    let current = search.search_bar.current_index();
    let tick_h = strip.row_h.max(2.0 * strip.stroke);
    for (i, m) in search.search_bar.matches().iter().enumerate() {
        let Some(visual) = visual_of(m.head.line) else {
            continue;
        };
        let tick = if current == Some(i) {
            [1.0, 0.85, 0.20, 0.95]
        } else {
            [0.85, 0.65, 0.15, 0.70]
        };
        let y = strip.y + layout.mark_y(visual, tick_h);
        quad_instances.push(QuadInstance::solid([strip.x, y, strip.w, tick_h], tick));
    }
}

/// Density bars are a fraction of the foreground, drawn on a slightly
/// darker copy of the page. Solarized Dark's body color at 28% alpha
/// lands 37 levels from `#002b36`, under the capture check, so the
/// minimap reads as empty. Raise the alpha until the composited bar
/// clears the page, and leave a strong foreground at the soft alpha.
fn density_bar(foreground: [f32; 4], background: [f32; 4]) -> [f32; 4] {
    let mut ink = foreground;
    for _ in 0..8 {
        for step in 0..=12 {
            let alpha = 0.28 + step as f32 * 0.05;
            let bar = [ink[0], ink[1], ink[2], alpha];
            if composited_gap(bar, background) >= 56 {
                return bar;
            }
        }
        let sum = background[0] + background[1] + background[2];
        let target = if sum < 1.5 { 1.0 } else { 0.0 };
        ink = [
            ink[0] + (target - ink[0]) * 0.2,
            ink[1] + (target - ink[1]) * 0.2,
            ink[2] + (target - ink[2]) * 0.2,
            1.0,
        ];
    }
    [ink[0], ink[1], ink[2], 0.88]
}

/// Chebyshev gap, in 8-bit levels, of a bar composited over the minimap
/// well (`background * 0.95`) against the editor page. Straight alpha,
/// the same space as the `Rgba8Unorm` snapshot.
fn composited_gap(bar: [f32; 4], background: [f32; 4]) -> i32 {
    let alpha = bar[3].clamp(0.0, 1.0);
    let mut gap = 0;
    for channel in 0..3 {
        let under = background[channel] * 0.95;
        let mixed = bar[channel] * alpha + under * (1.0 - alpha);
        let left = (mixed.clamp(0.0, 1.0) * 255.0).round() as i32;
        let right = (background[channel].clamp(0.0, 1.0) * 255.0).round() as i32;
        gap = gap.max((left - right).abs());
    }
    gap
}

#[cfg(test)]
mod tests {
    use super::{composited_gap, density_bar, viewport_band};
    use crate::render::paint::color;

    fn rgba(hex: &str) -> [f32; 4] {
        color(lux_ui::Color::from_hex(hex).expect("hex"))
    }

    #[test]
    fn solarized_dark_bars_clear_the_editor() {
        let background = rgba("002b36");
        let bar = density_bar(rgba("839496"), background);
        assert!(composited_gap(bar, background) >= 56, "gap too small");
    }

    #[test]
    fn solarized_light_bars_clear_the_editor() {
        let background = rgba("fdf6e3");
        let bar = density_bar(rgba("657b83"), background);
        assert!(composited_gap(bar, background) >= 56);
    }

    #[test]
    fn monokai_keeps_the_soft_bar() {
        let bar = density_bar(rgba("f8f8f2"), rgba("272822"));
        assert!((bar[3] - 0.28).abs() < 0.001);
    }

    #[test]
    fn the_viewport_band_is_a_faint_foreground_on_every_theme() {
        let schemes = crate::color_scheme::bundled_schemes();
        for name in crate::color_scheme::theme_names(schemes) {
            let theme = crate::color_scheme::theme_for(schemes, name);
            let band = viewport_band(&theme);
            let ink = color(theme.foreground);
            assert_eq!(&band[..3], &ink[..3], "{name}");
            let page = color(theme.background);
            let dark = page[0] + page[1] + page[2] < 1.5;
            assert_eq!(band[3], if dark { 0.08 } else { 0.06 }, "{name}");
            // Subtle but present: two to thirty 8-bit levels off the well.
            let shift = (0..3)
                .map(|c| {
                    let well = page[c] * 0.95;
                    let mixed = band[c] * band[3] + well * (1.0 - band[3]);
                    ((mixed - well) * 255.0).abs()
                })
                .fold(0.0_f32, f32::max);
            assert!((2.0..=30.0).contains(&shift), "{name}: band shifts {shift}");
        }
    }

    #[test]
    fn first_line_is_visible_and_unoccluded_at_top_of_file() {
        use super::{MinimapDoc, Placement, render_minimap};
        use crate::minimap::MinimapState;
        use lux_core::bookmarks::BookmarkState;
        use lux_core::buffer::Buffer;
        use lux_core::folding::FoldState;
        use lux_ui::{Theme, Viewport};

        for (scale, lines) in [(1.0_f32, 10), (2.0_f32, 10), (2.0_f32, 1_000)] {
            let text: String = (0..lines)
                .map(|i| format!("fn line_{i}() {{}}\n"))
                .collect();
            let buffer = Buffer::from_bytes(text.as_bytes()).unwrap();
            let bookmarks = BookmarkState::new();
            let folds = FoldState::new();
            let doc = MinimapDoc {
                id: 1,
                buffer: &buffer,
                colors: None,
                bookmarks: &bookmarks,
                folds: &folds,
            };
            let mut state = MinimapState::new();
            let strip_y = 32.0 * scale;
            let strip_h = 300.0 * scale;
            let viewport = Viewport {
                width: 800.0 * scale,
                height: strip_h,
                scroll_x: 0.0,
                scroll_y: 0.0,
            };
            let place = Placement {
                rect: [720.0 * scale, strip_y, 80.0 * scale, strip_h],
                group: 0,
                scale_factor: scale,
                line_height: 20.0 * scale,
            };
            let mut quads = Vec::new();
            render_minimap(
                &mut state,
                &doc,
                None,
                &viewport,
                place,
                &Theme::MONOKAI,
                &mut quads,
            );

            // Row 0's strokes must exist inside the first row cell and sit
            // clear of the 1px top viewport-box hairline at `strip_y`.
            let row_h = crate::minimap::MINIMAP_ROW_HEIGHT * scale;
            let row0_idx = quads
                .iter()
                .position(|q| {
                    q.radius > 0.0
                        && q.rect[1] >= strip_y + 1.0
                        && q.rect[1] + q.rect[3] <= strip_y + row_h
                })
                .unwrap_or_else(|| panic!("scale={scale}, lines={lines}: missing row 0 stroke"));

            // No full-width viewport-box quad may be painted after row 0.
            let full_width_after = quads[row0_idx + 1..]
                .iter()
                .any(|q| q.rect[0] == place.rect[0] && q.rect[2] == place.rect[2]);
            assert!(
                !full_width_after,
                "scale={scale}, lines={lines}: viewport box painted over row 0"
            );
        }
    }
}

#[cfg(test)]
#[path = "minimap_marks_tests.rs"]
mod marks_tests;
