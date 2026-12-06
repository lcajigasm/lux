//! Vector UI and file-type icons rendered from the bundled Microsoft Codicons
//! font (`assets/codicons/codicon.ttf`, MIT license).
//!
//! Every icon rasterizes directly into the shared GPU `GlyphAtlas` through
//! `swash`, producing crisp, HiDPI-sharp vector glyphs in the same text pass
//! with zero disk I/O and zero extra pipelines.

use std::sync::OnceLock;

use lux_render::{GlyphAtlas, GlyphInstance, GlyphKey, TextRenderingMode};
use swash::FontRef;
use swash::scale::ScaleContext;

use crate::app::ATLAS_SIDE;
use crate::render::paint::{color, faded};

static CODICON_BYTES: &[u8] = include_bytes!("../../assets/codicons/codicon.ttf");

/// Returns the process-lifetime `FontRef` for the bundled Codicons font.
pub(crate) fn codicon_font() -> FontRef<'static> {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    *FONT.get_or_init(|| {
        FontRef::from_index(CODICON_BYTES, 0).expect("bundled codicon.ttf must parse")
    })
}

/// Semantic UI and file-type icons mapped to verified Codicons codepoints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub(crate) enum Icon {
    // Files & folders
    File,
    FileCode,
    FileText,
    FileMedia,
    FileBinary,
    FilePdf,
    FileZip,
    Markdown,
    Json,
    Folder,
    FolderOpened,
    Files,
    Gear,
    Lock,
    Database,
    Globe,
    // Chevrons, arrows, controls
    ChevronRight,
    ChevronDown,
    ChevronUp,
    ArrowUp,
    ArrowDown,
    Close,
    Add,
    Remove,
    Check,
    Pin,
    Pinned,
    // Search & replace
    Search,
    Regex,
    CaseSensitive,
    WholeWord,
    Selection,
    PreserveCase,
    Replace,
    ReplaceAll,
    // Code & symbols
    Symbol,
    SymbolClass,
    SymbolStruct,
    SymbolVariable,
    SymbolProperty,
    SymbolKeyword,
    Snippet,
    Code,
    Edit,
    View,
    Command,
    Sparkle,
    // Git & diagnostics
    GitBranch,
    GitCommit,
    GitMerge,
    SourceControl,
    Error,
    Warning,
    Info,
    Pass,
    Discard,
    // Workspace & settings
    Terminal,
    Tools,
    SettingsGear,
    Sliders,
    Paintcan,
    Keyboard,
    Layout,
    Extensions,
    Play,
    Record,
    CircleFilled,
    Eye,
    SplitHorizontal,
    Book,
}

