//! Mouse click handling on desktop window chrome (tabs, sidebar, minimap, status bar).

use crate::app::App;
use crate::tab_strip::RowHit;
use lux_platform::{MouseButton, PlatformContext};

pub(crate) fn handle_mouse_click_on_chrome(
    app: &mut App,
    ctx: &dyn PlatformContext,
    button: MouseButton,
) -> bool {
    let mouse_y = app.mouse.position.y as f32;
    let mouse_x = app.mouse.position.x as f32;

    if crate::modal::is_any_modal_open(app) {
        if button == MouseButton::Left {
            crate::modal::handle_modal_click(app, ctx, mouse_x, mouse_y);
        }
        return true;
    }

    if button == MouseButton::Left && crate::plugin::handle_plugin_click(app, mouse_x, mouse_y) {
        return true;
    }

    if app.ui.settings.panel.is_some() {
        if button == MouseButton::Left {
            crate::settings::handle_click(app, ctx, mouse_x, mouse_y);
        }
        return true;
    }

    if let Some(menu) = app
        .ui
        .sidebar
        .as_mut()
        .and_then(|sidebar| sidebar.context_menu.take())
    {
        if button == MouseButton::Left
            && let Some(action) = menu.item_at(mouse_x, mouse_y, app.scale_factor)
        {
            if action == crate::sidebar::menu::SidebarAction::CloseFolder {
                crate::sidebar::folders::close(app, menu.root_index);
            } else {
                crate::sidebar::ops::handle_sidebar_action(
                    app,
                    ctx,
                    action,
                    menu.node_id,
                    menu.root_index,
                );
            }
            app.scheduler.invalidate_all();
            return true;
        }
        app.scheduler.invalidate_all();
        return true;
    }

    if let Some(menu) = app.documents.tab_context_menu.take() {
        if button == MouseButton::Left
            && let Some(item) = menu.item_at(mouse_x, mouse_y, app.scale_factor)
        {
            match item {
                crate::document::tab_ops::TabContextMenuItem::Close => {
                    app.close_tab(ctx, menu.tab_id);
                }
                crate::document::tab_ops::TabContextMenuItem::CloseOthers => {
                    app.close_other_tabs(ctx, menu.tab_id);
                }
                crate::document::tab_ops::TabContextMenuItem::CloseToRight => {
                    app.close_tabs_to_right(ctx, menu.tab_id);
                }
                crate::document::tab_ops::TabContextMenuItem::CloseSaved => {
                    app.close_saved_tabs(ctx);
                }
                crate::document::tab_ops::TabContextMenuItem::TogglePin => {
                    app.toggle_pin_tab(menu.tab_id);
                }
                crate::document::tab_ops::TabContextMenuItem::CopyFilePath => {
                    app.copy_tab_file_path(Some(ctx.clipboard()), menu.tab_id);
                }
                crate::document::tab_ops::TabContextMenuItem::RevealInFinder => {
                    app.reveal_tab_in_finder(menu.tab_id);
                }
            }
            app.scheduler.invalidate_all();
            return true;
        }
        app.scheduler.invalidate_all();
    }

    if let Some((strip, hit)) = crate::tab_strip::hit(app, mouse_x, mouse_y) {
        let group = strip.and_then(|s| s.group);
        if button == MouseButton::Left && hit == RowHit::Overflow {
            crate::tab_strip::list::open_for(app, group);
        } else if button == MouseButton::Left && hit == RowHit::Empty {
            if mouse_y < app.tab_bar_height() {
                crate::title_bar::press_empty(app);
            }
        } else if let (RowHit::Tab(index, on_close), Some(strip)) = (hit, strip)
            && let Some(tab_id) = crate::tab_strip::tab_id(app, &strip, index)
        {
            let pinned = app
                .documents
                .tabs
                .tabs()
                .iter()
                .any(|t| t.id == tab_id && t.pinned);
            match button {
                MouseButton::Left if on_close => {
                    crate::split::tabs::close_in_group(app, ctx, group, tab_id);
                    app.documents.strip.drag = None;
                }
                MouseButton::Left => {
                    let now = std::time::Instant::now();
                    let double_click = app.documents.strip.last_click.is_some_and(|(t, id)| {
                        id == tab_id && now.duration_since(t).as_millis() < 400
                    });
                    app.documents.strip.last_click = if double_click {
                        None
                    } else {
                        Some((now, tab_id))
                    };
                    crate::split::tabs::select(app, group, tab_id);
                    if double_click && crate::goto::preview::is_transient(&app.documents, tab_id) {
                        crate::goto::preview::promote(app);
                    } else if !crate::goto::preview::is_transient(&app.documents, tab_id) {
                        crate::goto::preview::clear_origin(app);
                    }
                    crate::tab_strip::press_tab(app, tab_id, index, mouse_x);
                }
                MouseButton::Middle => {
                    crate::split::tabs::close_in_group(app, ctx, group, tab_id);
                    app.documents.strip.drag = None;
                }
                MouseButton::Right => {
                    crate::modal::dismiss_context_menus(app);
                    let (win_w, win_h) = app.window_extent();
                    let mut menu = crate::document::tab_ops::TabContextMenu::new(
                        tab_id,
                        pinned,
                        mouse_x,
                        mouse_y,
                        app.scale_factor,
                    );
                    menu.clamp_to_window(win_w, win_h);
                    app.documents.tab_context_menu = Some(menu);
                    app.scheduler.invalidate_all();
                }
                _ => {}
            }
        }
        return true;
    }

    if button == MouseButton::Left
        && crate::conflict::handle_conflict_click(app, ctx, mouse_x, mouse_y)
    {
        return true;
    }

    if button == MouseButton::Left && crate::git::handle_git_click(app, mouse_x, mouse_y) {
        return true;
    }

    let sidebar_w = app.sidebar_width();
    if sidebar_w > 0.0 && mouse_x < sidebar_w && mouse_y >= app.tab_bar_height() {
        return crate::sidebar::handle_sidebar_click(app, ctx, mouse_x, mouse_y, button);
    }

    let frame = app.frame_layout();
    if let Some([x, y, w, h]) = frame.search_bar
        && mouse_x >= x
        && mouse_x < x + w
        && mouse_y >= y
        && mouse_y < y + h
    {
        if button == MouseButton::Left {
            crate::search::handle_search_click(app, mouse_x, mouse_y);
        }
        return true;
    }

    let (_, window_h) = app.window_extent();
    let status_bar_top = window_h - app.status_bar_height();

    if button == MouseButton::Left
        && crate::term::input::handle_term_click(app, ctx, mouse_x, mouse_y)
    {
        return true;
    }

    if app.status_bar_height() > 0.0 && mouse_y >= status_bar_top {
        if button == MouseButton::Left {
            handle_status_bar_click(app, mouse_x, mouse_y);
        }
        return true;
    }

    // Gutter click: toggle code fold if clicking fold indicator / line number, or open hunk popup if clicking a changed line
    if button == MouseButton::Left
        && mouse_y >= app.tab_bar_height()
        && mouse_y < app.tab_bar_height() + app.viewport.height
    {
        let digits = app.buffer.len_lines().max(1).to_string().len();
        let gutter_w = app.editor_view.reference_width(&"0".repeat(digits));
        let gutter_end =
            sidebar_w + crate::render::text::gutter_total_width(gutter_w, app.scale_factor);
        if mouse_x >= sidebar_w && mouse_x < gutter_end {
            let line_h = app.editor_view.metrics().line_height.max(1.0);
            let visual_line =
                ((mouse_y - app.tab_bar_height() + app.viewport.scroll_y) / line_h) as usize;
            let total_lines = app.buffer.len_lines();
            let buffer_line = app
                .fold_state
                .visual_to_buffer_line(visual_line, total_lines);

            if app.fold_state.is_line_foldable(buffer_line)
                || app.fold_state.is_line_folded(buffer_line)
            {
                app.toggle_fold_at_line(buffer_line);
                app.scheduler.invalidate_all();
                return true;
            }

            let line_idx = (buffer_line as u32) + 1;
            if let Some(hunk) = app.ui.git.hunks.iter().find(|h| {
                if h.after_len == 0 {
                    h.anchor_line() == line_idx
                } else {
                    line_idx >= h.after_start && line_idx < h.after_start + h.after_len
                }
            }) {
                app.ui.git.active_popup = Some(crate::git::GutterHunkPopup {
                    hunk: *hunk,
                    line_index: line_idx,
                    rect: [0.0; 4],
                    stage_btn: [0.0; 4],
                    revert_btn: [0.0; 4],
                    close_btn: [0.0; 4],
                });
                app.scheduler.invalidate_all();
                return true;
            }
        }
    }

    // Minimap click hit-testing: consume all buttons inside the minimap so
    // right/middle clicks never fall through to the editor behind it.
    if crate::minimap::drag::contains(app, mouse_x, mouse_y) {
        if button == MouseButton::Left {
            crate::minimap::drag::press(app, mouse_x, mouse_y);
        }
        return true;
    }

    if app.ui.split.is_active() && button == MouseButton::Left {
        let primary_rect = crate::split::groups::editor_area(app);
        if let Some(div) = crate::split::hit_test_divider(
            &app.ui.split,
            primary_rect,
            app.scale_factor,
            mouse_x,
            mouse_y,
        ) {
            let now = std::time::Instant::now();
            let is_double_click = if let Some((last_time, last_id, _)) = app.mouse.last_click {
                last_id == usize::MAX && now.duration_since(last_time).as_millis() < 400
            } else {
                false
            };
            app.mouse.last_click = if is_double_click {
                None
            } else {
                Some((now, usize::MAX, 1))
            };
            if is_double_click {
                match div {
                    crate::split::DraggingDivider::Vertical(_) => app.ui.split.ratio = 0.5,
                    crate::split::DraggingDivider::Horizontal(_) => app.ui.split.ratio_y = 0.5,
                }
                app.ui.split.dragging_divider = None;
                app.scheduler.invalidate_all();
            } else {
                app.ui.split.dragging_divider = Some(div);
            }
            return true;
        }
        if let Some(pane_idx) = crate::split::groups::group_at(app, mouse_x, mouse_y) {
            if pane_idx != app.ui.split.active_pane {
                app.focus_group(pane_idx);
            }
            return false;
        }
    }

    false
}

pub(crate) fn handle_status_bar_click(app: &mut App, mouse_x: f32, mouse_y: f32) {
    if app.ui.status_bar.notice.take().is_some() {
        app.scheduler.invalidate_all();
        return;
    }
    let layout = app.ui.status_bar.layout.clone();
    if layout.eol_rect.contains(mouse_x, mouse_y) {
        crate::status_bar::toggle_eol(&mut app.buffer);
        app.scheduler.invalidate_all();
    } else if layout.indent_rect.contains(mouse_x, mouse_y) {
        crate::status_bar::toggle_indent(&mut app.buffer);
        app.scheduler.invalidate_all();
    } else if layout.encoding_rect.contains(mouse_x, mouse_y) {
        crate::status_bar::toggle_encoding(&mut app.buffer);
        app.scheduler.invalidate_all();
    } else if layout.branch_rect.contains(mouse_x, mouse_y) {
        crate::git::request_branch_list(app, false);
        crate::focus::focus_editor(app);
        app.scheduler.invalidate_all();
    } else if layout.cursor_rect.contains(mouse_x, mouse_y) {
        app.open_goto_anything(":");
    } else if layout.language_rect.contains(mouse_x, mouse_y) {
        app.open_language_picker();
    }
}
