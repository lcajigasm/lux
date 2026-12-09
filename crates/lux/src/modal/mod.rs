//! Unified hit-testing, mouse click handling, row activation, and live hover
//! for all floating modal dialogs (ST-FIX-01).

use lux_platform::PlatformContext;

use crate::app::App;

mod palette_goto;
mod pickers;
mod search;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod ui_regression_tests;

pub(crate) fn is_any_modal_open(app: &App) -> bool {
    app.ui.command_palette.is_some()
        || app.ui.goto_anything.is_some()
        || app.ui.git.branch_picker.is_some()
        || app.ui.language_picker.is_some()
        || app.documents.strip.list.is_some()
        || app.ui.theme_picker.is_some()
        || app.ui.snippets.picker.is_some()
        || app.ui.build.picker.is_some()
        || app.ui.project.picker.is_some()
        || app.ui.project_search.is_some()
        || app.ui.dialogs.about.is_some()
}

/// Closes all open context menus (`buffer`, `tab`, `sidebar`).
pub(crate) fn dismiss_context_menus(app: &mut App) -> bool {
    let mut changed = false;
    if app.mouse.context_menu.take().is_some() {
        changed = true;
    }
    if app.documents.tab_context_menu.take().is_some() {
        changed = true;
    }
    if let Some(sidebar) = app.ui.sidebar.as_mut()
        && sidebar.context_menu.take().is_some()
    {
        changed = true;
    }
    changed
}

/// Cleanly closes every open floating modal, picker, and context menu,
/// rolling back any transient live preview (Goto Anything snapshot or
/// Theme Picker preview). Guarantees at most one modal is active at a time.
pub(crate) fn dismiss_all_modals(app: &mut App) -> bool {
    let mut changed = dismiss_context_menus(app);
    if app.ui.command_palette.take().is_some() {
        changed = true;
    }
    if crate::goto::close(app) {
        changed = true;
    }
    if app.ui.git.branch_picker.take().is_some() {
        changed = true;
    }
    if app.ui.language_picker.take().is_some() {
        changed = true;
    }
    if app.documents.strip.list.take().is_some() {
        changed = true;
    }
    if let Some(picker) = app.ui.theme_picker.take() {
        app.set_theme(picker.original_theme_name);
        changed = true;
    }
    if app.ui.snippets.picker.take().is_some() {
        changed = true;
    }
    if app.ui.build.picker.take().is_some() {
        changed = true;
    }
    if app.ui.project.picker.take().is_some() {
        changed = true;
    }
    if app.ui.project_search.take().is_some() {
        changed = true;
    }
    if app.ui.dialogs.about.take().is_some() {
        changed = true;
    }
    if let Some(sidebar) = app.ui.sidebar.as_mut()
        && sidebar.inline_input.take().is_some()
    {
        changed = true;
    }
    changed
}