impl Icon {
    /// Unicode codepoint in `codicon.ttf` (`@vscode/codicons` 0.0.36).
    pub(crate) const fn codepoint(self) -> char {
        match self {
            Self::File => '\u{EA7B}',
            Self::FileCode => '\u{EAE9}',
            Self::FileText => '\u{EA7B}',
            Self::FileMedia => '\u{EAEA}',
            Self::FileBinary => '\u{EAE8}',
            Self::FilePdf => '\u{EAEB}',
            Self::FileZip => '\u{EAEF}',
            Self::Markdown => '\u{EB1D}',
            Self::Json => '\u{EB0F}',
            Self::Folder => '\u{EA83}',
            Self::FolderOpened => '\u{EAF7}',
            Self::Files => '\u{EAF0}',
            Self::Gear => '\u{EAF8}',
            Self::Lock => '\u{EA75}',
            Self::Database => '\u{EACE}',
            Self::Globe => '\u{EB01}',
            Self::ChevronRight => '\u{EAB6}',
            Self::ChevronDown => '\u{EAB4}',
            Self::ChevronUp => '\u{EAB7}',
            Self::ArrowUp => '\u{EAA1}',
            Self::ArrowDown => '\u{EA9A}',
            Self::Close => '\u{EA76}',
            Self::Add => '\u{EA60}',
            Self::Remove => '\u{EB3B}',
            Self::Check => '\u{EAB2}',
            Self::Pin => '\u{EB2B}',
            Self::Pinned => '\u{EBA0}',
            Self::Search => '\u{EA6D}',
            Self::Regex => '\u{EB38}',
            Self::CaseSensitive => '\u{EAB1}',
            Self::WholeWord => '\u{EB7E}',
            Self::Selection => '\u{EB85}',
            Self::PreserveCase => '\u{EB2E}',
            Self::Replace => '\u{EB3D}',
            Self::ReplaceAll => '\u{EB3C}',
            Self::Symbol => '\u{EA8C}',
            Self::SymbolClass => '\u{EB5B}',
            Self::SymbolStruct => '\u{EA91}',
            Self::SymbolVariable => '\u{EA88}',
            Self::SymbolProperty => '\u{EB65}',
            Self::SymbolKeyword => '\u{EB62}',
            Self::Snippet => '\u{EB66}',
            Self::Code => '\u{EAC4}',
            Self::Edit => '\u{EA73}',
            Self::View => '\u{EB56}',
            Self::Command => '\u{EB63}',
            Self::Sparkle => '\u{EC10}',
            Self::GitBranch => '\u{EA68}',
            Self::GitCommit => '\u{EAFC}',
            Self::GitMerge => '\u{EAFE}',
            Self::SourceControl => '\u{EA68}',
            Self::Error => '\u{EA87}',
            Self::Warning => '\u{EA6C}',
            Self::Info => '\u{EA74}',
            Self::Pass => '\u{EBA4}',
            Self::Discard => '\u{EAE2}',
            Self::Terminal => '\u{EA85}',
            Self::Tools => '\u{EB6D}',
            Self::SettingsGear => '\u{EB51}',
            Self::Sliders => '\u{EBEB}',
            Self::Paintcan => '\u{EB2A}',
            Self::Keyboard => '\u{EA65}',
            Self::Layout => '\u{EBEB}',
            Self::Extensions => '\u{EAE6}',
            Self::Play => '\u{EB2C}',
            Self::Record => '\u{EBA7}',
            Self::CircleFilled => '\u{EA71}',
            Self::Eye => '\u{EA70}',
            Self::SplitHorizontal => '\u{EB56}',
            Self::Book => '\u{EAA4}',
        }
    }
}

/// Rasterizes `icon` at `size` physical pixels and centers it inside the box
/// `[x, y, size, size]`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn push_icon_glyph(
    icon: Icon,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    x: f32,
    y: f32,
    size: f32,
    ink: [f32; 4],
    glyphs: &mut Vec<GlyphInstance>,
) {
    let font = codicon_font();
    let glyph_id = font.charmap().map(icon.codepoint());
    if glyph_id == 0 {
        return;
    }
    let key = GlyphKey::new(
        font.key.value(),
        glyph_id,
        size,
        0.0,
        TextRenderingMode::Grayscale,
    );
    let was_cached = atlas.is_cached(&key);
    let Some(entry) = atlas.rasterize(scale_cx, font, key) else {
        return;
    };
    if !was_cached {
        *atlas_dirty = true;
    }
    if entry.width == 0 || entry.height == 0 {
        return;
    }
    let side = ATLAS_SIDE as f32;
    let uv = [
        entry.atlas_x as f32 / side,
        entry.atlas_y as f32 / side,
        (entry.atlas_x + entry.width) as f32 / side,
        (entry.atlas_y + entry.height) as f32 / side,
    ];
    let gx = (x + (size - entry.width as f32) * 0.5).round();
    let gy = (y + (size - entry.height as f32) * 0.5).round();
    glyphs.push(GlyphInstance::new(
        [gx, gy, entry.width as f32, entry.height as f32],
        uv,
        faded(ink),
        entry.kind,
    ));
}

/// Centers `icon` of `icon_size` inside an arbitrary rectangle `[rx, ry, rw, rh]`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn push_icon_centered(
    icon: Icon,
    atlas: &mut GlyphAtlas,
    atlas_dirty: &mut bool,
    scale_cx: &mut ScaleContext,
    rect: [f32; 4],
    icon_size: f32,
    ink: [f32; 4],
    glyphs: &mut Vec<GlyphInstance>,
) {
    let x = rect[0] + (rect[2] - icon_size) * 0.5;
    let y = rect[1] + (rect[3] - icon_size) * 0.5;
    push_icon_glyph(
        icon,
        atlas,
        atlas_dirty,
        scale_cx,
        x,
        y,
        icon_size,
        ink,
        glyphs,
    );
}

