//! Render pass for the tab strips: the window's tab row, and in a split
//! one strip per group over that group's column.

use crate::document::Documents;
use crate::render::clip::{clip_glyphs, clip_rect};
use crate::render::icons::{Icon, file_icon, push_icon_centered, push_icon_glyph};
use crate::render::paint::{color, push_glyph};
use crate::render::ui_primitives::{mix_rgb, push_elevated_menu};
use crate::tab_strip::strips::StripPaint;
use lux_render::{GlyphAtlas, GlyphInstance, QuadInstance};
use lux_ui::tabs::Tab;
use lux_ui::{EditorView, Theme};
use swash::FontRef;
use swash::scale::ScaleContext;

/// Tab titles use the UI sans-serif face at 12 pt.
const TAB_FONT_PT: f32 = 12.0;
/// Diameter of the unsaved dot that stands in for a dirty tab's close icon.
const DIRTY_DOT_PT: f32 = 8.0;

/// How one tab is drawn besides its title.
#[derive(Clone, Copy)]
struct Look {
    /// The tab its strip shows.
    active: bool,
    /// The shown tab of the focused strip: its capsule is the stronger one.
    accent: bool,
    dirty: bool,
    /// Goto Anything's transient preview.
    transient: bool,
    /// The pointer is on this tab's close mark.
    close_hovered: bool,
}

/// Everything one tab, the overflow button, or the context menu draws into.
struct Painter<'a> {
    theme: &'a Theme,
    stroke: f32,
    scale_factor: f32,
    top: f32,
    height: f32,
    font_size: f32,
    family: String,
    font: FontRef<'static>,
    editor_view: &'a mut EditorView,
    atlas: &'a mut GlyphAtlas,
    atlas_dirty: &'a mut bool,
    scale_cx: &'a mut ScaleContext,
    quads: &'a mut Vec<QuadInstance>,
    glyphs: &'a mut Vec<GlyphInstance>,
}

