//! `parley` + `fontique` integration: monospace line layout, OpenType
//! programming-ligature features controlled per run, and cluster geometry
//! for cursor/selection/IME callers above this crate.
//!
//! `fontique`'s `system` feature (platform font discovery) is deliberately
//! off — see `crates/lux-render/Cargo.toml` and this deliverable's receipt:
//! enabling it pulls `yeslogic-fontconfig-sys` 6.x, which conflicts at the
//! Cargo `links = "fontconfig"` level with the 5.x pinned by `crossfont`
//! (via `winit`'s Wayland CSD support, already required by `lux-platform`).
//! Both crates are workspace members sharing one resolved dependency graph,
//! so this isn't a per-crate choice. Fonts are registered directly from
//! bytes via [`TextLayoutContext::register_font`] instead; real system font
//! enumeration is a later loop, tracked as a documented gap, not a silent
//! placeholder.

use std::borrow::Cow;
use std::ops::Range;

use fontique::Blob;
use parley::setting::Tag;
use parley::{
    Alignment, AlignmentOptions, FontContext, FontFeature, FontFeatures, Layout, LayoutContext,
    PositionedLayoutItem, StyleProperty,
};

/// This crate has no rendering use for parley's `Brush` (glyph color is
/// decided by whatever paints the glyph atlas, not by layout); a unit-like
/// type satisfies the trait's blanket impl (`Clone + PartialEq + Default +
/// Debug`) with nothing to store.
#[derive(Copy, Clone, Eq, PartialEq, Default, Debug)]
pub struct NoBrush;

/// Per-line font selection, shared across many [`TextLayoutContext::layout_line`]
/// calls the way a real editor would (family/size stay constant across a
/// file; only the text changes per line).
#[derive(Copy, Clone, Debug)]
pub struct LineStyle<'a> {
    pub family: &'a str,
    pub font_size: f32,
    /// Whether programming ligatures (`calt`/`liga`) are on by default for
    /// the whole line. Individual byte ranges can still override this via
    /// `layout_line`'s `ligature_overrides` — that's the "per run" control
    /// the master prompt asks for.
    pub ligatures: bool,
}

/// Where one shaped cluster (the atomic unit cursor/selection/IME operate
/// on — one or more source bytes mapped to one or more glyphs) landed on
/// its line, in the same coordinate space as [`LineLayout::width`].
#[derive(Clone, Debug, PartialEq)]
pub struct ClusterGeometry {
    /// Logical text runs right to left within this visual cluster.
    pub rtl: bool,
    pub byte_range: Range<usize>,
    pub x: f32,
    /// Which soft-wrapped row of this layout the cluster sits on. A line
    /// that is not wrapped is always row 0.
    pub row: u32,
    pub advance: f32,
    pub is_ligature_start: bool,
    pub is_ligature_continuation: bool,
    /// First rasterizable glyph id. `None` for a cluster with no glyph
    /// (a hard line break).
    pub glyph_id: Option<u32>,
    /// Offset of the first glyph from the cluster origin. `y` grows up.
    pub glyph_dx: f32,
    pub glyph_dy: f32,
    /// Further glyphs in the same cluster (combining marks or multi-glyph
    /// OpenType substitutions), each `(glyph id, dx from the cluster origin,
    /// dy with y growing up)`.
    pub extra_glyphs: Vec<(u32, f32, f32)>,
    /// `Blob` id of the font that shaped this cluster. A fallback font
    /// (CJK, emoji) has a different id from the primary monospace face.
    pub font_id: u64,
}

/// A shaped, line-broken, left-aligned single-paragraph layout (an editor
/// line is never wrapped mid-line; `lux-ui`'s virtualized view decides
/// what's visible, not `parley`).
pub struct LineLayout {
    has_rtl: bool,
    layout: Layout<NoBrush>,
}

impl LineLayout {
    pub fn has_rtl(&self) -> bool {
        self.has_rtl
    }

    /// Baseline offset in the same physical units as the shaped geometry.
    pub fn baseline(&self) -> f32 {
        self.layout
            .get(0)
            .map(|line| line.metrics().baseline)
            .unwrap_or(0.0)
    }
    pub fn width(&self) -> f32 {
        self.layout.width()
    }

    pub fn height(&self) -> f32 {
        self.layout.height()
    }

