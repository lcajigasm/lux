//! Rendering logic for the integrated bottom dock terminal panel.

use swash::FontRef;
use swash::scale::ScaleContext;

use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;

use crate::render::clip::{clip_glyphs, clip_quads};
use crate::render::paint::{active_theme, color, push_glyph};
use crate::term::TerminalState;
use crate::term::dock;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_term(
    term: &mut TerminalState,
    build: &crate::build::BuildState,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    dock_rect: Option<[f32; 4]>,
    scale_factor: f32,
    stroke: f32,
) {
    let Some(rect) = dock_rect.filter(|_| term.visible) else {
        return;
    };
    // Everything below is drawn in the dock's own column and then cut to
    // it, so nothing spills into the sidebar or past the window.
    let (first_quad, first_glyph) = (quad_instances.len(), glyph_instances.len());
    let [dock_x, dock_y, window_width, dock_h] = rect;
    let header_h = dock::HEADER_HEIGHT * scale_factor;
    let grid_y = dock::grid_top(rect, scale_factor);
    let grid_h = (dock_h - header_h).max(1.0);

    // 1. Panel background
    quad_instances.push(QuadInstance::solid(
        [dock_x, grid_y, window_width, grid_h],
        color(active_theme().background),
    ));

    // 2. Header background & border
    quad_instances.push(QuadInstance::solid(
        [dock_x, dock_y, window_width, header_h],
        color(active_theme().chrome.tab_bar),
    ));
    let top_border_color = if term.focused {
        color(active_theme().accent)
    } else {
        color(active_theme().chrome.border)
    };
    quad_instances.push(QuadInstance::solid(
        [dock_x, dock_y, window_width, stroke],
        top_border_color,
    ));
    quad_instances.push(QuadInstance::solid(
        [dock_x, grid_y - stroke, window_width, stroke],
        color(active_theme().chrome.border),
    ));

    // 3. Header tabs (UI sans-serif typography, Codicons, and macOS capsules)
    let theme = active_theme();
    let header_bg = color(theme.chrome.tab_bar);
    let border = color(theme.chrome.border);
    let active_color = if super::ui_primitives::is_light_theme(&theme) {
        color(theme.chrome.panel_input)
    } else {
        super::ui_primitives::mix_rgb(header_bg, color(theme.foreground), 0.12)
    };
    let text_fg = super::panel::label_ink(&theme, active_color);
    let muted_fg = super::panel::hint_ink(&theme, header_bg);
    let ui_font_size = 11.5 * scale_factor;
    let icon_size = 12.0 * scale_factor;
    let pad_y = 3.0 * scale_factor;
    let pill_h = (header_h - 2.0 * pad_y - stroke).max(1.0);
    let pill_y = dock_y + pad_y;
    let pill_r = pill_h * 0.5;
    let mut tab_x = dock_x + 8.0 * scale_factor;
    let tab_w = 90.0 * scale_factor;

    {
        let mut ui = super::ui_primitives::UiPainter::new(
            font,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            glyph_instances,
        );
        for (i, name) in term.session_names.iter().enumerate() {
            let is_active = !term.show_tasks && term.active_tab == i;
            if is_active {
                super::ui_primitives::push_bordered_rect(
                    quad_instances,
                    [tab_x, pill_y, tab_w, pill_h],
                    pill_r,
                    active_color,
                    border,
                    stroke,
                );
            }
            let ink = if is_active { text_fg } else { muted_fg };
            ui.icon(
                super::icons::Icon::Terminal,
                tab_x + 8.0 * scale_factor,
                dock_y + (header_h - icon_size) * 0.5,
                icon_size,
                if is_active {
                    color(theme.accent)
                } else {
                    muted_fg
                },
            );
            let title_x = tab_x + 8.0 * scale_factor + icon_size + 5.0 * scale_factor;
            let title_w = (tab_w - (title_x - tab_x) - 20.0 * scale_factor).max(1.0);
            let start = ui.glyphs.len();
            ui.draw_in_band(name, ui_font_size, title_x, dock_y, header_h, ink);
            clip_glyphs(ui.glyphs, start, [title_x, dock_y, title_w, header_h]);
            ui.icon_centered(
                super::icons::Icon::Close,
                [
                    tab_x + tab_w - 20.0 * scale_factor,
                    dock_y,
                    18.0 * scale_factor,
                    header_h,
                ],
                11.0 * scale_factor,
                muted_fg,
            );
            tab_x += tab_w + 4.0 * scale_factor;
        }

        // '+' New tab button (matches `term::input` 24 pt width + 4 pt gap)
        let add_w = 24.0 * scale_factor;
        let add_rect = [tab_x, pill_y, add_w, pill_h];
        super::ui_primitives::push_bordered_rect(
            quad_instances,
            add_rect,
            pill_r,
            color(theme.chrome.panel),
            border,
            stroke,
        );
        ui.icon_centered(
            super::icons::Icon::Add,
            add_rect,
            12.0 * scale_factor,
            muted_fg,
        );
        tab_x += 28.0 * scale_factor;

        // 'Tasks' button (matches `term::input` 55 pt width)
        let tasks_w = 55.0 * scale_factor;
        let tasks_rect = [tab_x, pill_y, tasks_w, pill_h];
        if term.show_tasks {
            super::ui_primitives::push_bordered_rect(
                quad_instances,
                tasks_rect,
                pill_r,
                active_color,
                border,
                stroke,
            );
        }
        ui.draw_centered(
            "Tasks",
            ui_font_size,
            tasks_rect,
            if term.show_tasks { text_fg } else { muted_fg },
        );

        // Close panel button on far right
        let close_rect = [
            dock_x + window_width - 28.0 * scale_factor,
            dock_y,
            24.0 * scale_factor,
            header_h,
        ];
        ui.icon_centered(
            super::icons::Icon::Close,
            close_rect,
            13.0 * scale_factor,
            muted_fg,
        );
    }

    // 4. Content: the shell grid, the active task's output, or the
    // empty Tasks view.
    if term.show_tasks && term.active_task_pty().is_none() {
        render_tasks_view(
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            rect,
            scale_factor,
        );
    } else {
        let marks = if term.show_tasks && term.active_task == build.task_id {
            Some(super::build_output::LineMarks::new(build))
        } else {
            None
        };
        render_pty_grid(
            term,
            marks.as_ref(),
            quad_instances,
            glyph_instances,
            editor_view,
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            [dock_x, grid_y, window_width, grid_h],
            scale_factor,
            stroke,
        );
    }
    clip_quads(quad_instances, first_quad, rect);
    clip_glyphs(glyph_instances, first_glyph, rect);
}

