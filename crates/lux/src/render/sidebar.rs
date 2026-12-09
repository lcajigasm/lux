//! Rendering logic for the file tree sidebar (G12).
//!
//! The sidebar is a rounded panel that floats on the window with a margin
//! on every side, as a macOS sidebar does; the window controls sit in its
//! top corner. Rows are the UI sans-serif face with Codicons, and the
//! selected row is the accent while the tree has the keyboard.

use swash::FontRef;
use swash::scale::ScaleContext;

use crate::render::icons::{Icon, file_icon};
use crate::render::paint::color;
use crate::render::ui_primitives::{UiPainter, push_bordered_rect, push_elevated_menu};
use crate::sidebar::{SIDEBAR_HEADER_HEIGHT, SIDEBAR_ROW_HEIGHT, SidebarState};
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::editor_view::EditorView;
use lux_ui::file_tree::NodeKind;

const HEADER_FONT_PT: f32 = 11.0;
const TREE_FONT_PT: f32 = 13.0;
const INDENT_STEP_PT: f32 = 14.0;
/// Space between the panel and the window edge.
pub(crate) const PANEL_MARGIN_PT: f32 = 6.0;
const PANEL_RADIUS_PT: f32 = 10.0;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_sidebar(
    sidebar: &mut SidebarState,
    sidebar_width: f32,
    tab_bar_height: f32,
    content_height: f32,
    scale_factor: f32,
    stroke: f32,
    _font_size: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    if !sidebar.visible || sidebar_width <= 0.0 {
        return;
    }

    let root_title = sidebar.root_name();
    let drop_target = sidebar
        .drag
        .as_ref()
        .filter(|drag| drag.active)
        .and_then(|drag| drag.drop_target);
    let Some(root_id) = sidebar.tree.as_ref().map(|tree| tree.root()) else {
        return;
    };

    let bg = color(theme.chrome.sidebar);
    let border = color(theme.chrome.border);
    let accent = color(theme.accent);
    let foreground = super::panel::label_ink(theme, bg);
    let muted = super::panel::hint_ink(theme, bg);

    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );

    // 1. The panel: from the top of the window, over the tab row's share
    // of the sidebar column, down to the status bar.
    let margin = PANEL_MARGIN_PT * scale_factor;
    let left = margin;
    let right = (sidebar_width - margin * 0.5).max(left + 1.0);
    super::panel::push_rounded_surface(
        quad_instances,
        [
            left,
            margin,
            right - left,
            (tab_bar_height + content_height - 2.0 * margin).max(1.0),
        ],
        PANEL_RADIUS_PT * scale_factor,
        bg,
        border,
        10.0 * scale_factor,
        stroke,
    );

    // 2. Section header with workspace icon, title, and close button.
    let header_h = SIDEBAR_HEADER_HEIGHT * scale_factor;
    if drop_target == Some(root_id) {
        quad_instances.push(QuadInstance::solid(
            [
                left + margin,
                tab_bar_height + header_h - 2.0 * stroke,
                right - left - 2.0 * margin,
                2.0 * stroke,
            ],
            accent,
        ));
    }

    let header_font = HEADER_FONT_PT * scale_factor;
    let header_icon_size = 13.0 * scale_factor;
    let header_x = left + 12.0 * scale_factor;
    ui.icon(
        Icon::Files,
        header_x,
        tab_bar_height + (header_h - header_icon_size) * 0.5,
        header_icon_size,
        muted,
    );
    ui.draw_in_band(
        &root_title,
        header_font,
        header_x + header_icon_size + 6.0 * scale_factor,
        tab_bar_height,
        header_h,
        muted,
    );
    let close_rect = [
        right - 26.0 * scale_factor,
        tab_bar_height,
        22.0 * scale_factor,
        header_h,
    ];
    ui.icon_centered(Icon::Close, close_rect, 13.0 * scale_factor, muted);

    // 3. File tree rows, scissored to the list area.
    let rows_top = tab_bar_height + header_h;
    let list_bottom =
        tab_bar_height + content_height - margin - PANEL_RADIUS_PT * scale_factor * 0.5;
    let tree_bounds = [
        left + stroke,
        rows_top,
        (right - left - 2.0 * stroke).max(0.0),
        (list_bottom - rows_top).max(0.0),
    ];
    let row_quads = quad_instances.len();
    let row_glyphs = ui.glyphs.len();
    let row_h = SIDEBAR_ROW_HEIGHT * scale_factor;
    let tree_font = TREE_FONT_PT * scale_factor;

    let rows = crate::sidebar::folders::slots(sidebar);
    let selected_id = sidebar.selected_node;
    let editing_slot = sidebar
        .inline_input
        .as_ref()
        .and_then(|input| crate::sidebar::inline::slot_index(input, &rows));

    let guide_color = [border[0], border[1], border[2], 0.45];
    // The accent while the tree has the keyboard, a quiet fill otherwise.
    let sel_fill = if sidebar.focused {
        super::panel::accent_selection(theme, bg)
    } else {
        color(theme.chrome.panel_row)
    };
    let sel_ink = super::panel::label_ink(theme, sel_fill);

    for (i, row) in rows.iter().enumerate() {
        let row_y = rows_top + i as f32 * row_h - sidebar.scroll_y;
        if row_y + row_h < rows_top || row_y > list_bottom {
            continue;
        }

        let is_selected = selected_id == Some(row.id);
        let inset_x = left + 6.0 * scale_factor;
        if is_selected {
            quad_instances.push(QuadInstance::rounded(
                [
                    inset_x,
                    row_y + 1.0 * scale_factor,
                    (right - inset_x - 6.0 * scale_factor).max(1.0),
                    (row_h - 2.0 * scale_factor).max(1.0),
                ],
                sel_fill,
                6.0 * scale_factor,
            ));
        }
        if drop_target == Some(row.id) && row.root == 0 {
            quad_instances.push(QuadInstance::solid(
                [
                    inset_x,
                    row_y + row_h - 2.0 * stroke,
                    (right - inset_x - 6.0 * scale_factor).max(1.0),
                    2.0 * stroke,
                ],
                accent,
            ));
        }

        // Subtle vertical indent guides for nested levels.
        for level in 0..row.depth {
            let guide_x =
                inset_x + 12.0 * scale_factor + level as f32 * INDENT_STEP_PT * scale_factor;
            quad_instances.push(QuadInstance::solid(
                [guide_x, row_y, stroke, row_h],
                guide_color,
            ));
        }

        let base_x =
            inset_x + 6.0 * scale_factor + row.depth as f32 * INDENT_STEP_PT * scale_factor;
        let (muted, accent) = if is_selected {
            (sel_ink, sel_ink)
        } else {
            (muted, accent)
        };
        let chevron_w = 13.0 * scale_factor;
        let icon_size = 14.0 * scale_factor;
        let icon_y = row_y + (row_h - icon_size) * 0.5;

        if row.kind == NodeKind::Directory {
            let chevron = if row.expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            ui.icon(
                chevron,
                base_x,
                row_y + (row_h - chevron_w) * 0.5,
                chevron_w,
                muted,
            );
            let folder_icon = if row.expanded {
                Icon::FolderOpened
            } else {
                Icon::Folder
            };
            ui.icon(
                folder_icon,
                base_x + chevron_w + 2.0 * scale_factor,
                icon_y,
                icon_size,
                accent,
            );
        } else {
            let (ic, ic_color) = file_icon(&row.name, theme);
            let ic_color = if is_selected { sel_ink } else { ic_color };
            ui.icon(
                ic,
                base_x + chevron_w + 2.0 * scale_factor,
                icon_y,
                icon_size,
                ic_color,
            );
        }

        let name_x = base_x + chevron_w + icon_size + 6.0 * scale_factor;
        let editing = sidebar
            .inline_input
            .as_ref()
            .filter(|_| editing_slot == Some(i));

        if let Some(input) = editing {
            let input_text = input.field.as_str();
            let input_box_w = (right - name_x - 8.0 * scale_factor).max(20.0);
            push_bordered_rect(
                quad_instances,
                [
                    name_x - 4.0 * scale_factor,
                    row_y + 2.0 * scale_factor,
                    input_box_w,
                    row_h - 4.0 * scale_factor,
                ],
                4.0 * scale_factor,
                color(theme.chrome.panel_input),
                accent,
                stroke,
            );
            let mut x_at = |chars: usize| {
                let end = input_text
                    .char_indices()
                    .nth(chars)
                    .map_or(input_text.len(), |(byte, _)| byte);
                name_x + ui.measure(&input_text[..end], tree_font)
            };
            let (sel_start, sel_end) = input.field.selection();
            let caret_x = x_at(input.field.caret());
            if sel_start != sel_end {
                let left = x_at(sel_start);
                let right = x_at(sel_end);
                quad_instances.push(QuadInstance::solid(
                    [
                        left,
                        row_y + 4.0 * scale_factor,
                        right - left,
                        row_h - 8.0 * scale_factor,
                    ],
                    color(theme.selection),
                ));
            }
            ui.draw_in_band(input_text, tree_font, name_x, row_y, row_h, foreground);
            quad_instances.push(QuadInstance::solid(
                [
                    caret_x,
                    row_y + 4.0 * scale_factor,
                    2.0 * stroke,
                    row_h - 8.0 * scale_factor,
                ],
                accent,
            ));
        } else {
            let git_mark = (row.root == 0).then(|| git_mark(sidebar, row.id)).flatten();
            // On the selected row every mark is the row's own ink: a git
            // color chosen for the panel may not read on the accent.
            let text_color = match git_mark {
                _ if is_selected => sel_ink,
                Some(mark) => color(crate::git::colors::mark_color(mark, theme)),
                None => foreground,
            };
            ui.draw_in_band(&row.name, tree_font, name_x, row_y, row_h, text_color);

            if row.title {
                let close_r = [
                    right - 30.0 * scale_factor,
                    row_y,
                    20.0 * scale_factor,
                    row_h,
                ];
                ui.icon_centered(Icon::Close, close_r, 12.0 * scale_factor, muted);
            } else if let Some(letter) = git_mark.and_then(|mark| mark.letter()) {
                let label = letter.to_string();
                let badge_w = ui.measure(&label, HEADER_FONT_PT * scale_factor);
                let mark_x = right - badge_w - 16.0 * scale_factor;
                ui.draw_in_band(
                    &label,
                    HEADER_FONT_PT * scale_factor,
                    mark_x,
                    row_y,
                    row_h,
                    text_color,
                );
            }
        }
    }
    super::clip::clip_quads(quad_instances, row_quads, tree_bounds);
    super::clip::clip_glyphs(ui.glyphs, row_glyphs, tree_bounds);
}

