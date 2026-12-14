use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::*;

#[test]
fn load_faces_reads_each_distinct_face_once_and_skips_unresolved_chars() {
    let dir = std::env::temp_dir().join(format!("lux-fallback-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.ttf");
    let b = dir.join("b.ttf");
    let reads = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
    let (pa, pb) = (a.clone(), b.clone());
    let locate = move |ch: char| match ch {
        'x' | 'y' => Some(pa.clone()),
        'z' => Some(pb.clone()),
        _ => None,
    };
    let log = reads.clone();
    let read = move |path: &Path| {
        log.lock().unwrap().push(path.to_path_buf());
        Ok(path.to_string_lossy().as_bytes().to_vec())
    };
    let faces = load_faces(&['x', 'y', 'q', 'z'], &[], &locate, &read);
    let keys: Vec<_> = faces.iter().map(|f| f.key.clone()).collect();
    assert_eq!(keys, vec![a.display().to_string(), b.display().to_string()]);
    assert_eq!(*reads.lock().unwrap(), vec![a.clone(), b.clone()]);

    // A later batch whose face the layout context already holds reads
    // nothing and returns nothing: no second copy of the bytes.
    let again = load_faces(&['y'], &keys, &locate, &read);
    assert!(again.is_empty());
    assert_eq!(reads.lock().unwrap().len(), 2);
}

#[test]
fn nothing_is_requested_before_the_coverage_faces_are_registered() {
    let Some((_, bytes)) = crate::font::load_system_monospace_font() else {
        return;
    };
    let mut layout = lux_render::TextLayoutContext::new();
    let family = layout.register_font(&bytes).expect("editor face");
    let style = lux_render::LineStyle {
        family: &family,
        font_size: 16.0,
        ligatures: false,
    };
    layout.layout_line(&style, "ሰላም", &[]);
    assert!(take_job(&mut layout).is_none());
}

/// Thai, Arabic, Devanagari, Hebrew, Ethiopic and math symbols are
/// outside the fixed coverage list. After
/// one round trip through the worker, every character has a real glyph,
/// and only the worker thread read a font file.
#[cfg(target_os = "macos")]
#[test]
fn scripts_outside_the_coverage_list_get_real_glyphs_from_a_worker() {
    let Some((_, bytes)) = crate::font::load_system_monospace_font() else {
        panic!("macOS has a system monospace face");
    };
    let mut layout = lux_render::TextLayoutContext::new();
    let family = layout.register_font(&bytes).expect("editor face");
    let coverage = std::thread::spawn(crate::font::read_coverage_faces)
        .join()
        .unwrap();
    crate::font::install_coverage_faces(&mut layout, &coverage);
    assert!(layout.has_coverage_fonts());

    let line = "Thai สวัสดีครับ Arabic مرحبا بالعالم Devanagari नमस्ते दुनिया \
        Hebrew שלום Ethiopic ሰላም Math ∮ ⨁ 𝔸 ⟦x⟧";
    let style = lux_render::LineStyle {
        family: &family,
        font_size: 16.0,
        ligatures: false,
    };
    let notdef = |layout: &mut lux_render::TextLayoutContext| -> Vec<String> {
        let shaped = layout.layout_line(&style, line, &[]);
        shaped
            .clusters()
            .into_iter()
            .filter(|c| {
                let text = &line[c.byte_range.clone()];
                !text.trim().is_empty()
                    && (c.glyph_id == Some(0) || c.extra_glyphs.iter().any(|g| g.0 == 0))
            })
            .map(|c| line[c.byte_range].to_owned())
            .collect()
    };

    let before = notdef(&mut layout);
    assert!(
        !before.is_empty(),
        "the editor face alone has no Thai, Arabic or Devanagari"
    );

    let ui_thread = std::thread::current().id();
    let readers = Arc::new(Mutex::new(Vec::new()));
    let job = take_job(&mut layout)
        .expect("missing characters become a job")
        .with_family(&family);
    let log = readers.clone();
    let faces = std::thread::spawn(move || {
        job.run(&|path| {
            log.lock().unwrap().push(std::thread::current().id());
            std::fs::read(path)
        })
    })
    .join()
    .unwrap();
    assert!(!faces.is_empty(), "CoreText names a face for these scripts");
    assert!(!readers.lock().unwrap().is_empty());
    assert!(readers.lock().unwrap().iter().all(|id| *id != ui_thread));

    install(&mut layout, faces);
    let after = notdef(&mut layout);
    assert!(after.is_empty(), "still .notdef after fallback: {after:?}");
    assert!(take_job(&mut layout).is_none());
}

/// P-03: box drawing, CJK (Han/kana/Hangul), and color emoji must shape
/// without `.notdef` and rasterize to non-empty atlas bitmaps at both 1×
/// (14 px) and 2× (28 px), with color emoji packed into the Polychrome
/// plane at the requested size rather than an unscaled strike.
#[cfg(target_os = "macos")]
#[test]
fn box_drawing_cjk_and_emoji_rasterize_cleanly_at_1x_and_2x() {
    use lux_render::{GlyphAtlas, GlyphKey, GlyphKind, LineStyle, TextRenderingMode};
    use swash::scale::ScaleContext;

    let Some((_, bytes)) = crate::font::load_system_monospace_font() else {
        panic!("macOS has a system monospace face");
    };
    let primary = swash::FontRef::from_index(&bytes, 0).expect("primary font");
    let mut layout = lux_render::TextLayoutContext::new();
    let family = layout.register_font(&bytes).expect("editor face");
    let coverage = std::thread::spawn(crate::font::read_coverage_faces)
        .join()
        .unwrap();
    crate::font::install_coverage_faces(&mut layout, &coverage);

    let samples: &[(&str, &str, GlyphKind)] = &[
        (
            "box",
            "┌─┬─┐│├─┼─┤└─┴─┘╔═╦═╗║╠═╬═╣╚═╩═╝",
            GlyphKind::Monochrome,
        ),
        (
            "cjk",
            "日本語テスト漢字ひらがなカタカナ한글",
            GlyphKind::Monochrome,
        ),
        ("emoji", "🚀🔥✅🎉🦀💻☀️❤️", GlyphKind::Polychrome),
    ];

    let mut atlas = GlyphAtlas::new(1024);
    let mut scale_cx = ScaleContext::new();

    for font_size in [14.0f32, 28.0f32] {
        let style = LineStyle {
            family: &family,
            font_size,
            ligatures: false,
        };
        for &(label, text, expected_kind) in samples {
            let shaped = layout.layout_line(&style, text, &[]);
            let mut rasterized = 0usize;
            for cluster in shaped.clusters() {
                let slice = &text[cluster.byte_range.clone()];
                if slice.trim().is_empty() {
                    continue;
                }
                let Some(glyph_id) = cluster.glyph_id else {
                    // Invisible format characters (e.g. U+FE0F variation selector)
                    // produce no glyph to rasterize.
                    continue;
                };
                assert_ne!(
                    glyph_id, 0,
                    "{label} at {font_size}px shaped {slice:?} to .notdef"
                );
                let face = shaped.face(cluster.font_id).unwrap_or(primary);
                let key = GlyphKey::new(
                    face.key.value(),
                    glyph_id as u16,
                    font_size,
                    0.0,
                    TextRenderingMode::Grayscale,
                );
                let entry = atlas
                    .rasterize(&mut scale_cx, face, key)
                    .unwrap_or_else(|| {
                        panic!("{label} {slice:?} at {font_size}px produced no bitmap")
                    });
                assert_eq!(
                    entry.kind, expected_kind,
                    "{label} {slice:?} at {font_size}px landed in {:?}, expected {:?}",
                    entry.kind, expected_kind
                );
                assert!(
                    entry.width > 0 && entry.height > 0,
                    "{label} {slice:?} at {font_size}px has empty bitmap"
                );
                if expected_kind == GlyphKind::Polychrome {
                    let max_h = (font_size * 1.5).ceil() as u32;
                    assert!(
                        entry.height <= max_h,
                        "emoji {slice:?} at {font_size}px height {} exceeds {max_h}",
                        entry.height
                    );
                }
                rasterized += 1;
            }
            assert!(
                rasterized >= 8,
                "{label} at {font_size}px rasterized only {rasterized} clusters"
            );
        }
    }
}
