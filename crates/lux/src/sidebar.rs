//! Workspace Folder Open & File Tree Sidebar (G12).
//!
//! Owns the sidebar panel state, directory expansion, file selection,
//! and tab opening logic for project file navigation.

use std::path::{Path, PathBuf};

use lux_platform::PlatformContext;
use lux_ui::file_tree::{FileTree, NodeId, NodeKind, Row};

pub(crate) mod drag;
pub(crate) mod folders;
pub(crate) mod follow;
pub(crate) mod inline;
pub(crate) mod menu;
pub(crate) mod ops;
pub(crate) mod pending;
pub(crate) mod reads;
pub(crate) mod watch;
pub(crate) mod worker;

pub(crate) const DEFAULT_SIDEBAR_WIDTH: f32 = 224.0;
pub(crate) const SIDEBAR_ROW_HEIGHT: f32 = 22.0;
pub(crate) const SIDEBAR_HEADER_HEIGHT: f32 = 26.0;

pub(crate) struct SidebarState {
    pub(crate) tree: Option<FileTree>,
    pub(crate) workspace_root: Option<PathBuf>,
    pub(crate) selected_node: Option<NodeId>,
    pub(crate) scroll_y: f32,
    pub(crate) visible: bool,
    pub(crate) width: f32,
    pub(crate) focused: bool,
    pub(crate) context_menu: Option<menu::SidebarContextMenu>,
    pub(crate) inline_input: Option<inline::InlineInputState>,
    /// Git state of changed files, their parent directories, and ignored paths.
    pub(crate) git_marks: crate::git::marks::TreeMarks,
    /// Row press that becomes a move once the pointer travels, or a click
    /// if it does not.
    pub(crate) drag: Option<drag::TreeDrag>,
    /// Folders opened beside the header folder. Closing one does not
    /// delete it.
    pub(crate) extra: Vec<folders::ExtraFolder>,
    pub(crate) resizing: bool,
    /// Tab whose file the selection was last moved to.
    pub(crate) followed_tab: Option<lux_ui::tabs::TabId>,
    /// Row an extra folder's tree selected by following the active tab,
    /// as (folder index from 1, node). `selected_node` only names header
    /// folder rows; this one shows only while `selected_node` is `None`.
    pub(crate) followed_extra: Option<(usize, NodeId)>,
    /// Last file row click `(time, root_index, node_id)` for double-click promotion.
    pub(crate) last_click: Option<(std::time::Instant, usize, NodeId)>,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            tree: None,
            workspace_root: None,
            selected_node: None,
            scroll_y: 0.0,
            visible: true,
            width: DEFAULT_SIDEBAR_WIDTH,
            focused: false,
            context_menu: None,
            inline_input: None,
            git_marks: Default::default(),
            drag: None,
            extra: Vec::new(),
            resizing: false,
            followed_tab: None,
            followed_extra: None,
            last_click: None,
        }
    }
}

impl SidebarState {
    /// Opens `path` with its first level read on the calling thread.
    /// Tests only: the app opens folders through [`reads::open_root`].
    #[cfg(test)]
    pub(crate) fn open_folder(path: PathBuf) -> Option<Self> {
        let tree = FileTree::open(&path).ok()?;
        Some(Self {
            tree: Some(tree),
            workspace_root: Some(path),
            ..Self::default()
        })
    }

