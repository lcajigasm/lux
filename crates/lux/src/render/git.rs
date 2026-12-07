//! Rendering for in-process Git integration (G15).
//! Gutter indicators, interactive hunk popup, and conflict decorations.

use lux_git::gutter::{GutterMarker, HunkKind};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::git::colors::{GutterKind, gutter_color};
use crate::git::{ConflictMarkerBlock, GutterHunkPopup};
use crate::render::paint::{active_theme, color};
use crate::render::ui_primitives::{
    UiPainter, push_bordered_rect, push_elevated_menu, semantic_colors,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_git(
    git: &mut crate::git::GitState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    sidebar_width: f32,
    gutter_width: f32,
    viewport_width: f32,
    viewport_height: f32,
    editor_top: f32,
    line_height: f32,
    scroll_y: f32,
    scale_factor: f32,
    gutter_quads: &mut Vec<QuadInstance>,
) {
    if git.settings.gutter_indicators {
        render_gutter_markers(
            &git.markers,
            sidebar_width,
            gutter_width,
            editor_top,
            line_height,
            scroll_y,
            scale_factor,
            viewport_height,
            gutter_quads,
        );
    }
    render_conflict_decorations(
        &mut git.conflict_blocks,
        quad_instances,
        glyph_instances,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        font,
        sidebar_width,
        viewport_width,
        editor_top,
        line_height,
        scroll_y,
        scale_factor,
    );
    if let Some(popup) = &mut git.active_popup {
        render_hunk_popup(
            popup,
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            sidebar_width,
            gutter_width,
            editor_top,
            line_height,
            scroll_y,
            scale_factor,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_gutter_markers(
    markers: &[GutterMarker],
    sidebar_width: f32,
    gutter_width: f32,
    editor_top: f32,
    line_height: f32,
    scroll_y: f32,
    scale_factor: f32,
    viewport_height: f32,
    quad_instances: &mut Vec<QuadInstance>,
) {
    if markers.is_empty() {
        return;
    }
    let marker_w = super::text::gutter_marker_width(scale_factor);
    let marker_x = super::text::gutter_marker_x(sidebar_width, gutter_width, scale_factor);
    let surface = active_theme().chrome.gutter;
    let paint = |kind| color(gutter_color(kind, surface));

    for marker in markers {
        let line_0 = marker.line.saturating_sub(1);
        let y = editor_top + line_0 as f32 * line_height - scroll_y;
        // The gutter pass paints over the chrome, so a line that is only
        // partly in the editor is cut at the editor's edges: its bar used
        // to run over the tab row and the status bar.
        let top = y.max(editor_top);
        let height = (y + line_height).min(editor_top + viewport_height) - top;
        if height <= 0.0 {
            continue;
        }
        match marker.kind {
            HunkKind::Added => quad_instances.push(QuadInstance::solid(
                [marker_x, top, marker_w, height],
                paint(GutterKind::Added),
            )),
            HunkKind::Modified => quad_instances.push(QuadInstance::solid(
                [marker_x, top, marker_w, height],
                paint(GutterKind::Modified),
            )),
            HunkKind::Removed => push_removed_triangle(
                quad_instances,
                marker_x,
                y,
                scale_factor,
                paint(GutterKind::Removed),
            ),
        }
    }
}

/// A right-pointing triangle centered on the boundary where lines were
/// removed (the top edge of the line that follows them), as Sublime Text
/// draws it. Built from one-device-pixel rows, so it stays crisp.
pub(crate) fn push_removed_triangle(
    quad_instances: &mut Vec<QuadInstance>,
    x: f32,
    boundary_y: f32,
    scale_factor: f32,
    fill: [f32; 4],
) {
    let half = (4.0 * scale_factor).round().max(3.0);
    let width = (5.0 * scale_factor).round().max(3.0);
    let rows = (2.0 * half) as usize;
    for row in 0..rows {
        let offset = row as f32 + 0.5 - half;
        let w = width * (1.0 - offset.abs() / half);
        if w < 0.5 {
            continue;
        }
        quad_instances.push(QuadInstance::solid(
            [x, boundary_y - half + row as f32, w, 1.0],
            fill,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_hunk_popup(
    popup: &mut GutterHunkPopup,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    sidebar_width: f32,
    gutter_width: f32,
    editor_top: f32,
    line_height: f32,
    scroll_y: f32,
    scale_factor: f32,
) {
    let card_w = 236.0 * scale_factor;
    let card_h = 68.0 * scale_factor;
    let card_x = sidebar_width + super::text::gutter_total_width(gutter_width, scale_factor);
    let card_y = (editor_top + popup.line_index.saturating_sub(1) as f32 * line_height - scroll_y)
        .max(editor_top + 4.0);
    popup.rect = [card_x, card_y, card_w, card_h];

    let theme = active_theme();
    let sem = semantic_colors(&theme);
    let card_bg = super::panel::card_fill(&theme);
    let fg = super::panel::label_ink(&theme, card_bg);
    let border = color(theme.chrome.border);
    let stroke = scale_factor.max(1.0);

    push_elevated_menu(
        quad_instances,
        popup.rect,
        10.0 * scale_factor,
        &theme,
        scale_factor,
        stroke,
    );

    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let font_size = 11.5 * scale_factor;
    let title = format!(
        "Hunk: -{} +{} lines",
        popup.hunk.before_len, popup.hunk.after_len
    );
    ui.icon(
        super::icons::Icon::GitCommit,
        card_x + 10.0 * scale_factor,
        card_y + 10.0 * scale_factor,
        13.0 * scale_factor,
        color(theme.accent),
    );
    ui.draw(
        &title,
        font_size,
        card_x + 28.0 * scale_factor,
        card_y + 10.0 * scale_factor,
        fg,
    );

    let btn_y = card_y + 34.0 * scale_factor;
    let btn_h = 24.0 * scale_factor;
    let pill = btn_h * 0.5;

    let stage_w = 82.0 * scale_factor;
    let stage_x = card_x + 10.0 * scale_factor;
    popup.stage_btn = [stage_x, btn_y, stage_w, btn_h];
    push_bordered_rect(
        quad_instances,
        popup.stage_btn,
        pill,
        sem.success,
        sem.success,
        stroke,
    );
    ui.draw_centered(
        "Stage Hunk",
        font_size,
        popup.stage_btn,
        super::panel::label_ink(&theme, sem.success),
    );

    let rev_w = 64.0 * scale_factor;
    let rev_x = stage_x + stage_w + 6.0 * scale_factor;
    popup.revert_btn = [rev_x, btn_y, rev_w, btn_h];
    push_bordered_rect(
        quad_instances,
        popup.revert_btn,
        pill,
        sem.danger,
        sem.danger,
        stroke,
    );
    ui.draw_centered(
        "Revert",
        font_size,
        popup.revert_btn,
        super::panel::label_ink(&theme, sem.danger),
    );

    let close_w = 58.0 * scale_factor;
    let close_x = rev_x + rev_w + 6.0 * scale_factor;
    popup.close_btn = [close_x, btn_y, close_w, btn_h];
    let neutral = color(theme.chrome.panel_row);
    push_bordered_rect(
        quad_instances,
        popup.close_btn,
        pill,
        neutral,
        border,
        stroke,
    );
    ui.draw_centered(
        "Close",
        font_size,
        popup.close_btn,
        super::panel::label_ink(&theme, neutral),
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_conflict_decorations(
    blocks: &mut [ConflictMarkerBlock],
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    sidebar_width: f32,
    viewport_width: f32,
    editor_top: f32,
    line_height: f32,
    scroll_y: f32,
    scale_factor: f32,
) {
    if blocks.is_empty() {
        return;
    }
    let theme = active_theme();
    let sem = semantic_colors(&theme);
    let border = color(theme.chrome.border);
    let neutral = color(theme.chrome.panel_row);
    let stroke = scale_factor.max(1.0);
    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let font_size = 11.0 * scale_factor;

    for block in blocks.iter_mut() {
        let start_y = editor_top + block.start_line as f32 * line_height - scroll_y;
        let sep_y = editor_top + block.sep_line as f32 * line_height - scroll_y;
        let end_y = editor_top + block.end_line as f32 * line_height - scroll_y;

        if sep_y > start_y {
            quad_instances.push(QuadInstance::solid(
                [sidebar_width, start_y, viewport_width, sep_y - start_y],
                [sem.success[0], sem.success[1], sem.success[2], 0.16],
            ));
        }
        if end_y > sep_y {
            quad_instances.push(QuadInstance::solid(
                [sidebar_width, sep_y, viewport_width, end_y - sep_y],
                [sem.info[0], sem.info[1], sem.info[2], 0.16],
            ));
        }

        let btn_h = 20.0 * scale_factor;
        let btn_y = (start_y - btn_h - 3.0 * scale_factor).max(editor_top);

        let ours_w = 100.0 * scale_factor;
        let ours_x = sidebar_width + 20.0 * scale_factor;
        block.accept_ours_rect = [ours_x, btn_y, ours_w, btn_h];
        push_bordered_rect(
            quad_instances,
            block.accept_ours_rect,
            4.0 * scale_factor,
            sem.success,
            sem.success,
            stroke,
        );
        ui.draw_centered(
            "Accept Current",
            font_size,
            block.accept_ours_rect,
            super::panel::label_ink(&theme, sem.success),
        );

        let theirs_w = 110.0 * scale_factor;
        let theirs_x = ours_x + ours_w + 6.0 * scale_factor;
        block.accept_theirs_rect = [theirs_x, btn_y, theirs_w, btn_h];
        push_bordered_rect(
            quad_instances,
            block.accept_theirs_rect,
            4.0 * scale_factor,
            sem.info,
            sem.info,
            stroke,
        );
        ui.draw_centered(
            "Accept Incoming",
            font_size,
            block.accept_theirs_rect,
            super::panel::label_ink(&theme, sem.info),
        );

        let both_w = 84.0 * scale_factor;
        let both_x = theirs_x + theirs_w + 6.0 * scale_factor;
        block.accept_both_rect = [both_x, btn_y, both_w, btn_h];
        push_bordered_rect(
            quad_instances,
            block.accept_both_rect,
            4.0 * scale_factor,
            neutral,
            border,
            stroke,
        );
        ui.draw_centered(
            "Accept Both",
            font_size,
            block.accept_both_rect,
            super::panel::label_ink(&theme, neutral),
        );
    }
}