impl Painter<'_> {
    fn text(&mut self, text: &str, x: f32, top: f32, band: f32, max_width: f32, ink: [f32; 4]) {
        let style = lux_render::LineStyle {
            family: &self.family,
            font_size: self.font_size,
            ligatures: false,
        };
        let layout = self
            .editor_view
            .text_layout_mut()
            .layout_line(&style, text, &[]);
        let y = top + (band - self.font_size) * 0.5 + layout.baseline();
        for cluster in layout.clusters() {
            if cluster.x > max_width {
                break;
            }
            push_glyph(
                self.atlas,
                self.atlas_dirty,
                self.scale_cx,
                self.font,
                self.font_size,
                &cluster,
                x,
                y,
                ink,
                self.glyphs,
            );
        }
    }

    fn measure(&mut self, text: &str) -> f32 {
        let style = lux_render::LineStyle {
            family: &self.family,
            font_size: self.font_size,
            ligatures: false,
        };
        self.editor_view
            .text_layout_mut()
            .layout_line(&style, text, &[])
            .width()
    }

    fn tab(&mut self, tab: &Tab, x: f32, width: f32, look: Look, close_w: f32) {
        let Look {
            active,
            accent,
            dirty,
            transient,
            close_hovered,
        } = look;
        let stroke = self.stroke;
        let scale = self.scale_factor;
        let (top, height) = (self.top, self.height);
        let theme = self.theme;
        // A tab is a capsule on the bar. On light themes, the focused active
        // tab elevates to a crisp luminous paper capsule with a whisper border
        // (matching macOS segmented controls); on dark themes it lifts gently
        // off the bar with a subtle rim. Inactive tabs are bare titles.
        let bar = color(theme.chrome.tab_bar);
        let light = super::ui_primitives::is_light_theme(theme);
        let fill_rgba = if active {
            if light && accent {
                color(theme.chrome.panel_input)
            } else if light {
                mix_rgb(bar, color(theme.foreground), 0.055)
            } else {
                mix_rgb(
                    bar,
                    color(theme.foreground),
                    if accent { 0.12 } else { 0.06 },
                )
            }
        } else {
            bar
        };
        if active {
            let (pad_x, pad_y) = (2.0 * scale, 5.0 * scale);
            let pill_h = (height - 2.0 * pad_y - stroke).max(1.0);
            let pill_rect = [
                x + pad_x,
                top + pad_y,
                (width - 2.0 * pad_x).max(1.0),
                pill_h,
            ];
            let radius = pill_h * 0.5;
            if accent {
                let b = color(theme.chrome.border);
                let rim = [b[0], b[1], b[2], if light { 0.85 } else { 0.65 }];
                super::ui_primitives::push_bordered_rect(
                    self.quads, pill_rect, radius, fill_rgba, rim, stroke,
                );
            } else {
                self.quads
                    .push(QuadInstance::rounded(pill_rect, fill_rgba, radius));
            }
        }
        let foreground = if active {
            super::panel::label_ink(theme, fill_rgba)
        } else {
            let fg = super::panel::label_ink(theme, fill_rgba);
            let soft = mix_rgb(fg, fill_rgba, 0.22);
            super::panel::readable_ink(soft, fill_rgba)
        };

        // Left slot: file-type icon (or pinned icon when pinned).
        let icon_size = 13.0 * scale;
        let mut cursor_x = x + 12.0 * scale;
        if width > close_w + icon_size + 24.0 * scale {
            let (icon, icon_ink) = if tab.pinned {
                (Icon::Pinned, color(theme.accent))
            } else {
                let (ic, tint) = file_icon(&tab.title, theme);
                let final_tint = if active {
                    tint
                } else {
                    [tint[0], tint[1], tint[2], 0.72]
                };
                (ic, final_tint)
            };
            push_icon_glyph(
                icon,
                self.atlas,
                self.atlas_dirty,
                self.scale_cx,
                cursor_x,
                top + (height - icon_size) * 0.5,
                icon_size,
                icon_ink,
                self.glyphs,
            );
            cursor_x += icon_size + 5.0 * scale;
        }

        let max_title_w = (x + width - close_w - cursor_x - 4.0 * scale).max(0.0);
        let title =
            crate::tab_strip::title::elide(&tab.title, max_title_w, &mut |text| self.measure(text));
        self.text(&title, cursor_x, top, height, max_title_w, foreground);
        if transient {
            let underline = self.measure(&title).min(max_title_w);
            self.dashed_rule(cursor_x, top + height - 6.0 * scale, underline);
        }

        // Right slot: dirty dot or crisp Codicon close button with hover pill.
        let close_box = [x + width - close_w, top, close_w, height];
        let close_center_x = close_box[0] + close_w * 0.5;
        let close_center_y = top + height * 0.5;
        if dirty && !close_hovered {
            let dot = DIRTY_DOT_PT * scale;
            let [r, g, b, a] = foreground;
            self.quads.push(QuadInstance::rounded(
                [
                    close_center_x - dot * 0.5,
                    close_center_y - dot * 0.5,
                    dot,
                    dot,
                ],
                [r, g, b, a * 0.7],
                dot * 0.5,
            ));
        } else {
            if close_hovered {
                let pill = 18.0 * scale;
                let hover_fill = mix_rgb(fill_rgba, foreground, 0.14);
                self.quads.push(QuadInstance::rounded(
                    [
                        close_center_x - pill * 0.5,
                        close_center_y - pill * 0.5,
                        pill,
                        pill,
                    ],
                    hover_fill,
                    pill * 0.5,
                ));
            }
            let close_ink = if close_hovered {
                super::panel::label_ink(theme, fill_rgba)
            } else {
                let [r, g, b, _] = foreground;
                [r, g, b, if active { 0.78 } else { 0.55 }]
            };
            push_icon_centered(
                Icon::Close,
                self.atlas,
                self.atlas_dirty,
                self.scale_cx,
                close_box,
                13.0 * scale,
                close_ink,
                self.glyphs,
            );
        }
    }

    fn dashed_rule(&mut self, x: f32, y: f32, width: f32) {
        let unit = self.stroke.max(1.0);
        let (dash, gap) = (4.0 * unit, 3.0 * unit);
        let ink = color(self.theme.foreground);
        let mut at = 0.0;
        while at < width {
            let w = dash.min(width - at);
            self.quads
                .push(QuadInstance::solid([x + at, y, w, unit], ink));
            at += dash + gap;
        }
    }

    fn overflow_button(&mut self, [x, width]: [f32; 2], open: bool) {
        let scale = self.scale_factor;
        let (top, height) = (self.top, self.height);
        let bar = color(self.theme.chrome.tab_bar);
        self.quads.push(QuadInstance::solid(
            [x, top, width, height - self.stroke],
            bar,
        ));
        if open {
            let side = (height - 10.0 * scale).min(width - 4.0 * scale).max(1.0);
            self.quads.push(QuadInstance::rounded(
                [
                    x + (width - side) * 0.5,
                    top + (height - side) * 0.5,
                    side,
                    side,
                ],
                mix_rgb(bar, color(self.theme.foreground), 0.14),
                side * 0.5,
            ));
        }
        let ink = super::panel::label_ink(self.theme, bar);
        push_icon_centered(
            Icon::ChevronDown,
            self.atlas,
            self.atlas_dirty,
            self.scale_cx,
            [x, top, width, height],
            14.0 * self.scale_factor,
            ink,
            self.glyphs,
        );
    }
}