    pub(crate) fn root_name(&self) -> String {
        if let Some(root) = &self.workspace_root {
            root.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| root.display().to_string())
        } else {
            "NO FOLDER".to_string()
        }
    }

    /// Collapses or expands a folder row and selects it. Memory only:
    /// returns the folder to read when its entries were never loaded, for
    /// [`reads::expand_later`].
    #[must_use]
    pub(crate) fn toggle_node(&mut self, id: NodeId) -> Option<PathBuf> {
        let tree = self.tree.as_mut()?;
        self.selected_node = Some(id);
        if tree.node_kind(id) != Some(NodeKind::Directory) {
            return None;
        }
        if tree.is_expanded(id) == Some(true) {
            tree.collapse(id);
            None
        } else if tree.expand_loaded(id) {
            None
        } else {
            tree.unread_dir(id)
        }
    }

    /// [`SidebarState::toggle_node`] that reads an unread folder on the
    /// calling thread. Tests only.
    #[cfg(test)]
    pub(crate) fn toggle_node_now(&mut self, id: NodeId) {
        if let Some(dir) = self.toggle_node(id)
            && let Some(tree) = self.tree.as_mut()
        {
            let listing = lux_ui::file_tree::Listing::read(&dir).unwrap();
            tree.install_listing(&dir, listing);
            tree.expand_loaded(id);
        }
    }

    /// [`SidebarState::add_folder`] that reads the folder on the calling
    /// thread. Tests only.
    #[cfg(test)]
    pub(crate) fn add_folder_now(&mut self, path: PathBuf) -> bool {
        if !self.add_folder(path.clone()) {
            return false;
        }
        let read = lux_ui::file_tree::RootRead::read(path);
        let folder = self.extra.last_mut().expect("just added");
        folder.tree.install_root(read).is_ok()
    }

    pub(crate) fn scroll_by(&mut self, dy: f32, scale: f32, view_height: f32) {
        if self.tree.is_none() {
            return;
        }
        let rows = folders::row_count(self) as f32;
        let header = SIDEBAR_HEADER_HEIGHT * scale;
        let list_view = (view_height - header).max(0.0);
        let content = rows * SIDEBAR_ROW_HEIGHT * scale;
        let max_scroll = (content - list_view).max(0.0);
        self.scroll_y = (self.scroll_y - dy).clamp(0.0, max_scroll);
    }
}

/// Rows the sidebar paints and hit-tests. An expanded root is the header,
/// not a second copy of the folder name, and depths start at the children.
fn present_rows(mut rows: Vec<Row>) -> Vec<Row> {
    let hide_root = rows
        .first()
        .is_some_and(|row| row.depth == 0 && row.kind == NodeKind::Directory && row.expanded);
    if hide_root {
        rows.remove(0);
        for row in &mut rows {
            row.depth = row.depth.saturating_sub(1);
        }
    }
    rows
}

pub(crate) fn listed_rows(tree: &mut FileTree) -> Vec<Row> {
    present_rows(tree.rows().to_vec())
}

/// `depth:name` pairs the probe prints, in paint order.
pub(crate) fn tree_label(sidebar: &SidebarState) -> String {
    let mut parts = Vec::new();
    if let Some(tree) = sidebar.tree.as_ref() {
        for row in present_rows(tree.preview_rows()) {
            parts.push(format!("{}:{}", row.depth, row.name));
        }
    }
    for folder in &sidebar.extra {
        parts.push(format!("0:{}", folders::folder_name(&folder.path)));
        for row in present_rows(folder.tree.preview_rows()) {
            parts.push(format!("{}:{}", row.depth + 1, row.name));
        }
    }
    parts.join(",")
}

pub(crate) fn reveal_open_document(app: &mut crate::app::App) {
    let Some(path) = app.documents.path.clone() else {
        return;
    };
    let scale = app.scale_factor;
    let view_height = app.viewport.height;
    let Some(sidebar) = app.ui.sidebar.as_mut() else {
        return;
    };
    let id = {
        let Some(tree) = sidebar.tree.as_mut() else {
            return;
        };
        tree.reveal_loaded(&path)
    };
    let Some(id) = reads::reveal(app, id) else {
        return;
    };
    let Some(sidebar) = app.ui.sidebar.as_mut() else {
        return;
    };
    sidebar.selected_node = Some(id);
    let rows = {
        let tree = sidebar.tree.as_mut().expect("tree still open");
        listed_rows(tree)
    };
    let Some(index) = rows.iter().position(|row| row.id == id) else {
        return;
    };
    let row_h = SIDEBAR_ROW_HEIGHT * scale;
    let header = SIDEBAR_HEADER_HEIGHT * scale;
    let y = index as f32 * row_h;
    let list_view = (view_height - header).max(row_h);
    if y < sidebar.scroll_y {
        sidebar.scroll_y = y;
    } else if y + row_h > sidebar.scroll_y + list_view {
        sidebar.scroll_y = y + row_h - list_view;
    }
}

