//! Builds an `accesskit` tree exposing the editor as a real multiline text
//! input: real content, real cursor position, and real selection — Phase 2
//! deliverable 6 (`docs/adr/0005-accessibility-from-phase-2.md`).
//!
//! The tree shape follows `accesskit`'s own text model, the same one
//! `parley`'s own (unused here — see below) `LayoutAccessibility` builds:
//! one `Role::TextRun` child node per line, each carrying its text plus
//! per-character byte lengths/x-positions/advances, and a
//! `Role::MultilineTextInput` root referencing those children plus a
//! `TextSelection` naming which line and character index the primary
//! cursor sits at. This is what lets a screen reader read line-by-line,
//! report caret position, and read back a selection.
//!
//! Deliberately not `parley::layout::accessibility::LayoutAccessibility`:
//! that API needs the underlying `parley::Layout`, which
//! `lux_render::LineLayout` doesn't expose (and adding that export would be
//! a change to `lux-render`, a different, already-closed deliverable, out
//! of this one's scope). This module instead builds the same shape
//! directly from `lux_render::text_layout::ClusterGeometry`, which is
//! already public and already exactly "one entry per smallest selectable
//! unit" — the same definition `accesskit` uses for a "character."
//!
//! Reuses `crate::editor_view::line_index::LineIndex` (bumped from private
//! to `pub(crate)` for this) rather than re-deriving line byte ranges from
//! `Buffer::text()` a second, separately-maintained way.

use accesskit::{
    Action, Node, NodeId, Role, TextDirection, TextPosition, TextSelection, Tree, TreeId,
    TreeUpdate,
};

use lux_core::buffer::Buffer;
use lux_core::multicursor::MultiCursor;
use lux_render::{ClusterGeometry, LineStyle, TextLayoutContext};

use crate::editor_view::line_index::LineIndex;

/// The editor's own node id: the one `Role::MultilineTextInput` control
/// this whole tree exposes. Stable for the process's lifetime — there is
pub const ROOT_ID: NodeId = NodeId(0);
pub const WINDOW_ID: NodeId = NodeId(u64::MAX);
pub const TAB_BAR_ID: NodeId = NodeId(u64::MAX - 1);
pub const STATUS_BAR_ID: NodeId = NodeId(u64::MAX - 2);
pub const ANNOUNCER_ID: NodeId = NodeId(u64::MAX - 3);
pub const FILE_TREE_ID: NodeId = NodeId(u64::MAX - 4);
pub const SEARCH_BAR_ID: NodeId = NodeId(u64::MAX - 5);
pub const TERMINAL_ID: NodeId = NodeId(u64::MAX - 6);
pub const SEARCH_INPUT_ID: NodeId = NodeId(u64::MAX - 7);
pub const SEARCH_MATCHES_ID: NodeId = NodeId(u64::MAX - 8);
pub const STATUS_TEXT_ID: NodeId = NodeId(u64::MAX - 9);
pub const TAB_ITEM_BASE_ID: u64 = u64::MAX - 1000;
pub const TREE_ITEM_BASE_ID: u64 = u64::MAX - 2000;

