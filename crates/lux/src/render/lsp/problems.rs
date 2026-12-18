use crate::lsp::{DiagnosticItem, ProblemsPanelState};
use crate::render::paint::{active_theme, color};
use lux_lsp::async_lsp::lsp_types::{DiagnosticSeverity, Url};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use swash::FontRef;
use swash::scale::ScaleContext;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_problems_panel(
    problems: &mut ProblemsPanelState,
    all_diagnostics: &[(Url, Vec<DiagnosticItem>)],
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    font: FontRef,
    panel_x: f32,
    panel_w: f32,
    panel_y: f32,
    panel_h: f32,
    scale_factor: f32,
) {
    problems.rect = [panel_x, panel_y, panel_w, panel_h];
    let theme = active_theme();
    let panel_bg = color(theme.chrome.panel);
    let border = color(theme.chrome.border);
    let sem = crate::render::ui_primitives::semantic_colors(&theme);

    quad_instances.push(QuadInstance::solid(
        [panel_x, panel_y, panel_w, panel_h],
        panel_bg,
    ));
    let stroke_color = if problems.focused {
        color(theme.accent)
    } else {
        border
    };
    quad_instances.push(QuadInstance::solid(
        [panel_x, panel_y, panel_w, scale_factor.max(1.0)],
        stroke_color,
    ));

    let header_h = 28.0 * scale_factor;
    quad_instances.push(QuadInstance::solid(
        [panel_x, panel_y + header_h, panel_w, scale_factor.max(1.0)],
        border,
    ));

    let mut ui = crate::render::ui_primitives::UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let fg = crate::render::panel::label_ink(&theme, panel_bg);
    let icon_size = 14.0 * scale_factor;
    ui.icon(
        crate::render::icons::Icon::Warning,
        panel_x + 12.0 * scale_factor,
        panel_y + (header_h - icon_size) * 0.5,
        icon_size,
        sem.warning,
    );
    let count = all_diagnostics
        .iter()
        .map(|(_, list)| list.len())
        .sum::<usize>();
    problems.selected_index = problems.selected_index.min(count.saturating_sub(1));
    ui.draw_in_band(
        &format!("Problems ({count})"),
        12.0 * scale_factor,
        panel_x + 12.0 * scale_factor + icon_size + 6.0 * scale_factor,
        panel_y,
        header_h,
        fg,
    );

    let row_h = 22.0 * scale_factor;
    let list_top = panel_y + header_h + 4.0 * scale_factor;
    let row_font = 12.0 * scale_factor;

    let capacity = ((panel_h - header_h - 4.0 * scale_factor) / row_h).floor() as usize;
    let first = problems
        .selected_index
        .saturating_sub(capacity.saturating_sub(1));
    for (row_idx, (url, d)) in all_diagnostics
        .iter()
        .flat_map(|(url, rows)| rows.iter().map(move |d| (url, d)))
        .skip(first)
        .take(capacity)
        .enumerate()
    {
        let file_name = url.path().rsplit('/').next().unwrap_or("file");
        let row_y = list_top + row_idx as f32 * row_h;
        if first + row_idx == problems.selected_index {
            quad_instances.push(QuadInstance::solid(
                [panel_x, row_y, panel_w, row_h],
                color(theme.selection),
            ));
        }
        let (sev_icon, sev_color) = match d.severity {
            Some(DiagnosticSeverity::ERROR) | None => {
                (crate::render::icons::Icon::Error, sem.danger)
            }
            Some(DiagnosticSeverity::WARNING) => (crate::render::icons::Icon::Warning, sem.warning),
            _ => (crate::render::icons::Icon::Info, sem.info),
        };
        ui.icon(
            sev_icon,
            panel_x + 14.0 * scale_factor,
            row_y + (row_h - icon_size) * 0.5,
            icon_size,
            sev_color,
        );
        let label = format!(
            "{} [{}:{}]: {}",
            file_name,
            d.range.start.line.saturating_add(1),
            d.range.start.character.saturating_add(1),
            d.message
        );
        let text_x = panel_x + 14.0 * scale_factor + icon_size + 6.0 * scale_factor;
        let text_w = (panel_x + panel_w - text_x - 12.0 * scale_factor).max(0.0);
        let start = ui.glyphs.len();
        ui.draw_in_band(&label, row_font, text_x, row_y, row_h, fg);
        crate::render::clip::clip_glyphs(ui.glyphs, start, [text_x, row_y, text_w, row_h]);
    }
    if count == 0 {
        let hint = crate::render::panel::hint_ink(&theme, panel_bg);
        ui.draw_in_band(
            "No problems reported for open files.",
            row_font,
            panel_x + 14.0 * scale_factor,
            list_top,
            row_h,
            hint,
        );
    }
}