pub(crate) fn handle_sidebar_click(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    mouse_x: f32,
    mouse_y: f32,
    button: lux_platform::MouseButton,
) -> bool {
    let sidebar_w = app.sidebar_width();
    if sidebar_w <= 0.0 || mouse_x >= sidebar_w {
        return false;
    }
    app.chrome
        .focus
        .set_focus(lux_ui::focus::FocusTarget::FileTree);
    crate::focus::sync_surface_focus(app, lux_ui::focus::FocusTarget::FileTree);

    // 1. If context menu is open, handle click on it
    if let Some(sidebar) = app.ui.sidebar.as_mut()
        && let Some(menu) = sidebar.context_menu.take()
    {
        if button == lux_platform::MouseButton::Left
            && let Some(action) = menu.item_at(mouse_x, mouse_y, app.scale_factor)
        {
            if action == menu::SidebarAction::CloseFolder {
                folders::close(app, menu.root_index);
            } else {
                ops::handle_sidebar_action(app, ctx, action, menu.node_id, menu.root_index);
            }
            app.scheduler.invalidate_all();
            return true;
        }
        app.scheduler.invalidate_all();
        return true;
    }

    match drag::hit(app, mouse_x, mouse_y) {
        drag::Hit::Outside => false,
        drag::Hit::Close { index } => {
            folders::close(app, index);
            true
        }
        drag::Hit::Header => {
            if button == lux_platform::MouseButton::Right
                && let Some(root) = app
                    .ui
                    .sidebar
                    .as_ref()
                    .and_then(|s| s.tree.as_ref().map(|tree| tree.root()))
            {
                crate::modal::dismiss_context_menus(app);
                let (win_w, win_h) = app.window_extent();
                let mut menu = menu::SidebarContextMenu::close_folder(
                    root,
                    0,
                    mouse_x,
                    mouse_y,
                    app.scale_factor,
                );
                menu.clamp_to_window(win_w, win_h);
                if let Some(sidebar) = app.ui.sidebar.as_mut() {
                    sidebar.context_menu = Some(menu);
                }
                app.scheduler.invalidate_all();
            }
            true
        }
        drag::Hit::Empty => true,
        drag::Hit::Row {
            id,
            kind,
            root,
            title,
        } => match button {
            lux_platform::MouseButton::Right => {
                crate::modal::dismiss_context_menus(app);
                let (win_w, win_h) = app.window_extent();
                let mut menu = if title {
                    menu::SidebarContextMenu::close_folder(
                        id,
                        root,
                        mouse_x,
                        mouse_y,
                        app.scale_factor,
                    )
                } else {
                    menu::SidebarContextMenu::new(
                        id,
                        kind == NodeKind::Directory,
                        mouse_x,
                        mouse_y,
                        app.scale_factor,
                    )
                    .in_root(root)
                };
                menu.clamp_to_window(win_w, win_h);
                if let Some(sidebar) = app.ui.sidebar.as_mut() {
                    sidebar.selected_node = Some(id);
                    sidebar.drag = None;
                    sidebar.context_menu = Some(menu);
                }
                app.scheduler.invalidate_all();
                true
            }
            lux_platform::MouseButton::Left if title || root != 0 => {
                folders::activate(app, ctx, root, id, kind);
                true
            }
            lux_platform::MouseButton::Left => {
                if let Some(sidebar) = app.ui.sidebar.as_mut() {
                    sidebar.selected_node = Some(id);
                }
                drag::arm(app, id, mouse_x, mouse_y);
                app.scheduler.invalidate_all();
                true
            }
            _ => true,
        },
    }
}

