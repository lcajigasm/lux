//! Command palette. Rows, shortcuts, and the scrollbar come from the shared overlay.

use swash::FontRef;
use swash::scale::ScaleContext;

use crate::overlay_list::centered_frame;
use crate::palette::CommandPaletteState;
use crate::render::overlay_list::{OverlayItem, paint_overlay};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::command_palette::Context;
use lux_ui::editor_view::EditorView;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_command_palette(
    palette: &mut CommandPaletteState,
    viewport_width: f32,
    window_height: f32,
    tab_bar_height: f32,
    status_bar_height: f32,
    scale_factor: f32,
    stroke: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    has_selection: bool,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    let now = std::time::Instant::now();
    let reduced = crate::overlay_motion::reduced_motion();
    let mut context = Context::new();
    context.set("editorFocus", true);
    context.set("hasSelection", has_selection);
    let visual = palette.motion.row(palette.selected_index, now, reduced);
    let open_offset = palette
        .motion
        .open_offset(now, reduced, -8.0 * scale_factor);
    let results = palette.results(&context);
    let items: Vec<OverlayItem<'_>> = results
        .iter()
        .map(|entry| OverlayItem {
            title: entry.command.title.as_str(),
            hits: lux_search::fuzzy::char_spans(&entry.command.title, &entry.indices),
            badge: None,
            detail: palette.shortcuts.get(&entry.command.id).map(String::as_str),
            icon: Some(command_icon(&entry.command.title)),
            keycap: true,
            swatches: None,
            ..Default::default()
        })
        .collect();
    let items = if let Some(review) = &palette.review {
        review
            .rows
            .iter()
            .map(|label| OverlayItem {
                title: label.as_str(),
                ..Default::default()
            })
            .collect()
    } else {
        items
    };
    let frame = centered_frame(
        viewport_width,
        window_height,
        tab_bar_height,
        status_bar_height,
        scale_factor,
        items.len(),
        palette.selected_index,
    );
    paint_overlay(
        &frame,
        palette.placeholder(),
        &palette.query,
        &items,
        palette.selected_index,
        visual,
        open_offset,
        scale_factor,
        stroke,
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        theme,
        quad_instances,
        glyph_instances,
    );
    crate::overlay_motion::note_if_animating(&palette.motion, now);
}

fn command_icon(title: &str) -> super::icons::Icon {
    use super::icons::Icon;
    let prefix = title.split(':').next().unwrap_or("").trim();
    match prefix {
        "File" => Icon::File,
        "Edit" => Icon::Edit,
        "Selection" => Icon::Selection,
        "Find" | "Search" => Icon::Search,
        "View" | "Layout" => Icon::View,
        "Goto" => Icon::Code,
        "Git" => Icon::GitBranch,
        "Terminal" => Icon::Terminal,
        "Build" | "Tools" => Icon::Tools,
        "Preferences" | "Settings" => Icon::SettingsGear,
        "Theme" | "UI" => Icon::Paintcan,
        "Snippet" | "Snippets" => Icon::Snippet,
        "Project" => Icon::Folder,
        "LSP" => Icon::Sparkle,
        "Plugin" | "Plugins" => Icon::Extensions,
        _ => Icon::Command,
    }
}

#[cfg(test)]
mod tests {
    use super::super::panel::push_rounded_surface;

    #[test]
    fn a_card_shadow_is_a_soft_halo() {
        let cases = [
            ([0.93, 0.91, 0.84, 1.0], 0.12_f32),
            ([0.16, 0.16, 0.14, 1.0], 0.15),
        ];
        for (fill, cap) in cases {
            let mut quads = Vec::new();
            push_rounded_surface(
                &mut quads,
                [10.0, 20.0, 400.0, 300.0],
                12.0,
                fill,
                fill,
                40.0,
                2.0,
            );
            let shadows: Vec<_> = quads.iter().filter(|quad| quad.color[3] < 0.5).collect();
            assert!(shadows.len() >= 3, "{}", shadows.len());
            assert!(shadows.iter().all(|quad| quad.color[3] <= cap));
        }
    }
}