/// Maps a filename to a semantic Codicon and a subtle, theme-adapted tint.
pub(crate) fn file_icon(filename: &str, theme: &lux_ui::Theme) -> (Icon, [f32; 4]) {
    let lower = filename.to_ascii_lowercase();
    let is_light = is_light_surface(theme.background);
    let tint = |dark: [f32; 3], light: [f32; 3]| -> [f32; 4] {
        let rgb = if is_light { light } else { dark };
        [rgb[0], rgb[1], rgb[2], 1.0]
    };

    if lower.ends_with(".lock") || lower == "cargo.lock" || lower == "package-lock.json" {
        return (Icon::Lock, color(theme.muted));
    }
    if lower == ".gitignore" || lower == ".gitattributes" || lower == ".gitmodules" {
        return (
            Icon::GitCommit,
            tint([0.93, 0.48, 0.35], [0.76, 0.28, 0.16]),
        );
    }
    if lower.ends_with(".md") || lower.ends_with(".markdown") || lower.ends_with(".mdx") {
        return (Icon::Markdown, tint([0.45, 0.72, 0.96], [0.14, 0.45, 0.78]));
    }
    if lower.ends_with(".json")
        || lower.ends_with(".jsonc")
        || lower.ends_with(".sublime-color-scheme")
    {
        return (Icon::Json, tint([0.93, 0.78, 0.38], [0.68, 0.49, 0.06]));
    }
    if lower.ends_with(".toml")
        || lower.ends_with(".yaml")
        || lower.ends_with(".yml")
        || lower.ends_with(".ini")
        || lower.ends_with(".cfg")
        || lower.ends_with(".conf")
        || lower == ".editorconfig"
    {
        return (Icon::Gear, tint([0.74, 0.72, 0.86], [0.42, 0.40, 0.56]));
    }
    if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".gif")
        || lower.ends_with(".svg")
        || lower.ends_with(".webp")
        || lower.ends_with(".ico")
        || lower.ends_with(".icns")
    {
        return (
            Icon::FileMedia,
            tint([0.78, 0.56, 0.92], [0.54, 0.28, 0.72]),
        );
    }
    if lower.ends_with(".pdf") {
        return (Icon::FilePdf, tint([0.92, 0.42, 0.42], [0.76, 0.18, 0.18]));
    }
    if lower.ends_with(".zip")
        || lower.ends_with(".tar")
        || lower.ends_with(".gz")
        || lower.ends_with(".xz")
    {
        return (Icon::FileZip, tint([0.85, 0.68, 0.42], [0.62, 0.44, 0.14]));
    }
    if lower.ends_with(".sql") || lower.ends_with(".db") || lower.ends_with(".sqlite") {
        return (Icon::Database, tint([0.44, 0.78, 0.86], [0.12, 0.50, 0.62]));
    }
    if lower.ends_with(".sh")
        || lower.ends_with(".bash")
        || lower.ends_with(".zsh")
        || lower.ends_with(".fish")
        || lower.ends_with(".ps1")
    {
        return (Icon::Terminal, tint([0.52, 0.84, 0.52], [0.16, 0.54, 0.22]));
    }
    if lower.ends_with(".html") || lower.ends_with(".htm") || lower.ends_with(".xml") {
        return (Icon::Globe, tint([0.92, 0.54, 0.36], [0.76, 0.32, 0.12]));
    }
    if lower.ends_with(".rs") {
        return (Icon::FileCode, tint([0.92, 0.56, 0.38], [0.74, 0.32, 0.12]));
    }
    if lower.ends_with(".ts") || lower.ends_with(".tsx") {
        return (Icon::FileCode, tint([0.38, 0.68, 0.96], [0.12, 0.44, 0.78]));
    }
    if lower.ends_with(".js") || lower.ends_with(".jsx") || lower.ends_with(".mjs") {
        return (Icon::FileCode, tint([0.94, 0.82, 0.36], [0.66, 0.52, 0.06]));
    }
    if lower.ends_with(".py") {
        return (Icon::FileCode, tint([0.44, 0.76, 0.90], [0.16, 0.48, 0.68]));
    }
    if lower.ends_with(".css") || lower.ends_with(".scss") || lower.ends_with(".less") {
        return (Icon::FileCode, tint([0.64, 0.56, 0.96], [0.40, 0.30, 0.76]));
    }
    if lower.ends_with(".go")
        || lower.ends_with(".c")
        || lower.ends_with(".h")
        || lower.ends_with(".cpp")
        || lower.ends_with(".hpp")
        || lower.ends_with(".java")
        || lower.ends_with(".kt")
        || lower.ends_with(".swift")
        || lower.ends_with(".rb")
        || lower.ends_with(".wgsl")
    {
        return (Icon::FileCode, tint([0.48, 0.80, 0.76], [0.12, 0.52, 0.48]));
    }
    if lower.ends_with(".txt") || lower == "license" || lower == "readme" {
        return (Icon::FileText, color(theme.muted));
    }
    (Icon::File, color(theme.muted))
}

