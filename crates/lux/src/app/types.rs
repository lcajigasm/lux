//! Supporting state structs for the Lux desktop application.

use lux_core::position::Position;
use lux_core::selection::Selection;
use lux_platform::{PlatformWindow, WindowId};
use lux_render::{GlyphAtlas, GpuContext, QuadPipeline, Surface, TextPipeline};
use swash::scale::ScaleContext;

/// Everything that needs a live GPU device/surface/window — created once,
/// in `resumed`, and gone if the app is ever suspended.
pub(crate) struct GpuWindow {
    pub(crate) window: &'static dyn PlatformWindow,
    pub(crate) id: WindowId,
    pub(crate) gpu: GpuContext,
    pub(crate) surface: Surface<'static>,
    pub(crate) quads: QuadPipeline,
    pub(crate) text: TextPipeline,
}

/// A pointer press inside an existing selection. It stays armed until the
/// pointer moves, and only then moves or copies the selection on release.
pub(crate) struct SelectionDrag {
    pub(crate) origin: dpi::PhysicalPosition<f64>,
    pub(crate) copy: bool,
    pub(crate) active: bool,
    pub(crate) selection: Selection,
}

#[derive(Default)]
pub(crate) struct MouseState {
    pub(crate) position: dpi::PhysicalPosition<f64>,
    /// Set once a cursor event has landed inside the view. Until then the
    /// position stays at the origin, which is also the tab strip, so a wheel
    /// event must not be read as "the pointer is on the tabs".
    pub(crate) placed: bool,
    pub(crate) selection_anchor: Option<Position>,
    pub(crate) selection_drag: Option<SelectionDrag>,
    /// Time, line, and how many clicks have landed on that line.
    pub(crate) last_click: Option<(std::time::Instant, usize, u8)>,
    /// The word a double click selected. A drag unions further words onto it.
    pub(crate) word_anchor: Option<Selection>,
    /// The line a triple click selected. A drag unions further lines onto it.
    pub(crate) line_anchor: Option<Selection>,
    pub(crate) context_menu: Option<crate::edit_menu::BufferContextMenu>,
    pub(crate) shape: lux_platform::CursorShape,
    /// The trackpad pinch in progress, if any.
    pub(crate) pinch: Option<crate::pinch::PinchZoom>,
    /// Top-left corner of the pane whose gutter is under the pointer, which
    /// tells stacked panes (2 Rows, Grid) apart. Fold markers on open
    /// regions show only there; it changes on pointer events.
    pub(crate) gutter_hover: Option<[f32; 2]>,
}

pub(crate) struct SyntaxState {
    pub(crate) buffer_id: u64,
    pub(crate) highlighter: lux_syntax::BackgroundHighlighter,
    pub(crate) language: lux_syntax::LanguageId,
    pub(crate) theme: &'static lux_syntax::theme::SyntaxTheme,
    pub(crate) tokens: lux_syntax::TokenMirror,
    pub(crate) fold_ranges: Vec<lux_core::folding::FoldRange>,
    pub(crate) version: usize,
    /// Unique across every `SyntaxState`: assigned when one is stored and
    /// whenever `tokens` is replaced by a parse result, so caches keyed on
    /// token colors (the minimap's strokes) know to refresh.
    pub(crate) generation: u64,
}

impl AtlasState {
    /// A dirty atlas, so the first frame uploads it.
    pub(crate) fn new(atlas: GlyphAtlas) -> Self {
        Self {
            atlas,
            dirty: true,
            scale_cx: ScaleContext::new(),
            fonts: Default::default(),
        }
    }
}

pub(crate) struct AtlasState {
    pub(crate) atlas: GlyphAtlas,
    pub(crate) dirty: bool,
    pub(crate) scale_cx: ScaleContext,
    /// Editor faces loaded so far and the one in use (ADR 0020).
    pub(crate) fonts: crate::font::editor::EditorFonts,
}