/// Paints the sidebar context menu in the overlay layer so it always sits
/// above the gutter, editor, and status bar even when overhanging the sidebar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_sidebar_context_menu(
    sidebar: &SidebarState,
    scale_factor: f32,
    stroke: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &lux_ui::Theme,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    let Some(menu) = &sidebar.context_menu else {
        return;
    };
    let mut ui = UiPainter::new(
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        glyph_instances,
    );
    let [mx, my, mw, mh] = menu.rect;
    push_elevated_menu(
        quad_instances,
        [mx, my, mw, mh],
        8.0 * scale_factor,
        theme,
        scale_factor,
        stroke,
    );
    let item_h = crate::sidebar::menu::SIDEBAR_MENU_ITEM_HEIGHT * scale_factor;
    let menu_ink = super::panel::label_ink(theme, super::panel::card_fill(theme));
    for (idx, item) in menu.items.iter().enumerate() {
        let item_y = my + 4.0 * scale_factor + idx as f32 * item_h;
        ui.draw_in_band(
            item.label(),
            TREE_FONT_PT * scale_factor,
            mx + 12.0 * scale_factor,
            item_y,
            item_h,
            menu_ink,
        );
    }
}

fn git_mark(
    sidebar: &SidebarState,
    id: lux_ui::file_tree::NodeId,
) -> Option<crate::git::marks::GitMark> {
    let path = sidebar.tree.as_ref()?.node_path(id)?;
    sidebar.git_marks.mark_for(path)
}