fn look(documents: &Documents, strip: &StripPaint, tab: &Tab, is_current_dirty: bool) -> Look {
    let active = strip.shown == Some(tab.id);
    let hover = documents.strip.hover;
    Look {
        active,
        accent: active && strip.focused,
        dirty: tab_dirty(
            documents,
            tab,
            documents.active_tab == Some(tab.id),
            is_current_dirty,
        ),
        transient: crate::goto::preview::is_transient(documents, tab.id),
        close_hovered: hover
            .is_some_and(|h| h.tab == tab.id && h.on_close && h.group == strip.strip.group),
    }
}

fn tab_dirty(documents: &Documents, tab: &Tab, active: bool, is_current_dirty: bool) -> bool {
    if active {
        return is_current_dirty;
    }
    documents
        .entries
        .iter()
        .find(|e| e.tab_id == tab.id)
        .is_some_and(|e| e.is_dirty())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_tab_bar(
    documents: &Documents,
    strips: &[StripPaint],
    is_current_dirty: bool,
    scale_factor: f32,
    stroke: f32,
    font: FontRef<'static>,
    editor_view: &mut EditorView,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    theme: &Theme,
    quad_instances: &mut Vec<QuadInstance>,
    glyph_instances: &mut Vec<GlyphInstance>,
) {
    let (font, family) = crate::font::ui_font(font, editor_view.family());
    let mut painter = Painter {
        theme,
        stroke,
        scale_factor,
        top: 0.0,
        height: 0.0,
        font_size: TAB_FONT_PT * scale_factor,
        family,
        font,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        quads: quad_instances,
        glyphs: glyph_instances,
    };
    for strip in strips {
        paint_strip(&mut painter, documents, strip, is_current_dirty);
    }
}

/// Paints the tab context menu into the overlay pass so it always sits above
/// the sidebar, gutter, and editor content.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_tab_context_menu(
    documents: &Documents,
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
    let Some(menu) = &documents.tab_context_menu else {
        return;
    };
    let (font, family) = crate::font::ui_font(font, editor_view.family());
    let mut painter = Painter {
        top: 0.0,
        height: 0.0,
        scale_factor,
        stroke,
        font_size: TAB_FONT_PT * scale_factor,
        family,
        font,
        theme,
        editor_view,
        atlas,
        atlas_dirty,
        scale_cx,
        quads: quad_instances,
        glyphs: glyph_instances,
    };
    let [mx, my, mw, mh] = menu.rect;
    push_elevated_menu(
        painter.quads,
        [mx, my, mw, mh],
        8.0 * scale_factor,
        theme,
        scale_factor,
        stroke,
    );
    let item_h = crate::document::tab_ops::TAB_MENU_ITEM_HEIGHT * scale_factor;
    let foreground = super::panel::label_ink(theme, super::panel::card_fill(theme));
    for (idx, item) in menu.items.iter().enumerate() {
        let item_y = my + 4.0 * scale_factor + idx as f32 * item_h;
        let label = item.label(menu.is_pinned);
        painter.text(
            label,
            mx + 12.0 * scale_factor,
            item_y,
            item_h,
            mw - 24.0 * scale_factor,
            foreground,
        );
    }
}

