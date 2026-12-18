//! Split editor multi-panel rendering (ST-SPLIT-01).

use lux_core::bookmarks::BookmarkState;
use lux_core::buffer::Buffer;
use lux_core::folding::FoldState;
use lux_core::multicursor::MultiCursor;
use lux_render::{GlyphInstance, QuadInstance};
use lux_ui::{EditorView, Theme};
use swash::FontRef;

use crate::app::{AtlasState, BLINK_INTERVAL, SyntaxState};
use crate::document::Documents;
use crate::minimap::{MinimapState, SyntaxColors, TokenColors};
use crate::pane_view::PaneView;
use crate::render::minimap::{Marks, MinimapDoc, Placement, render_minimap};
use crate::render::paint::{color, faint_rule, push_glyph, syntax_color};
use crate::split::groups::GroupRects;
use crate::split::{SplitLayout, compute_layout_geometry};

/// Strictly clamps a quad instance within a bounding rectangle.
/// Returns None if the quad falls completely outside the bounds.
pub(crate) fn clamp_quad_to_rect(rect: [f32; 4], bounds: [f32; 4]) -> Option<[f32; 4]> {
    super::clip::clip_rect(rect, bounds)
}

/// Parameters required to render the full multi-pane split view (ST-SPLIT-01).
pub(crate) struct SplitRenderParams<'a> {
    pub(crate) split: &'a SplitLayout,
    pub(crate) lsp: &'a crate::lsp::LspState,
    pub(crate) documents: &'a Documents,
    /// The rectangle the groups divide, minimap columns included.
    pub(crate) area: [f32; 4],
    /// Each group's minimap width; zero when the minimap is off.
    pub(crate) minimap_w: f32,
    /// Height of a group's tab strip; zero when the tab row is hidden.
    pub(crate) tab_h: f32,
    pub(crate) scale_factor: f32,
    pub(crate) stroke: f32,
    pub(crate) font_size: f32,
    pub(crate) line_height: f32,
    pub(crate) font: FontRef<'static>,
    pub(crate) active_syntax: Option<&'a SyntaxState>,
    pub(crate) active_buffer: &'a Buffer,
    pub(crate) active_cursors: &'a MultiCursor,
    pub(crate) active_fold_state: &'a FoldState,
    pub(crate) active_bookmarks: &'a BookmarkState,
    pub(crate) elapsed: std::time::Duration,
    pub(crate) active_scroll: (f32, f32),
    pub(crate) theme: &'a Theme,
    pub(crate) syntax_theme: &'static lux_syntax::theme::SyntaxTheme,
    /// Left edge of the pane gutter under the pointer, if any.
    pub(crate) gutter_hover: Option<[f32; 2]>,
}

/// The minimap cache and the focused file's marks, for each group's own
/// minimap.
pub(crate) struct SplitMinimap<'a> {
    pub(crate) state: &'a mut MinimapState,
    pub(crate) marks: Marks<'a>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_split_layout(
    params: &SplitRenderParams,
    mut minimap: Option<SplitMinimap<'_>>,
    editor_view: &mut EditorView,
    atlas_state: &mut AtlasState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    gutter_quads: &mut Vec<QuadInstance>,
    gutter_glyphs: &mut Vec<GlyphInstance>,
) -> Option<(f32, f32)> {
    if !params.split.is_active() {
        return None;
    }

    let geom = compute_layout_geometry(params.split, params.area, params.stroke);
    let groups = crate::split::groups::layout(
        params.split,
        params.area,
        params.stroke,
        params.minimap_w,
        params.tab_h,
    );

    // 1. Render all dividers between panes
    for (rect, div_type) in &geom.dividers {
        let is_dragging = params.split.dragging_divider == Some(*div_type);
        let divider_color = if is_dragging {
            color(params.theme.accent)
        } else {
            color(params.theme.chrome.border)
        };
        quad_instances.push(QuadInstance::solid(*rect, divider_color));
    }

    // 2. Render each pane view with strict geometric boundaries
    let fallback_tab = params
        .documents
        .active_tab
        .or_else(|| params.documents.tabs.tabs().first().map(|t| t.id));
    let fallback_tab = fallback_tab?;
    let mut active_caret = None;

    for (i, group) in groups.iter().enumerate() {
        let default_pane = PaneView::with_geometry(fallback_tab, group.text);
        let pane = params.split.panes.get(i).unwrap_or(&default_pane);
        let is_active_pane = i == params.split.active_pane;

        let caret = render_single_pane(
            pane,
            (i, group),
            minimap.as_mut(),
            is_active_pane,
            params,
            editor_view,
            atlas_state,
            quad_instances,
            glyph_instances,
            gutter_quads,
            gutter_glyphs,
        );
        if is_active_pane {
            active_caret = caret;
        }
    }
    active_caret
}