pub(crate) fn modal_viewport_width(app: &App) -> f32 {
    app.gpu_window
        .as_ref()
        .map(|g| g.window.inner_size().width as f32)
        .unwrap_or(app.viewport.width)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ModalMetrics {
    pub(crate) vp_width: f32,
    pub(crate) vp_height: f32,
    pub(crate) tab_bar_height: f32,
    pub(crate) status_bar: f32,
    pub(crate) scale: f32,
}

impl ModalMetrics {
    pub(crate) fn from_app(app: &App) -> Self {
        // The renderer sizes the card with this same scaled height, which is
        // 0 in distraction-free mode. Hit-testing must not drift from it.
        let status = app.status_bar_height();
        let tab = app.tab_bar_height();
        let height = app
            .gpu_window
            .as_ref()
            .map(|gpu| gpu.window.inner_size().height as f32)
            .unwrap_or_else(|| {
                crate::overlay_list::window_height(app.viewport.height, tab, status)
            });
        Self {
            vp_width: modal_viewport_width(app),
            vp_height: height,
            tab_bar_height: tab,
            status_bar: status,
            scale: app.scale_factor,
        }
    }
}

pub(super) fn list_geometry(m: ModalMetrics, total: usize, selected: usize) -> ModalGeometry {
    list_geometry_rows(m, total, selected, false)
}

/// The card exactly as the renderer lays it out, with one- or two-line
/// rows. Hit-testing must use the row height paint used, or a click lands
/// on a different row than the one under the pointer.
pub(super) fn list_geometry_rows(
    m: ModalMetrics,
    total: usize,
    selected: usize,
    two_line: bool,
) -> ModalGeometry {
    let frame = crate::overlay_list::centered_frame_rows(
        m.vp_width,
        m.vp_height,
        m.tab_bar_height,
        m.status_bar,
        m.scale,
        total,
        selected,
        two_line,
    );
    ModalGeometry {
        left: frame.left,
        top: frame.top,
        width: frame.width,
        total_height: frame.height,
        rows_top: frame.rows_top,
        row_height: frame.row_height,
        visible_count: frame.visible,
        start_idx: frame.origin,
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ModalGeometry {
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) width: f32,
    pub(crate) total_height: f32,
    pub(crate) rows_top: f32,
    pub(crate) row_height: f32,
    pub(crate) visible_count: usize,
    pub(crate) start_idx: usize,
}

impl ModalGeometry {
    pub(crate) fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left
            && x <= self.left + self.width
            && y >= self.top
            && y <= self.top + self.total_height
    }

    pub(crate) fn row_index_at(&self, y: f32) -> Option<usize> {
        let rows_bottom = self.rows_top + (self.visible_count as f32 * self.row_height);
        if y >= self.rows_top && y < rows_bottom && self.visible_count > 0 && self.row_height > 0.0
        {
            Some(self.start_idx + ((y - self.rows_top) / self.row_height) as usize)
        } else {
            None
        }
    }
}

/// Handles left mouse clicks when any modal is open.
///
/// Returns `true` if a modal was open and consumed the event:
/// - Clicking a result row immediately executes/activates that item.
/// - Clicking search input or header fields keeps the modal open and focuses fields if applicable.
/// - Clicking outside the modal dismisses it cleanly (restoring snapshots or original theme).
///
/// In all cases, click-through to background text editors or tabs is prevented.
pub(crate) fn handle_modal_click(
    app: &mut App,
    ctx: &dyn PlatformContext,
    mouse_x: f32,
    mouse_y: f32,
) -> bool {
    if !is_any_modal_open(app) {
        return false;
    }

    crate::about::click_about(app, mouse_x, mouse_y)
        || palette_goto::click_command_palette(app, ctx, mouse_x, mouse_y)
        || palette_goto::click_goto_anything(app, ctx, mouse_x, mouse_y)
        || pickers::click_branch_picker(app, mouse_x, mouse_y)
        || pickers::click_language_picker(app, mouse_x, mouse_y)
        || crate::tab_strip::list::click(app, mouse_x, mouse_y)
        || pickers::click_theme_picker(app, mouse_x, mouse_y)
        || pickers::click_snippet_picker(app, mouse_x, mouse_y)
        || pickers::click_build_picker(app, ctx, mouse_x, mouse_y)
        || pickers::click_project_picker(app, ctx, mouse_x, mouse_y)
        || search::click_project_search(app, ctx, mouse_x, mouse_y)
}

/// Handles mouse movement when any modal is open, updating visual row selection and previews.
pub(crate) fn handle_modal_hover(app: &mut App, mouse_x: f32, mouse_y: f32) -> bool {
    if !is_any_modal_open(app) {
        return false;
    }

    crate::about::hover_about(app, mouse_x, mouse_y)
        || palette_goto::hover_command_palette(app, mouse_x, mouse_y)
        || palette_goto::hover_goto_anything(app, mouse_x, mouse_y)
        || pickers::hover_branch_picker(app, mouse_x, mouse_y)
        || pickers::hover_language_picker(app, mouse_x, mouse_y)
        || crate::tab_strip::list::hover(app, mouse_x, mouse_y)
        || pickers::hover_theme_picker(app, mouse_x, mouse_y)
        || pickers::hover_snippet_picker(app, mouse_x, mouse_y)
        || pickers::hover_build_picker(app, mouse_x, mouse_y)
        || pickers::hover_project_picker(app, mouse_x, mouse_y)
        || search::hover_project_search(app, mouse_x, mouse_y)
}