fn paint_strip(painter: &mut Painter, documents: &Documents, view: &StripPaint, dirty: bool) {
    let strip = view.strip;
    let layout = strip.layout;
    let stroke = painter.stroke;
    painter.top = strip.top;
    painter.height = strip.height;
    if strip.top > 0.0 {
        let [x, y, w, h] = [layout.left, strip.top, strip.width, strip.height];
        painter.quads.push(QuadInstance::solid(
            [x, y, w, h],
            color(painter.theme.chrome.tab_bar),
        ));
        painter.quads.push(QuadInstance::solid(
            [x, y + h - stroke, w, stroke],
            color(painter.theme.chrome.border),
        ));
    }
    let close_w = crate::app::TAB_CLOSE_BTN_WIDTH * painter.scale_factor;
    let tab_width = layout.tab_width;
    let origin = layout.left - view.scroll;
    let strip_right = layout.right();
    let drag = documents.strip.drag.filter(|d| d.moving);
    let (quads_from, glyphs_from) = (painter.quads.len(), painter.glyphs.len());
    let tab = |id| documents.tabs.get(id);
    let width = tab_width.max(1.0);
    let first = (view.scroll / width).floor().max(0.0) as usize;
    let last = (((view.scroll + layout.visible_width) / width).ceil() as usize).min(view.ids.len());

    for (i, id) in view.ids.iter().enumerate().take(last).skip(first) {
        let tab_x = origin + i as f32 * tab_width;
        let lifted = drag.is_some_and(|d| d.id == *id && d.group == strip.group);
        if lifted || tab_x + tab_width <= layout.left || tab_x >= strip_right {
            continue;
        }
        if let Some(tab) = tab(*id) {
            let look = look(documents, view, tab, dirty);
            painter.tab(tab, tab_x, tab_width, look, close_w);
        }
    }

    if let (Some(drag), Some(slot)) = (drag, view.drop_slot) {
        let marker_w = 2.0 * stroke.max(1.0);
        let marker_x = (origin + slot as f32 * tab_width - marker_w * 0.5)
            .clamp(layout.left, (strip_right - marker_w).max(layout.left));
        if let Some(tab) = tab(drag.id) {
            let x = (drag.pointer_x - drag.grab_offset)
                .clamp(layout.left, (strip_right - tab_width).max(layout.left));
            let look = look(documents, view, tab, dirty);
            painter.tab(tab, x, tab_width, look, close_w);
        }
        painter.quads.push(QuadInstance::solid(
            [marker_x, strip.top, marker_w, strip.height - stroke],
            color(painter.theme.accent),
        ));
    }
    let bounds = [layout.left, strip.top, layout.visible_width, strip.height];
    clip_quads(painter.quads, quads_from, bounds);
    clip_glyphs(painter.glyphs, glyphs_from, bounds);

    if let Some(button) = layout.button {
        let open = documents
            .strip
            .list
            .as_ref()
            .is_some_and(|list| list.group == strip.group);
        painter.overflow_button(button, open);
    }
}

fn clip_quads(quads: &mut Vec<QuadInstance>, start: usize, bounds: [f32; 4]) {
    let mut index = start;
    while index < quads.len() {
        match clip_rect(quads[index].rect, bounds) {
            Some(rect) => {
                quads[index].rect = rect;
                index += 1;
            }
            None => {
                quads.remove(index);
            }
        }
    }
}

#[cfg(test)]
#[path = "tab_bar_tests.rs"]
mod tests;
