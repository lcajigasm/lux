//! Pressing and dragging in the minimap. A press on the viewport box grabs
//! it where it was pressed; a press elsewhere scrolls so the viewport box
//! centers on the pointer (or centers on the clicked line for short files),
//! then grabs the box there. While the button is held, every pointer move
//! moves the box's top edge with the pointer and scrolls the editor to match.

use crate::app::App;
use crate::minimap::MINIMAP_ROW_HEIGHT;
use crate::minimap::layout::MinimapLayout;

/// Where the minimap is on screen, in physical pixels — the same rectangle
/// `render::minimap` paints.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Geometry {
    pub(crate) left: f32,
    pub(crate) right: f32,
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) row_h: f32,
    #[allow(dead_code)]
    pub(crate) rows: usize,
}

impl Geometry {
    pub(crate) fn height(&self) -> f32 {
        (self.bottom - self.top).max(0.0)
    }

    pub(crate) fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y < self.bottom
    }
}

fn window_width(app: &App) -> f32 {
    if let Some(gpu) = &app.gpu_window {
        return gpu.window.inner_size().width as f32;
    }
    app.sidebar_width() + app.viewport.width + app.minimap_width()
}

pub(crate) fn geometry(app: &App) -> Option<Geometry> {
    let width = app.minimap_width();
    if width <= 0.0 {
        return None;
    }
    if app.ui.split.is_active() {
        // Each group has its own minimap; the focused group's is the one
        // that scrolls the editor.
        let groups = crate::split::groups::rects(app);
        let [x, y, w, h] = groups.get(app.ui.split.active_pane)?.minimap?;
        return group_geometry(app, [x, y, w, h]);
    }
    let window_w = window_width(app);
    let top = app.tab_bar_height();
    // Painted the same way: the minimap ends where the editor does, above
    // the find bar and the dock.
    let bottom = top + app.viewport.height;
    let row_h = MINIMAP_ROW_HEIGHT * app.scale_factor;
    let rows = ((bottom - top) / row_h).floor().max(0.0) as usize;
    (rows > 0).then_some(Geometry {
        left: window_w - width,
        right: window_w,
        top,
        bottom,
        row_h,
        rows,
    })
}

fn group_geometry(app: &App, [x, y, w, h]: [f32; 4]) -> Option<Geometry> {
    let row_h = MINIMAP_ROW_HEIGHT * app.scale_factor;
    let rows = (h / row_h).floor().max(0.0) as usize;
    (rows > 0).then_some(Geometry {
        left: x,
        right: x + w,
        top: y,
        bottom: y + h,
        row_h,
        rows,
    })
}

/// True when `(x, y)` lies inside any visible minimap strip (including
/// inactive split panes).
pub(crate) fn contains(app: &App, x: f32, y: f32) -> bool {
    if app.minimap_width() <= 0.0 {
        return false;
    }
    if app.ui.split.is_active() {
        return crate::split::groups::rects(app).iter().any(|g| {
            g.minimap
                .is_some_and(|r| crate::split::groups::contains(r, x, y))
        });
    }
    geometry(app).is_some_and(|geo| geo.contains(x, y))
}

/// In a split, a press on another group's minimap focuses that group
/// first, so the drag scrolls the file that minimap shows.
fn focus_group_under(app: &mut App, x: f32, y: f32) {
    if !app.ui.split.is_active() {
        return;
    }
    let hit = crate::split::groups::rects(app).iter().position(|g| {
        g.minimap
            .is_some_and(|r| crate::split::groups::contains(r, x, y))
    });
    if let Some(group) = hit
        && group != app.ui.split.active_pane
    {
        app.focus_group(group);
    }
}

fn total_visual(app: &App) -> usize {
    let total = app.buffer.len_lines();
    app.fold_state.total_visual_lines(total).max(1)
}

fn line_height(app: &App) -> f32 {
    app.editor_view.metrics().line_height.max(1.0)
}

pub(crate) fn layout_for(app: &App, geo: &Geometry) -> MinimapLayout {
    let pane_h = geo.height();
    MinimapLayout::compute(
        total_visual(app),
        pane_h,
        geo.row_h,
        line_height(app),
        pane_h,
        app.viewport.scroll_y,
    )
}

/// The viewport box's top edge and height on screen.
pub(crate) fn box_span(app: &App, geo: &Geometry) -> (f32, f32) {
    let layout = layout_for(app, geo);
    (geo.top + layout.box_top, layout.box_h)
}

fn scroll_to(app: &mut App, scroll_y: f32, max_scroll: f32) -> bool {
    let scroll_y = scroll_y.clamp(0.0, max_scroll.max(0.0));
    if (scroll_y - app.viewport.scroll_y).abs() < 0.01 {
        return false;
    }
    app.viewport.scroll_y = scroll_y;
    if app.ui.split.is_active() {
        let active = app.ui.split.active_pane;
        if let Some(pane) = app.ui.split.panes.get_mut(active) {
            pane.viewport.scroll_y = scroll_y;
        }
        if active == 1 {
            app.ui.split.secondary = app.ui.split.panes.get(1).cloned();
        }
    }
    app.scheduler.invalidate_all();
    true
}

/// A left press at `(x, y)`. Returns whether the minimap took it.
pub(crate) fn press(app: &mut App, x: f32, y: f32) -> bool {
    focus_group_under(app, x, y);
    let Some(geo) = geometry(app) else {
        return false;
    };
    if !geo.contains(x, y) {
        return false;
    }
    let layout = layout_for(app, &geo);
    let box_top = geo.top + layout.box_top;
    let inside_box = y >= box_top && y < box_top + layout.box_h;
    if !inside_box {
        let target = layout.scroll_for_click(y - geo.top);
        scroll_to(app, target, layout.max_scroll);
    }
    let (new_box_top, new_box_h) = box_span(app, &geo);
    let grab = if inside_box {
        y - new_box_top
    } else {
        (y - new_box_top).clamp(0.0, new_box_h)
    };
    app.ui.minimap.drag = Some(grab);
    true
}

/// A pointer move. While the box is held, scrolls the editor so the box's
/// top stays where the pointer holds it. Returns whether it scrolled.
pub(crate) fn update(app: &mut App) -> bool {
    let Some(grab) = app.ui.minimap.drag else {
        return false;
    };
    let Some(geo) = geometry(app) else {
        app.ui.minimap.drag = None;
        return false;
    };
    let layout = layout_for(app, &geo);
    let local_box_top = app.mouse.position.y as f32 - grab - geo.top;
    let scroll = layout.scroll_for_box_top(local_box_top);
    let moved = scroll_to(app, scroll, layout.max_scroll);
    if moved && let Some(gpu) = &app.gpu_window {
        gpu.window.request_redraw();
    }
    moved
}

pub(crate) fn release(app: &mut App) {
    app.ui.minimap.drag = None;
}

#[cfg(test)]
#[path = "drag_tests.rs"]
mod tests;