#[derive(Debug, Clone, Default)]
pub struct AccessibilityContext<'a> {
    pub locale: crate::Locale,
    pub palette_query: Option<String>,
    pub problem: Option<String>,
    pub window_title: &'a str,
    pub tabs: Vec<(&'a str, bool)>,
    pub status_telemetry: Option<String>,
    pub sidebar_items: Option<Vec<(&'a str, bool)>>,
    pub search_query: Option<String>,
    pub search_matches: Option<String>,
    pub terminal_title: Option<String>,
    pub announcement: Option<String>,
    pub focused_target: crate::focus::FocusTarget,
}

fn line_node_id(index: usize) -> NodeId {
    NodeId(index as u64 + 1)
}

fn build_editor_nodes(
    text_layout: &mut TextLayoutContext,
    family: &str,
    font_size: f32,
    buffer: &Buffer,
    cursors: &MultiCursor,
    nodes: &mut Vec<(NodeId, Node)>,
) -> Vec<NodeId> {
    if buffer.len_bytes() > LARGE_TEXT {
        let mut root = Node::new(Role::MultilineTextInput);
        let end = buffer.rope().byte_to_char(LONG_LINE);
        root.set_value(buffer.rope().slice(..end).to_string());
        nodes.push((ROOT_ID, root));
        return Vec::new();
    }
    let text = buffer.text();
    let index = LineIndex::build(&text);
    let line_count = index.len();
    let primary = cursors.primary();

    let mut child_ids = Vec::with_capacity(line_count);
    let mut anchor_position = None;
    let mut focus_position = None;

    for line_idx in 0..line_count {
        let line_start = index.line_byte_range(&text, line_idx).start;
        let line_text = &text[index.line_byte_range(&text, line_idx)];
        let id = line_node_id(line_idx);
        let clusters = if line_text.len() <= LONG_LINE {
            let style = LineStyle {
                family,
                font_size,
                ligatures: false,
            };
            let layout = text_layout.layout_line(&style, line_text, &[]);
            let mut glyphs = layout.clusters();
            if layout.has_rtl() {
                glyphs.sort_by_key(|g| g.byte_range.start);
            }
            Some(glyphs)
        } else {
            None
        };
        let index_for = |byte| match &clusters {
            Some(clusters) => character_index_for_byte(clusters, byte),
            None => character_index_in_line(line_text, byte),
        };

        if primary.anchor.line == line_idx {
            anchor_position = Some(TextPosition {
                node: id,
                character_index: index_for(primary.anchor.byte - line_start),
            });
        }
        if primary.head.line == line_idx {
            focus_position = Some(TextPosition {
                node: id,
                character_index: index_for(primary.head.byte - line_start),
            });
        }

        let mut node = Node::new(Role::TextRun);
        node.set_text_direction(
            if text_layout.bidirectional()
                && crate::direction_for(line_text) == crate::Direction::Rtl
            {
                TextDirection::RightToLeft
            } else {
                TextDirection::LeftToRight
            },
        );
        node.set_value(line_text.to_string());
        if let Some(clusters) = &clusters {
            let (lengths, positions, widths) = cluster_arrays(clusters);
            node.set_character_lengths(lengths);
            node.set_character_positions(positions);
            node.set_character_widths(widths);
        }

        nodes.push((id, node));
        child_ids.push(id);
    }

    let mut root = Node::new(Role::MultilineTextInput);
    root.add_action(Action::SetTextSelection);
    // macOS drops TextRun nodes from the platform tree, so the text area's
    // own value is the string a keystroke probe and VoiceOver can read.
    root.set_value(text);
    root.set_children(child_ids.clone());
    if let (Some(anchor), Some(focus)) = (anchor_position, focus_position) {
        root.set_text_selection(TextSelection { anchor, focus });
    }
    nodes.push((ROOT_ID, root));

    child_ids
}

/// Builds an accessibility tree exposing the multiline text editor.
pub fn build_tree(
    text_layout: &mut TextLayoutContext,
    family: &str,
    font_size: f32,
    buffer: &Buffer,
    cursors: &MultiCursor,
) -> TreeUpdate {
    let mut nodes = Vec::new();
    let _ = build_editor_nodes(text_layout, family, font_size, buffer, cursors, &mut nodes);
    TreeUpdate {
        nodes,
        tree: Some(Tree::new(ROOT_ID)),
        tree_id: TreeId::ROOT,
        focus: ROOT_ID,
    }
}

/// Builds the complete AccessKit node hierarchy covering all application surfaces:
/// tabs, sidebar file tree, editor lines/cursors, search results, terminal, status bar,
/// and live region announcements.
pub fn build_full_window_tree(
    text_layout: &mut TextLayoutContext,
    family: &str,
    font_size: f32,
    buffer: &Buffer,
    cursors: &MultiCursor,
    ctx: &AccessibilityContext,
) -> TreeUpdate {
    let mut nodes = Vec::new();
    let _ = build_editor_nodes(text_layout, family, font_size, buffer, cursors, &mut nodes);

    let mut window = Node::new(Role::Window);
    window.set_label(ctx.window_title);
    window.set_language(if ctx.locale == crate::Locale::Es {
        "es"
    } else {
        "en"
    });
    let mut window_children = Vec::new();

    // 1. Tab Bar
    if !ctx.tabs.is_empty() {
        let mut tab_bar = Node::new(Role::TabList);
        let mut tab_children = Vec::new();
        for (i, &(title, is_active)) in ctx.tabs.iter().enumerate() {
            let tab_id = NodeId(TAB_ITEM_BASE_ID - i as u64);
            let mut tab_node = Node::new(Role::Tab);
            tab_node.set_label(title);
            tab_node.set_selected(is_active);
            nodes.push((tab_id, tab_node));
            tab_children.push(tab_id);
        }
        tab_bar.set_children(tab_children);
        nodes.push((TAB_BAR_ID, tab_bar));
        window_children.push(TAB_BAR_ID);
    }

    // 2. Sidebar File Tree
    if let Some(items) = &ctx.sidebar_items {
        let mut tree_node = Node::new(Role::Tree);
        tree_node.set_label(ctx.locale.t("project.files"));
        let mut tree_children = Vec::new();
        for (i, &(name, is_dir)) in items.iter().enumerate() {
            let item_id = NodeId(TREE_ITEM_BASE_ID - i as u64);
            let mut item_node = Node::new(Role::TreeItem);
            item_node.set_label(name);
            if is_dir {
                item_node.set_expanded(true);
            }
            nodes.push((item_id, item_node));
            tree_children.push(item_id);
        }
        tree_node.set_children(tree_children);
        nodes.push((FILE_TREE_ID, tree_node));
        window_children.push(FILE_TREE_ID);
    }

    // 3. Multiline Editor
    window_children.push(ROOT_ID);

    // 4. In-Buffer Search Bar
    if let Some(query) = &ctx.search_query {
        let mut search_node = Node::new(Role::Search);
        search_node.set_label(ctx.locale.t("search.buffer"));
        let mut search_children = Vec::new();

        let mut input_node = Node::new(Role::TextInput);
        input_node.set_label(ctx.locale.t("search.query"));
        input_node.set_value(query.clone());
        nodes.push((SEARCH_INPUT_ID, input_node));
        search_children.push(SEARCH_INPUT_ID);

        if let Some(matches_text) = &ctx.search_matches {
            let mut match_node = Node::new(Role::Status);
            match_node.set_label(matches_text.clone());
            nodes.push((SEARCH_MATCHES_ID, match_node));
            search_children.push(SEARCH_MATCHES_ID);
        }
        search_node.set_children(search_children);
        nodes.push((SEARCH_BAR_ID, search_node));
        window_children.push(SEARCH_BAR_ID);
    }

    // 5. Terminal Panel
    if let Some(term_title) = &ctx.terminal_title {
        let mut term_node = Node::new(Role::Terminal);
        term_node.set_label(term_title.clone());
        nodes.push((TERMINAL_ID, term_node));
        window_children.push(TERMINAL_ID);
    }

    // 6. Status Bar
    if let Some(status_text) = &ctx.status_telemetry {
        let mut status_node = Node::new(Role::Status);
        status_node.set_label(ctx.locale.t("status.bar"));
        let mut label_node = Node::new(Role::Status);
        label_node.set_label(status_text.clone());
        nodes.push((STATUS_TEXT_ID, label_node));
        status_node.set_children(vec![STATUS_TEXT_ID]);
        nodes.push((STATUS_BAR_ID, status_node));
        window_children.push(STATUS_BAR_ID);
    }

    // 7. Live Announcer
    if let Some(announcement) = &ctx.announcement {
        let mut announcer = Node::new(Role::Status);
        announcer.set_live(accesskit::Live::Polite);
        announcer.set_label(announcement.clone());
        nodes.push((ANNOUNCER_ID, announcer));
        window_children.push(ANNOUNCER_ID);
    }

    const PALETTE_ID: NodeId = NodeId(u64::MAX - 10);
    const PROBLEMS_ID: NodeId = NodeId(u64::MAX - 11);
    if let Some(query) = &ctx.palette_query {
        let mut input = Node::new(Role::TextInput);
        input.set_label(ctx.locale.t("command.palette"));
        input.set_value(query.clone());
        nodes.push((PALETTE_ID, input));
        window_children.push(PALETTE_ID);
    }
    if let Some(message) = &ctx.problem {
        let mut status = Node::new(Role::Status);
        status.set_label(format!("{} {}", ctx.locale.t("lsp.problems"), message));
        nodes.push((PROBLEMS_ID, status));
        window_children.push(PROBLEMS_ID);
    }
    window.set_children(window_children);
    nodes.push((WINDOW_ID, window));

    let focus_node = match ctx.focused_target {
        crate::focus::FocusTarget::CommandPalette if ctx.palette_query.is_some() => PALETTE_ID,
        crate::focus::FocusTarget::Problems if ctx.problem.is_some() => PROBLEMS_ID,
        crate::focus::FocusTarget::Terminal if ctx.terminal_title.is_some() => TERMINAL_ID,
        crate::focus::FocusTarget::FileTree if ctx.sidebar_items.is_some() => FILE_TREE_ID,
        crate::focus::FocusTarget::Search if ctx.search_query.is_some() => SEARCH_INPUT_ID,
        _ => ROOT_ID,
    };

    TreeUpdate {
        nodes,
        tree: Some(Tree::new(WINDOW_ID)),
        tree_id: TreeId::ROOT,
        focus: focus_node,
    }
}

const LONG_LINE: usize = 256;
const LARGE_TEXT: usize = 4_096;

fn cluster_arrays(clusters: &[ClusterGeometry]) -> (Vec<u8>, Vec<f32>, Vec<f32>) {
    let lengths = clusters
        .iter()
        .map(|c| (c.byte_range.end - c.byte_range.start) as u8)
        .collect();
    let positions = clusters.iter().map(|c| c.x).collect();
    let widths = clusters.iter().map(|c| c.advance).collect();
    (lengths, positions, widths)
}

/// Maps a byte offset within one line to an index into that line's cluster
/// list — `accesskit::TextPosition::character_index`'s own definition: an
/// index into `Node::character_lengths`, not a byte offset. Returns
/// `clusters.len()` (one past the last character) for a position at or
/// past the end of the line, matching `TextPosition`'s documented meaning
/// for "the length of that slice."
fn character_index_in_line(line: &str, byte_in_line: usize) -> usize {
    let mut byte = byte_in_line.min(line.len());
    while byte > 0 && !line.is_char_boundary(byte) {
        byte -= 1;
    }
    line[..byte].chars().count()
}

fn character_index_for_byte(clusters: &[ClusterGeometry], byte_in_line: usize) -> usize {
    clusters
        .iter()
        .position(|c| c.byte_range.start == byte_in_line)
        .unwrap_or(clusters.len())
}

#[cfg(test)]
#[path = "accessibility_tests.rs"]
mod tests;