#[allow(clippy::too_many_arguments)]
fn render_single_pane(
    pane: &PaneView,
    (group_index, group): (usize, &GroupRects),
    minimap: Option<&mut SplitMinimap<'_>>,
    is_active_pane: bool,
    params: &SplitRenderParams,
    editor_view: &mut EditorView,
    atlas_state: &mut AtlasState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    gutter_quads: &mut Vec<QuadInstance>,
    gutter_glyphs: &mut Vec<GlyphInstance>,
) -> Option<(f32, f32)> {
    let bounds = group.text;
    let [px, py, pw, ph] = bounds;

    // Pane background
    quad_instances.push(QuadInstance::solid(bounds, color(params.theme.background)));

    // Active pane indicator border
    if is_active_pane
        && let Some(top_border) = clamp_quad_to_rect([px, py, pw, 2.0 * params.stroke], bounds)
    {
        quad_instances.push(QuadInstance::solid(top_border, color(params.theme.accent)));
    }

    // Resolve buffer, cursors, syntax tokens, fold state, and bookmarks
    let entry_match = params
        .documents
        .entries
        .iter()
        .find(|e| e.tab_id == pane.tab_id);

    let active_bid = params.documents.active_buffer_id();
    let is_cloned_active_buffer = if is_active_pane {
        true
    } else if let Some(active_id) = params.documents.active_tab
        && pane.tab_id == active_id
    {
        true
    } else if let (Some(active_b), Some(entry)) = (active_bid, entry_match) {
        entry.buffer_id == active_b
    } else {
        false
    };

    let (buffer, cursors, fold_state, bookmarks, tokens): (
        &Buffer,
        &MultiCursor,
        &FoldState,
        &BookmarkState,
        &[lux_syntax::Token],
    ) = if is_active_pane {
        (
            params.active_buffer,
            params.active_cursors,
            params.active_fold_state,
            params.active_bookmarks,
            params.active_syntax.map(|s| &s.tokens[..]).unwrap_or(&[]),
        )
    } else if is_cloned_active_buffer {
        let tok_slice = if let Some(syntax) = params.active_syntax {
            &syntax.tokens[..]
        } else if !pane.tokens.is_empty() {
            pane.tokens.as_slice()
        } else {
            &[]
        };
        (
            params.active_buffer,
            &pane.cursors,
            &pane.fold_state,
            &pane.bookmarks,
            tok_slice,
        )
    } else if let Some(entry) = entry_match {
        let tok_slice = if !pane.tokens.is_empty() {
            pane.tokens.as_slice()
        } else {
            &[]
        };
        (
            &entry.buffer,
            &pane.cursors,
            &pane.fold_state,
            &pane.bookmarks,
            tok_slice,
        )
    } else {
        (
            params.active_buffer,
            &pane.cursors,
            &pane.fold_state,
            &pane.bookmarks,
            &[],
        )
    };

    let (scroll_x, scroll_y) = if is_active_pane {
        params.active_scroll
    } else {
        (pane.viewport.scroll_x, pane.viewport.scroll_y)
    };
    let mut pane_viewport = pane.viewport.to_editor_viewport();
    pane_viewport.scroll_x = scroll_x;
    pane_viewport.scroll_y = scroll_y;
    // The group's rectangle this frame, not the one stored when the
    // layout was chosen: the window or the sidebar may have moved since.
    pane_viewport.width = pw;
    pane_viewport.height = ph;

    if let (Some(minimap), Some(rect)) = (minimap, group.minimap) {
        let live = (is_active_pane || is_cloned_active_buffer)
            .then_some(params.active_syntax)
            .flatten()
            .map(SyntaxColors);
        let cached = TokenColors {
            tokens,
            generation: pane.tokens.generation(),
            theme: params.syntax_theme,
            buffer_id: entry_match.map_or(0, |e| e.buffer_id),
        };
        let colors: Option<&dyn lux_ui::minimap::LineColors> = match &live {
            Some(live) => Some(live),
            None if !tokens.is_empty() => Some(&cached),
            None => None,
        };
        let doc = MinimapDoc {
            id: pane.tab_id.as_u64(),
            buffer,
            colors,
            bookmarks,
            folds: fold_state,
        };
        let at = Placement {
            rect,
            group: group_index,
            scale_factor: params.scale_factor,
            line_height: params.line_height,
        };
        let marks = is_active_pane.then_some(&minimap.marks);
        render_minimap(
            minimap.state,
            &doc,
            marks,
            &pane_viewport,
            at,
            params.theme,
            quad_instances,
        );
    }
    let frame = editor_view.build_frame(
        buffer,
        cursors,
        &pane_viewport,
        params.elapsed,
        Some(fold_state),
    );

    let gutter_total_width =
        super::text::gutter_total_width(frame.gutter_width, params.scale_factor);
    let text_left = px + gutter_total_width + 6.0 * params.scale_factor;
    let text_bounds = [text_left, py, (px + pw - text_left).max(0.0), ph];

    // Active line highlight
    for cursor in &frame.cursors {
        if cursor.primary {
            let cur_y = py + cursor.y - scroll_y;
            if let Some(h_rect) = clamp_quad_to_rect(
                [
                    px + gutter_total_width,
                    cur_y,
                    pw - gutter_total_width,
                    params.line_height,
                ],
                text_bounds,
            ) {
                quad_instances.push(QuadInstance::solid(
                    h_rect,
                    color(params.theme.chrome.line_highlight),
                ));
            }
        }
    }

    // Column rulers
    let rule = faint_rule(params.theme);
    for ruler_x in &frame.column_ruler_x {
        let rx = text_left + ruler_x - scroll_x;
        if let Some(r_rect) = clamp_quad_to_rect([rx, py, params.stroke, ph], text_bounds) {
            quad_instances.push(QuadInstance::solid(r_rect, rule));
        }
    }

    // Indent guides and selections
    for line in &frame.lines {
        let y = py + line.top - scroll_y;
        for (level, guide_x) in line.indent_guides.iter().enumerate() {
            let gx = text_left + guide_x - scroll_x;
            let active = line.active_guide == Some(level);
            let (rect, ink) =
                super::text::guide_quad(gx, y, params.line_height, active, params.theme);
            if let Some(g_rect) = clamp_quad_to_rect(rect, text_bounds) {
                quad_instances.push(QuadInstance::solid(g_rect, ink));
            }
        }
    }

    let sel_col = color(params.theme.selection);
    for selection in &frame.selections {
        let y = py + selection.y - scroll_y;
        let width = (selection.x_end - selection.x_start).max(1.0);
        let sx = text_left + selection.x_start - scroll_x;
        if let Some(s_rect) = clamp_quad_to_rect([sx, y, width, params.line_height], text_bounds) {
            quad_instances.push(QuadInstance::solid(s_rect, sel_col));
        }
    }

    if is_active_pane || is_cloned_active_buffer {
        super::diagnostics::paint(
            &params.lsp.diagnostics,
            &frame,
            buffer,
            text_bounds,
            [scroll_x, scroll_y],
            params.line_height,
            params.scale_factor,
            params.theme,
            quad_instances,
        );
    }

    super::text::draw_whitespace(
        &frame,
        text_bounds,
        [text_left - scroll_x, py - scroll_y],
        params.line_height,
        params.theme,
        quad_instances,
    );

    let foreground_col = color(params.theme.foreground);
    let line_pad_y = (params.line_height - params.font_size) * 0.5;

    for line in &frame.lines {
        let y = py + line.top - scroll_y;
        let line_start = buffer.line_start_byte(line.index).unwrap_or(0);
        let line_len = buffer.line_content(line.index).map_or(0, |c| c.len());
        let line_end = line_start + line_len;
        let line_tokens: &[lux_syntax::Token] = if !tokens.is_empty() {
            let start_idx = tokens.partition_point(|t| t.end_byte <= line_start);
            let end_idx =
                tokens[start_idx..].partition_point(|t| t.start_byte < line_end) + start_idx;
            &tokens[start_idx..end_idx]
        } else {
            &[]
        };

        for cluster in line.layout.clusters() {
            let abs_byte = line_start + cluster.byte_range.start;
            let glyph_color = if is_cloned_active_buffer
                && let Some(scope) = params.lsp.annotations.scope(abs_byte)
            {
                syntax_color(params.syntax_theme.color_for_scope(scope))
            } else if let Some(token) = line_tokens
                .iter()
                .find(|t| t.start_byte <= abs_byte && abs_byte < t.end_byte)
            {
                syntax_color(params.syntax_theme.color_for_token(token))
            } else {
                foreground_col
            };
            let start = glyph_instances.len();
            push_glyph(
                &mut atlas_state.atlas,
                &mut atlas_state.dirty,
                &mut atlas_state.scale_cx,
                params.font,
                params.font_size,
                &cluster,
                text_left - scroll_x,
                y + cluster.row as f32 * params.line_height + line_pad_y + line.layout.baseline(),
                glyph_color,
                glyph_instances,
            );
            super::clip::clip_glyphs(glyph_instances, start, text_bounds);
        }
    }

    if is_active_pane {
        super::hints::paint(
            &params.lsp.annotations,
            &frame,
            &pane_viewport,
            text_bounds,
            params.theme,
            params.font,
            params.font_size,
            params.line_height,
            editor_view,
            atlas_state,
            glyph_instances,
        );
    }
    pane_viewport.height = ph;
    super::text::render_gutter(
        &frame,
        super::text::GutterMarks::new(Some(bookmarks), params.gutter_hover, [px, py]),
        &pane_viewport,
        py,
        params.line_height,
        px,
        gutter_total_width,
        params.stroke,
        params.theme,
        atlas_state,
        params.font,
        params.font_size,
        gutter_quads,
        gutter_glyphs,
    );

    // Caret indicators (blinking in active pane, static solid in inactive pane)
    let caret_h = params.font_size + 2.0 * params.stroke;
    let blink_visible = (params.elapsed.as_millis() / BLINK_INTERVAL.as_millis()).is_multiple_of(2);

    let caret_color = if is_active_pane {
        color(params.theme.accent)
    } else {
        inactive_caret(params.theme)
    };
    let mut caret = None;
    for cursor_glyph in &frame.cursors {
        let x = text_left + cursor_glyph.x - scroll_x;
        let y = py + cursor_glyph.y - scroll_y + line_pad_y - params.stroke;

        if is_active_pane && cursor_glyph.primary {
            caret = Some((x, y));
        }
        let should_draw = if is_active_pane {
            cursor_glyph.visible && blink_visible
        } else {
            true // static caret in inactive pane
        };

        if should_draw
            && let Some(c_rect) =
                clamp_quad_to_rect([x, y, 2.0 * params.stroke, caret_h], text_bounds)
        {
            quad_instances.push(QuadInstance::solid(c_rect, caret_color));
        }
    }
    caret
}

fn inactive_caret(theme: &Theme) -> [f32; 4] {
    let line = lux_ui::composite(theme.chrome.line_highlight, theme.background);
    let selected = lux_ui::composite(theme.selection, line);
    let accent = color(theme.accent);
    let mut muted = accent;
    for (channel, base) in muted[..3].iter_mut().zip(color(line)) {
        *channel = *channel * 0.65 + base * 0.35;
    }
    [muted, accent, color(theme.foreground)]
        .into_iter()
        .find(|&ink| {
            [theme.background, line, selected]
                .into_iter()
                .all(|bg| super::panel::contrast_ratio(ink, color(bg)) >= 3.0)
        })
        .unwrap_or_else(|| super::panel::visible_fill(accent, color(selected), 3.1))
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