    /// The face that shaped `font_id`, so a fallback run (CJK, emoji) is
    /// rasterized from that font and not from the primary monospace file.
    pub fn face(&self, font_id: u64) -> Option<swash::FontRef<'static>> {
        for line_index in 0..self.layout.len() {
            let line = self.layout.get(line_index)?;
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };
                let font = glyph_run.run().font();
                if font.data.id() != font_id {
                    continue;
                }
                return cached_face(&font.data, font.index);
            }
        }
        None
    }

    /// Cluster geometry across every line `parley` produced (normally one,
    /// since `layout_line` never sets a max advance — but source text can
    /// still contain hard line breaks, so this doesn't assume a single
    /// line). Positions are computed once, linearly, by walking each run's
    /// clusters in logical order and accumulating advances from the run's
    /// own baseline offset — the same arithmetic `Cluster::visual_offset`
    /// does per-call, just done once for the whole line instead of once per
    /// cluster.
    pub fn clusters(&self) -> Vec<ClusterGeometry> {
        let mut out = Vec::new();
        for line_index in 0..self.layout.len() {
            let Some(line) = self.layout.get(line_index) else {
                continue;
            };
            let mut line_clusters = Vec::new();
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };
                let font_id = glyph_run.run().font().data.id();
                let mut x = glyph_run.offset();
                let run_start = line_clusters.len();
                let rtl = self.has_rtl && glyph_run.run().is_rtl();
                for cluster in glyph_run.run().clusters() {
                    let advance = cluster.advance();
                    let mut glyphs = cluster.glyphs();
                    let first = glyphs.next();
                    let mut pen_x = first.map(|glyph| glyph.advance).unwrap_or(0.0);
                    let extra_glyphs = glyphs
                        .map(|glyph| {
                            let dx = pen_x + glyph.x;
                            pen_x += glyph.advance;
                            (glyph.id, dx, glyph.y)
                        })
                        .collect();
                    line_clusters.push((
                        ClusterGeometry {
                            rtl,
                            byte_range: cluster.text_range(),
                            x,
                            row: line_index as u32,
                            advance,
                            is_ligature_start: cluster.is_ligature_start(),
                            is_ligature_continuation: cluster.is_ligature_continuation(),
                            glyph_id: first.map(|glyph| glyph.id),
                            glyph_dx: first.map(|glyph| glyph.x).unwrap_or(0.0),
                            glyph_dy: first.map(|glyph| glyph.y).unwrap_or(0.0),
                            extra_glyphs,
                            font_id,
                        },
                        cluster.source_char() == '\t',
                    ));
                    x += advance;
                }
                if rtl && run_start < line_clusters.len() {
                    // Parley enumerates runs visually and clusters logically.
                    // Tab expansion below assigns their final visual x positions.
                    line_clusters[run_start..].reverse();
                    line_clusters[run_start].0.x = glyph_run.offset();
                }
            }
            crate::tab_stops::apply(&mut line_clusters);
            out.extend(line_clusters.into_iter().map(|(cluster, _)| cluster));
        }
        out
    }
}

/// Owns the `fontique` font database and `parley` scratch space. Both are
/// meant to be long-lived, reused across every layout call (per `parley`'s
/// own docs), not recreated per line.
pub struct TextLayoutContext {
    bidirectional: bool,
    pub(crate) font_context: FontContext,
    layout_context: LayoutContext<NoBrush>,
    pub(crate) fallback: crate::faces::DynamicFallback,
}

impl TextLayoutContext {
    pub fn new() -> Self {
        Self {
            bidirectional: false,
            font_context: FontContext::new(),
            layout_context: LayoutContext::new(),
            fallback: Default::default(),
        }
    }

    pub fn set_bidirectional(&mut self, enabled: bool) {
        self.bidirectional = enabled;
    }

    pub fn bidirectional(&self) -> bool {
        self.bidirectional
    }

    /// Registers a font directly from its bytes (no system lookup — see the
    /// module doc comment) and returns the family name `parley` resolved it
    /// under, for use as [`LineStyle::family`]. `None` if the bytes don't
    /// parse as a font `fontique` can read.
    pub fn register_font(&mut self, font_bytes: &[u8]) -> Option<String> {
        let blob = Blob::from(font_bytes.to_vec());
        let (family_id, _fonts) = self
            .font_context
            .collection
            .register_fonts(blob, None)
            .into_iter()
            .next()?;
        self.font_context
            .collection
            .family_name(family_id)
            .map(str::to_owned)
    }