pub(crate) fn handle_sidebar_key(
    app: &mut crate::app::App,
    ctx: &dyn PlatformContext,
    event: &lux_platform::KeyEvent,
) -> bool {
    if event.state != lux_platform::ElementState::Pressed {
        return false;
    }

    // Dismiss context menu or inline input on Escape
    if event.key == lux_platform::Key::Named(lux_platform::NamedKey::Escape)
        && let Some(sidebar) = app.ui.sidebar.as_mut()
        && (sidebar.context_menu.take().is_some() || sidebar.inline_input.take().is_some())
    {
        app.scheduler.invalidate_all();
        return true;
    }

    if app
        .ui
        .sidebar
        .as_ref()
        .is_some_and(|sidebar| sidebar.inline_input.is_some())
    {
        return inline::handle_key(app, ctx, event);
    }

    if let lux_platform::Key::Character(text) = &event.key
        && text.eq_ignore_ascii_case("n")
        && !app.modifiers.meta
        && !app.modifiers.control
        && !app.modifiers.alt
    {
        let parent = app.ui.sidebar.as_ref().and_then(|sidebar| {
            let tree = sidebar.tree.as_ref()?;
            let selected = sidebar.selected_node;
            let directory = selected.filter(|id| tree.node_kind(*id) == Some(NodeKind::Directory));
            directory
                .or_else(|| selected.and_then(|id| tree.parent(id)))
                .or(Some(tree.root()))
        });
        if let Some(parent) = parent {
            ops::handle_sidebar_action(app, ctx, menu::SidebarAction::NewFile, parent, 0);
            return true;
        }
    }

    let Some(sidebar) = app.ui.sidebar.as_mut() else {
        return false;
    };
    let Some(tree) = sidebar.tree.as_mut() else {
        return false;
    };
    let rows = listed_rows(tree);
    if rows.is_empty() {
        return false;
    }
    let current_idx = sidebar
        .selected_node
        .and_then(|id| rows.iter().position(|r| r.id == id))
        .unwrap_or(0);

    match &event.key {
        lux_platform::Key::Named(lux_platform::NamedKey::F(2)) => {
            if let Some(node_id) = sidebar.selected_node {
                ops::handle_sidebar_action(app, ctx, menu::SidebarAction::Rename, node_id, 0);
                app.scheduler.invalidate_all();
                return true;
            }
        }
        lux_platform::Key::Named(lux_platform::NamedKey::Delete) => {
            if let Some(node_id) = sidebar.selected_node {
                ops::delete_sidebar_node(app, ctx, 0, node_id);
                return true;
            }
        }
        lux_platform::Key::Named(lux_platform::NamedKey::ArrowDown) => {
            let next = if sidebar.selected_node.is_none() {
                0
            } else {
                (current_idx + 1).min(rows.len() - 1)
            };
            sidebar.selected_node = Some(rows[next].id);
            let scale = app.scale_factor;
            let row_h = SIDEBAR_ROW_HEIGHT * scale;
            let header = SIDEBAR_HEADER_HEIGHT * scale;
            let view_h =
                (app.window_extent().1 - app.tab_bar_height() - app.status_bar_height()).max(row_h);
            let list_view = (view_h - header).max(row_h);
            let y = next as f32 * row_h;
            if let Some(sidebar) = app.ui.sidebar.as_mut()
                && y + row_h > sidebar.scroll_y + list_view
            {
                sidebar.scroll_y = y + row_h - list_view;
            }
            app.scheduler.invalidate_all();
            return true;
        }
        lux_platform::Key::Named(lux_platform::NamedKey::ArrowUp) => {
            let prev = if sidebar.selected_node.is_none() {
                0
            } else {
                current_idx.saturating_sub(1)
            };
            sidebar.selected_node = Some(rows[prev].id);
            let y = prev as f32 * SIDEBAR_ROW_HEIGHT * app.scale_factor;
            if y < sidebar.scroll_y {
                sidebar.scroll_y = y;
            }
            app.scheduler.invalidate_all();
            return true;
        }
        lux_platform::Key::Named(lux_platform::NamedKey::Enter) => {
            let row = &rows[current_idx];
            match row.kind {
                NodeKind::Directory => {
                    if let Some(dir) = sidebar.toggle_node(row.id) {
                        reads::expand_later(app, dir);
                    }
                    app.scheduler.invalidate_all();
                }
                NodeKind::File => {
                    if let Some(file_path) = tree.node_path(row.id).map(Path::to_path_buf)
                        && !crate::goto::preview::promote_if_path(app, &file_path)
                    {
                        crate::goto::preview::clear_origin(app);
                        app.request_document(ctx, crate::document::Request::Open(Some(file_path)));
                    }
                }
            }
            return true;
        }
        lux_platform::Key::Named(lux_platform::NamedKey::ArrowRight) => {
            let row = &rows[current_idx];
            if row.kind == NodeKind::Directory {
                if !row.expanded {
                    if !tree.expand_loaded(row.id)
                        && let Some(dir) = tree.unread_dir(row.id)
                    {
                        reads::expand_later(app, dir);
                    }
                    app.scheduler.invalidate_all();
                }
                return true;
            }
        }
        lux_platform::Key::Named(lux_platform::NamedKey::ArrowLeft) => {
            let row = &rows[current_idx];
            if row.kind == NodeKind::Directory && row.expanded {
                tree.collapse(row.id);
                app.scheduler.invalidate_all();
                return true;
            }
        }
        _ => {}
    }
    false
}