/// Icon for each Settings sidebar category.
pub(crate) fn settings_category_icon(category: &str) -> Icon {
    match category {
        "All" => Icon::SettingsGear,
        "Editor" => Icon::Edit,
        "Appearance" => Icon::Paintcan,
        "Keys" => Icon::Keyboard,
        "Files" => Icon::Files,
        "Git" => Icon::SourceControl,
        "CLI" => Icon::Terminal,
        _ => Icon::Sliders,
    }
}

fn is_light_surface(bg: lux_ui::Color) -> bool {
    (bg.r as u32 + bg.g as u32 + bg.b as u32) > 384
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_maps_to_a_real_codicon_glyph_and_rasterizes() {
        let font = codicon_font();
        let mut atlas = GlyphAtlas::new(ATLAS_SIDE);
        let mut dirty = false;
        let mut scale_cx = ScaleContext::new();
        let all = [
            Icon::File,
            Icon::FileCode,
            Icon::FileText,
            Icon::FileMedia,
            Icon::FileBinary,
            Icon::FilePdf,
            Icon::FileZip,
            Icon::Markdown,
            Icon::Json,
            Icon::Folder,
            Icon::FolderOpened,
            Icon::Files,
            Icon::Gear,
            Icon::Lock,
            Icon::Database,
            Icon::Globe,
            Icon::ChevronRight,
            Icon::ChevronDown,
            Icon::ChevronUp,
            Icon::ArrowUp,
            Icon::ArrowDown,
            Icon::Close,
            Icon::Add,
            Icon::Remove,
            Icon::Check,
            Icon::Pin,
            Icon::Pinned,
            Icon::Search,
            Icon::Regex,
            Icon::CaseSensitive,
            Icon::WholeWord,
            Icon::Selection,
            Icon::PreserveCase,
            Icon::Replace,
            Icon::ReplaceAll,
            Icon::Symbol,
            Icon::SymbolClass,
            Icon::SymbolStruct,
            Icon::SymbolVariable,
            Icon::SymbolProperty,
            Icon::SymbolKeyword,
            Icon::Snippet,
            Icon::Code,
            Icon::Edit,
            Icon::View,
            Icon::Command,
            Icon::Sparkle,
            Icon::GitBranch,
            Icon::GitCommit,
            Icon::GitMerge,
            Icon::SourceControl,
            Icon::Error,
            Icon::Warning,
            Icon::Info,
            Icon::Pass,
            Icon::Discard,
            Icon::Terminal,
            Icon::Tools,
            Icon::SettingsGear,
            Icon::Sliders,
            Icon::Paintcan,
            Icon::Keyboard,
            Icon::Layout,
            Icon::Extensions,
            Icon::Play,
            Icon::Record,
            Icon::CircleFilled,
            Icon::Eye,
            Icon::SplitHorizontal,
            Icon::Book,
        ];
        for icon in all {
            let gid = font.charmap().map(icon.codepoint());
            assert_ne!(gid, 0, "{icon:?} missing from codicon.ttf");
            let mut glyphs = Vec::new();
            push_icon_glyph(
                icon,
                &mut atlas,
                &mut dirty,
                &mut scale_cx,
                0.0,
                0.0,
                16.0,
                [1.0, 1.0, 1.0, 1.0],
                &mut glyphs,
            );
            assert_eq!(glyphs.len(), 1, "{icon:?} failed to rasterize");
        }
        assert!(dirty);
    }
}