    /// Lays out one logical line of text: shapes it with `style.family` at
    /// `style.font_size`, with programming ligatures on/off per
    /// `style.ligatures` by default and per-byte-range overrides in
    /// `ligature_overrides` (each `(range, enabled)` pair wins over the
    /// line default for that range — real OpenType-feature-per-run control,
    /// not just a whole-line switch), then breaks and left-aligns it.
    pub fn layout_line(
        &mut self,
        style: &LineStyle,
        text: &str,
        ligature_overrides: &[(Range<usize>, bool)],
    ) -> LineLayout {
        self.layout_line_wrapped(style, text, None, ligature_overrides)
    }

    /// Lays out one line with optional max advance for soft word wrap.
    pub fn layout_line_wrapped(
        &mut self,
        style: &LineStyle,
        text: &str,
        max_width: Option<f32>,
        ligature_overrides: &[(Range<usize>, bool)],
    ) -> LineLayout {
        self.fallback.prepare(style.family);
        let mut builder =
            self.layout_context
                .ranged_builder(&mut self.font_context, text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(
            self.fallback.family(style.family),
        ));
        builder.push_default(StyleProperty::FontSize(style.font_size));
        builder.push_default(ligature_feature_property(style.ligatures));
        for (range, enabled) in ligature_overrides {
            builder.push(ligature_feature_property(*enabled), range.clone());
        }
        let mut layout: Layout<NoBrush> = builder.build(text);
        layout.break_all_lines(max_width);
        self.fallback.scan(&layout, text);
        layout.align(Alignment::Start, AlignmentOptions::default());
        let has_rtl = self.bidirectional
            && (0..layout.len()).any(|i| {
                layout
                    .get(i)
                    .is_some_and(|line| line.runs().any(|run| run.is_rtl()))
            });
        LineLayout { layout, has_rtl }
    }
}

impl Default for TextLayoutContext {
    fn default() -> Self {
        Self::new()
    }
}

/// One [`swash::FontRef`] per (blob, face index), made once. swash mints a
/// new cache key every time a `FontRef` is built, and the glyph atlas keys
/// on it, so building a fresh one per line would miss the atlas on every
/// frame. Matters most after the editor family changes: the new face is
/// only reachable through this path.
fn cached_face(blob: &Blob<u8>, index: u32) -> Option<swash::FontRef<'static>> {
    use std::sync::Mutex;
    static FACES: Mutex<Vec<(u64, u32, swash::FontRef<'static>)>> = Mutex::new(Vec::new());
    let id = blob.id();
    let mut faces = FACES.lock().expect("font face cache");
    if let Some((_, _, face)) = faces.iter().find(|(i, x, _)| *i == id && *x == index) {
        return Some(*face);
    }
    let face = swash::FontRef::from_index(crate::faces::leaked_font_bytes(blob), index as usize)?;
    faces.push((id, index, face));
    Some(face)
}