#[cfg(test)]
mod behavior_tests;
#[cfg(test)]
mod ops_tests;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_opens_existing_folder() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sidebar = SidebarState::open_folder(manifest_dir).expect("valid folder opens");
        assert!(sidebar.tree.is_some());
        assert!(sidebar.visible);
        assert_eq!(sidebar.root_name(), "lux");
        assert!(sidebar.selected_node.is_none());
    }

    #[test]
    fn an_expanded_root_is_the_header_not_a_row() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("notes")).unwrap();
        std::fs::write(dir.path().join("notes").join("readme.txt"), "hi").unwrap();
        std::fs::write(dir.path().join("a.txt"), "a").unwrap();
        let mut sidebar = SidebarState::open_folder(dir.path().to_path_buf()).unwrap();
        let tree = sidebar.tree.as_mut().unwrap();
        let names: Vec<_> = listed_rows(tree)
            .iter()
            .map(|row| row.name.clone())
            .collect();
        assert_eq!(names, vec!["notes".to_string(), "a.txt".to_string()]);
        let notes = listed_rows(sidebar.tree.as_mut().unwrap())
            .iter()
            .find(|row| row.name == "notes")
            .unwrap()
            .id;
        sidebar.toggle_node_now(notes);
        let names: Vec<_> = listed_rows(sidebar.tree.as_mut().unwrap())
            .iter()
            .map(|row| row.name.clone())
            .collect();
        assert_eq!(
            names,
            vec![
                "notes".to_string(),
                "readme.txt".to_string(),
                "a.txt".to_string()
            ]
        );
    }

    #[test]
    fn sidebar_defaults_to_visible_and_standard_width() {
        let sidebar = SidebarState::default();
        assert_eq!(sidebar.width, DEFAULT_SIDEBAR_WIDTH);
        assert!(sidebar.visible);
    }

    #[test]
    fn sidebar_context_menu_items_for_dir_and_file() {
        use crate::sidebar::menu::{SidebarAction, SidebarContextMenu};

        let temp_dir = tempfile::tempdir().unwrap();
        let sidebar = SidebarState::open_folder(temp_dir.path().to_path_buf()).unwrap();
        let root = sidebar.tree.as_ref().unwrap().root();

        let dir_menu = SidebarContextMenu::new(root, true, 10.0, 20.0, 1.0);
        assert!(dir_menu.items.contains(&SidebarAction::NewFile));
        assert!(dir_menu.items.contains(&SidebarAction::NewFolder));

        let file_menu = SidebarContextMenu::new(root, false, 10.0, 20.0, 1.0);
        assert!(!file_menu.items.contains(&SidebarAction::NewFile));
        assert!(file_menu.items.contains(&SidebarAction::Rename));
        assert!(file_menu.items.contains(&SidebarAction::Delete));
        assert!(file_menu.items.contains(&SidebarAction::Duplicate));
    }
}