/// The Tasks view before any task has run.
#[allow(clippy::too_many_arguments)]
fn render_tasks_view(
    _quad_instances: &mut [QuadInstance],
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    rect: [f32; 4],
    scale_factor: f32,
) {
    let font_size = 12.0 * scale_factor;
    let family = editor_view.family().to_string();
    let style = lux_render::LineStyle {
        family: &family,
        font_size,
        ligatures: false,
    };
    // Empty state inside #164's dock rectangle, in the theme's hint ink.
    let grid_y = dock::grid_top(rect, scale_factor);
    let theme = &active_theme();
    let hint = super::panel::hint_ink(theme, color(theme.background));
    let msg = "No project tasks running. Start a task with 'Terminal: Run Project Task'.";
    let line = editor_view.text_layout_mut().layout_line(&style, msg, &[]);
    let base = line.baseline();
    for cluster in line.clusters() {
        push_glyph(
            atlas,
            atlas_dirty,
            scale_cx,
            font,
            font_size,
            &cluster,
            rect[0] + 16.0 * scale_factor,
            grid_y + 16.0 * scale_factor + base,
            hint,
            glyph_instances,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_pty_grid(
    term: &mut TerminalState,
    marks: Option<&super::build_output::LineMarks<'_>>,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef<'static>,
    grid: [f32; 4],
    scale_factor: f32,
    stroke: f32,
) {
    let [grid_x, grid_y, window_width, grid_h] = grid;
    let font_size = 12.0 * scale_factor;
    let char_w = 7.2 * scale_factor;
    let row_h = 16.0 * scale_factor;

    let cols = ((window_width - 16.0 * scale_factor) / char_w)
        .floor()
        .max(10.0) as u16;
    let rows = ((grid_h - 8.0 * scale_factor) / row_h).floor().max(4.0) as u16;
    term.resize(rows, cols);

    let pty = if marks.is_some() {
        term.active_task_pty()
    } else {
        term.active_pty()
    };
    let Some(pty) = pty else {
        return;
    };

    let visible_cells = pty.visible_cells();
    let family = editor_view.family().to_string();
    let style = lux_render::LineStyle {
        family: &family,
        font_size,
        ligatures: false,
    };

    let start_x = grid_x + 8.0 * scale_factor;
    let start_y = grid_y + 4.0 * scale_factor;

    // Render cells
    for (r, row_cells) in visible_cells.iter().enumerate() {
        if r >= rows as usize {
            break;
        }
        let y = start_y + r as f32 * row_h;

        // Build plain text for this row to shape efficiently
        let mut line_text = String::with_capacity(row_cells.len());
        for cell in row_cells {
            line_text.push(cell.c);
        }
        let trimmed_text = line_text.trim_end();
        if trimmed_text.is_empty() {
            continue;
        }

        let line = editor_view
            .text_layout_mut()
            .layout_line(&style, trimmed_text, &[]);
        let base = line.baseline();
        let marked_ink = marks.and_then(|marks| marks.ink(trimmed_text, &active_theme()));

        let default_fg = color(active_theme().foreground);
        for cluster in line.clusters() {
            let col_idx = (cluster.x / char_w).floor() as usize;
            let (fg_color, bg_color) = if let Some(cell) = row_cells.get(col_idx) {
                let fg = cell
                    .fg
                    .map(|[r, g, b]| [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0])
                    .unwrap_or(default_fg);
                let bg = cell
                    .bg
                    .map(|[r, g, b]| [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]);
                (fg, bg)
            } else {
                (default_fg, None)
            };
            let fg_color = marked_ink.unwrap_or(fg_color);

            if let Some(bg) = bg_color {
                quad_instances.push(QuadInstance::solid(
                    [start_x + cluster.x, y, char_w, row_h],
                    bg,
                ));
            }

            push_glyph(
                atlas,
                atlas_dirty,
                scale_cx,
                font,
                font_size,
                &cluster,
                start_x,
                y + base,
                fg_color,
                glyph_instances,
            );
        }
    }

    // Render cursor
    let (cur_row, cur_col) = pty.cursor_position();
    if cur_row < rows as usize && cur_col < cols as usize {
        let cur_x = start_x + cur_col as f32 * char_w;
        let cur_y = start_y + cur_row as f32 * row_h;
        quad_instances.push(QuadInstance::solid(
            [cur_x, cur_y, char_w, row_h],
            color(active_theme().accent),
        ));
    }

    // Underline detected error/file links
    let links = pty.detect_links();
    let snap = pty.snapshot();
    let lines: Vec<&str> = snap.lines().collect();
    for (r, line) in lines.iter().enumerate() {
        if r >= rows as usize {
            break;
        }
        for link in &links {
            let fname = link.path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !fname.is_empty()
                && let Some(col_start) = line.find(fname)
            {
                let link_x = start_x + col_start as f32 * char_w;
                let link_w = fname.len() as f32 * char_w;
                let link_y = start_y + (r + 1) as f32 * row_h - stroke;
                let acc = color(active_theme().accent);
                quad_instances.push(QuadInstance::solid(
                    [link_x, link_y, link_w, stroke * 1.5],
                    [acc[0], acc[1], acc[2], 0.85],
                ));
            }
        }
    }
}