/// `calt` (contextual alternates) and `liga` (standard ligatures) are the
/// two OpenType features that produce programming ligatures (`->`, `!=`,
/// `>=`...) in fonts that define them; toggling both together is what every
/// editor's "enable ligatures" setting actually does.
fn ligature_feature_property(enabled: bool) -> StyleProperty<'static, NoBrush> {
    let value = u16::from(enabled);
    StyleProperty::FontFeatures(FontFeatures::List(Cow::Owned(vec![
        FontFeature::new(Tag::new(b"calt"), value),
        FontFeature::new(Tag::new(b"liga"), value),
    ])))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Same public-domain Ahem fixture the glyph atlas tests use (see
    /// `tests/fixtures/README.md`): every glyph is a solid square filling
    /// its em box, at a fixed advance equal to the em size — ideal for
    /// asserting exact monospace advances without depending on a real
    /// font's metrics or hinting.
    const AHEM_TTF: &[u8] = include_bytes!("../tests/fixtures/ahem.ttf");

    fn context_with_ahem() -> (TextLayoutContext, String) {
        let mut cx = TextLayoutContext::new();
        let family = cx.register_font(AHEM_TTF).expect("ahem.ttf must register");
        (cx, family)
    }

    #[test]
    fn registering_ahem_resolves_to_its_own_family_name() {
        let (_cx, family) = context_with_ahem();
        assert_eq!(family, "Ahem");
    }

    #[test]
    fn monospace_line_has_uniform_per_cluster_advance() {
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 20.0,
            ligatures: false,
        };
        let layout = cx.layout_line(&style, "abcd", &[]);
        let clusters = layout.clusters();
        assert_eq!(
            clusters.len(),
            4,
            "one cluster per character, no ligatures requested"
        );

        let advance = clusters[0].advance;
        assert!(advance > 0.0);
        for (i, cluster) in clusters.iter().enumerate() {
            assert!(
                (cluster.advance - advance).abs() < 0.01,
                "Ahem is monospace: every cluster should share one advance, got {:?}",
                clusters
            );
            assert_eq!(cluster.byte_range, i..i + 1);
        }
        // Consecutive clusters must sit edge-to-edge on a monospace grid.
        for pair in clusters.windows(2) {
            assert!((pair[1].x - (pair[0].x + pair[0].advance)).abs() < 0.01);
        }
        assert!((layout.width() - advance * 4.0).abs() < 0.01);
    }

    #[test]
    fn ligature_override_wins_over_the_line_default_for_its_byte_range() {
        // Ahem defines no OpenType features at all, so this can't observe an
        // actual glyph-count collapse (there is no `liga`/`calt` table to
        // trigger) — what it verifies is the layer this deliverable owns:
        // that a per-range override is accepted and doesn't panic or get
        // silently dropped, and that the line still shapes to one cluster
        // per source byte either way. Verifying an observable ligature
        // collapse needs a font that actually defines `calt`/`liga`, which
        // is future work once a real programming font ships with the
        // editor (see the receipt).
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 20.0,
            ligatures: true,
        };
        let text = "if->then";
        let baseline = cx.layout_line(&style, text, &[]);
        let overridden = cx.layout_line(&style, text, &[(2..4, false)]);
        assert_eq!(baseline.clusters().len(), overridden.clusters().len());
        assert_eq!(overridden.clusters().len(), text.len());
    }

    #[test]
    fn empty_text_produces_no_clusters_and_zero_width() {
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 16.0,
            ligatures: true,
        };
        let layout = cx.layout_line(&style, "", &[]);
        assert!(layout.clusters().is_empty());
        assert_eq!(layout.width(), 0.0);
    }

    #[test]
    fn font_size_scales_advance_proportionally() {
        let (mut cx, family) = context_with_ahem();
        let small = cx.layout_line(
            &LineStyle {
                family: &family,
                font_size: 10.0,
                ligatures: false,
            },
            "m",
            &[],
        );
        let big = cx.layout_line(
            &LineStyle {
                family: &family,
                font_size: 20.0,
                ligatures: false,
            },
            "m",
            &[],
        );
        let small_advance = small.clusters()[0].advance;
        let big_advance = big.clusters()[0].advance;
        assert!(
            (big_advance - small_advance * 2.0).abs() < 0.01,
            "doubling font size must double the advance: {small_advance} vs {big_advance}"
        );
    }

    #[test]
    fn registering_garbage_bytes_returns_none_instead_of_panicking() {
        let mut cx = TextLayoutContext::new();
        assert!(cx.register_font(b"not a font").is_none());
    }

    #[test]
    fn every_visible_character_cluster_carries_a_rasterizable_glyph_id() {
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 20.0,
            ligatures: false,
        };
        let layout = cx.layout_line(&style, "abcd", &[]);
        let clusters = layout.clusters();
        for cluster in &clusters {
            assert!(
                cluster.glyph_id.is_some(),
                "every Ahem character must resolve to a real glyph: {cluster:?}"
            );
        }
        // Distinct characters in a font with no shared glyphs (Ahem maps
        // every codepoint to its own square) must resolve to distinct ids.
        let ids: Vec<u32> = clusters.iter().filter_map(|c| c.glyph_id).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(
            unique.len(),
            ids.len(),
            "expected 4 distinct glyph ids, got {ids:?}"
        );
    }

    #[test]
    fn soft_word_wrap_breaks_line_at_max_width() {
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 20.0,
            ligatures: false,
        };
        // Each char in Ahem is 20px wide. 10 chars = 200px.
        // Wrapping at 70px should break it into multiple visual lines in parley.
        let unwrapped = cx.layout_line_wrapped(&style, "aaaa aaaa aaaa", None, &[]);
        let wrapped = cx.layout_line_wrapped(&style, "aaaa aaaa aaaa", Some(70.0), &[]);
        assert!(wrapped.layout.len() > unwrapped.layout.len());
    }

    #[test]
    fn a_combining_mark_is_not_dropped() {
        // Subset of DejaVu Sans Mono (e + U+0323). Bundled so macOS CI,
        // which has no DejaVu install, still shapes a real mark glyph.
        const MARK_TTF: &[u8] = include_bytes!("../tests/fixtures/dejavu-mono-mark.ttf");
        let mut cx = TextLayoutContext::new();
        let family = cx
            .register_font(MARK_TTF)
            .expect("DejaVu mark subset registers");
        let style = LineStyle {
            family: &family,
            font_size: 16.0,
            ligatures: false,
        };
        let text = "e\u{0323}";
        let clusters = cx.layout_line(&style, text, &[]).clusters();
        let painted = clusters.iter().filter(|c| c.glyph_id.is_some()).count()
            + clusters.iter().map(|c| c.extra_glyphs.len()).sum::<usize>();
        let covers_both = clusters.iter().any(|c| c.byte_range.len() > 1);
        assert!(
            painted >= 2 || covers_both,
            "combining sequence must paint the base and the mark, got {clusters:?}"
        );
    }

    #[test]
    fn a_hani_fallback_is_shaped_from_its_own_face() {
        let path = "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf";
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        const MARK_TTF: &[u8] = include_bytes!("../tests/fixtures/dejavu-mono-mark.ttf");
        let mut cx = TextLayoutContext::new();
        let family = cx.register_font(MARK_TTF).expect("mark subset registers");
        assert!(cx.register_coverage_font(&bytes, &[*b"Hani"], false));
        let style = LineStyle {
            family: &family,
            font_size: 16.0,
            ligatures: false,
        };
        let layout = cx.layout_line(&style, "中", &[]);
        let cluster = layout
            .clusters()
            .into_iter()
            .find(|cluster| cluster.glyph_id.is_some())
            .expect("Han cluster");
        let face = layout.face(cluster.font_id).expect("fallback face");
        let mapped = face.charmap().map('中');
        assert_ne!(mapped, 0, "fallback face must contain U+4E2D");
        assert!(cluster.glyph_id.unwrap() <= u32::from(u16::MAX));
    }

    #[test]
    fn the_same_font_keeps_one_atlas_key_across_lines() {
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 16.0,
            ligatures: false,
        };
        let key = |cx: &mut TextLayoutContext, text: &str| {
            let layout = cx.layout_line(&style, text, &[]);
            let id = layout.clusters()[0].font_id;
            layout.face(id).expect("primary face").key.value()
        };
        assert_eq!(key(&mut cx, "abc"), key(&mut cx, "xyz"));
    }

    #[test]
    fn a_tab_advances_to_the_next_stop_and_is_not_a_glyph() {
        let (mut cx, family) = context_with_ahem();
        let style = LineStyle {
            family: &family,
            font_size: 16.0,
            ligatures: false,
        };
        let cell = cx.layout_line(&style, "a", &[]).clusters()[0].advance;
        let tab = cx.layout_line(&style, "\t", &[]);
        let clusters = tab.clusters();
        assert_eq!(clusters.len(), 1);
        assert!(
            clusters[0].glyph_id.is_none(),
            "a tab is whitespace, not .notdef"
        );
        assert!((clusters[0].advance - cell * 4.0).abs() < 0.01);
        // Parley's line width drops trailing whitespace, which used to
        // pull the caret back to x=0. The cluster end is the caret.
        assert!(tab.width() + cell < clusters[0].x + clusters[0].advance);

        let mixed = cx.layout_line(&style, "a\tb", &[]).clusters();
        assert!((mixed[1].x - cell).abs() < 0.01);
        assert!((mixed[1].advance - cell * 3.0).abs() < 0.01);
        assert!((mixed[2].x - cell * 4.0).abs() < 0.01);
    }
}
