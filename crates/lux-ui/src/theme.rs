//! Built-in UI themes and polarity-aware macOS chrome derivation (ADR 0025).
//!
//! Lux's flagship theme family (`Lux Dark`, `Lux Light`, `Lux High Contrast`)
//! pairs macOS App Store / Apple Design Award surface craftsmanship (layered
//! chromatic neutrals, light-mode luminous elevated cards on softly recessed
//! backdrops, disciplined single accent) with OKLCH-balanced, APCA/WCAG-checked
//! IDE palettes. Every theme — built-in, bundled, or user-authored — shares one
//! chrome derivation rule (`derived_chrome`).

/// An sRGB color with straight (non-premultiplied) alpha, 8 bits per
/// channel — the layout a `wgpu` texture upload will want once the
/// quad/text render pipeline exists (it doesn't yet; see this
/// deliverable's receipt for what "golden capture" means without one).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 0xFF }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Parses a `#RRGGBB` or `#RRGGBBAA` hex string — the format the v0
    /// identity's own colors are documented in. Returns `None` for
    /// anything else rather than guessing.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        let byte = |s: &str| u8::from_str_radix(s, 16).ok();
        match hex.len() {
            6 => Some(Self::rgb(
                byte(&hex[0..2])?,
                byte(&hex[2..4])?,
                byte(&hex[4..6])?,
            )),
            8 => Some(Self::rgba(
                byte(&hex[0..2])?,
                byte(&hex[2..4])?,
                byte(&hex[4..6])?,
                byte(&hex[6..8])?,
            )),
            _ => None,
        }
    }
}

/// Chrome surfaces (sidebar, tabs, status bar, selectors). One nested
/// struct so [`Theme`] stays a small palette instead of growing a field
/// per rectangle.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChromeColors {
    pub sidebar: Color,
    pub tab_bar: Color,
    pub tab_inactive: Color,
    pub status_bar: Color,
    pub panel: Color,
    pub panel_input: Color,
    pub panel_row: Color,
    pub border: Color,
    pub gutter: Color,
    pub line_highlight: Color,
}

/// `a` moved toward `b` by `permille` thousandths, channel by channel.
pub const fn mix(a: Color, b: Color, permille: u16) -> Color {
    const fn channel(a: u8, b: u8, permille: u16) -> u8 {
        let (a, b, t) = (a as i32, b as i32, permille as i32);
        (a + ((b - a) * t + 500) / 1000) as u8
    }
    Color {
        r: channel(a.r, b.r, permille),
        g: channel(a.g, b.g, permille),
        b: channel(a.b, b.b, permille),
        a: a.a,
    }
}

/// True when `bg` is a light page: dark text goes on it.
pub const fn is_light(bg: Color) -> bool {
    (bg.r as u16 + bg.g as u16 + bg.b as u16) > 384
}

/// Polarity-aware macOS chrome for every theme (ADR 0025).
///
/// The editor page runs edge to edge under the tab strip, status bar, and
/// gutter. Floating surfaces follow native macOS elevation:
/// - **Dark mode**: surfaces lift upward in lightness from the canvas
///   (`panel` -> `sidebar` -> `panel_input` cards -> `panel_row` hover/selection).
/// - **Light mode**: the sidebar and settings backdrop recess softly off the
///   page, while floating cards (`panel_input`) elevate toward luminous crisp
///   paper white, as macOS System Settings, Spotlight, Things 3, and Craft draw.
///
/// A user color scheme may still override individual surface keys; bundled
/// schemes rely solely on this rule.
pub const fn derived_chrome(bg: Color, fg: Color) -> ChromeColors {
    let light = is_light(bg);
    if light {
        let paper = Color::rgb(0xFF, 0xFF, 0xFF);
        ChromeColors {
            sidebar: mix(bg, fg, 42),
            tab_bar: bg,
            tab_inactive: bg,
            status_bar: bg,
            panel: mix(bg, fg, 52),
            panel_input: mix(bg, paper, 850),
            panel_row: mix(bg, fg, 95),
            border: mix(bg, fg, 130),
            gutter: bg,
            line_highlight: mix(bg, fg, 32),
        }
    } else {
        ChromeColors {
            sidebar: mix(bg, fg, 60),
            tab_bar: bg,
            tab_inactive: bg,
            status_bar: bg,
            panel: mix(bg, fg, 40),
            panel_input: mix(bg, fg, 100),
            panel_row: mix(bg, fg, 155),
            border: mix(bg, fg, 120),
            gutter: bg,
            line_highlight: mix(bg, fg, 35),
        }
    }
}

/// Editor palette plus the chrome surfaces painted around it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Human-readable display name of the theme.
    pub name: &'static str,
    /// Editor fill.
    pub background: Color,
    /// Body text color, legible against `background`.
    pub foreground: Color,
    /// Caret, tab underline, and the selected-row stripe.
    pub accent: Color,
    /// Selection highlight.
    pub selection: Color,
    /// De-emphasized text (line numbers, inactive labels).
    pub muted: Color,
    /// Sidebar, tabs, status bar, and selector surfaces.
    pub chrome: ChromeColors,
}

impl Theme {
    /// Flagship dark theme: midnight obsidian slate with Lux warm amber-gold
    /// accent and twilight-sapphire selection (ADR 0025).
    pub const LUX_DARK: Theme = Theme {
        name: "Lux Dark",
        background: Color::rgb(0x14, 0x16, 0x1D),
        foreground: Color::rgb(0xE4, 0xE7, 0xF0),
        accent: Color::rgb(0xE8, 0xAF, 0x48),
        selection: Color::rgb(0x2E, 0x37, 0x4C),
        muted: Color::rgb(0x7C, 0x84, 0x9A),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0x1A, 0x1D, 0x26),
            ..derived_chrome(Color::rgb(0x14, 0x16, 0x1D), Color::rgb(0xE4, 0xE7, 0xF0))
        },
    };

    /// Flagship daylight twin: warm museum alabaster paper, deep charcoal ink,
    /// burnished amber-bronze accent, and macOS sky selection (ADR 0025).
    pub const LUX_LIGHT: Theme = Theme {
        name: "Lux Light",
        background: Color::rgb(0xF7, 0xF6, 0xF2),
        foreground: Color::rgb(0x1D, 0x20, 0x28),
        accent: Color::rgb(0xA4, 0x57, 0x04),
        selection: Color::rgb(0xB8, 0xD0, 0xEC),
        muted: Color::rgb(0x61, 0x67, 0x76),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0xEF, 0xEC, 0xE5),
            ..derived_chrome(Color::rgb(0xF7, 0xF6, 0xF2), Color::rgb(0x1D, 0x20, 0x28))
        },
    };

    /// High-contrast accessibility theme: pure OLED black, crisp white ink,
    /// WCAG AAA token separation, and warm gold focus accent (ADR 0025).
    pub const LUX_DARK_HIGH_CONTRAST: Theme = Theme {
        name: "Lux High Contrast",
        background: Color::rgb(0x00, 0x00, 0x00),
        foreground: Color::rgb(0xFF, 0xFF, 0xFF),
        accent: Color::rgb(0xFF, 0xD2, 0x3F),
        selection: Color::rgb(0x38, 0x32, 0x14),
        muted: Color::rgb(0xB8, 0xC0, 0xCC),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0x14, 0x16, 0x1C),
            ..derived_chrome(Color::rgb(0x00, 0x00, 0x00), Color::rgb(0xFF, 0xFF, 0xFF))
        },
    };

    /// Modernized Monokai: warm obsidian-olive canvas, refined amber-coral
    /// accent, and OKLCH-balanced classic syntax hues (ADR 0025).
    pub const MONOKAI: Theme = Theme {
        name: "Monokai",
        background: Color::rgb(0x22, 0x23, 0x1E),
        foreground: Color::rgb(0xF4, 0xF3, 0xEC),
        accent: Color::rgb(0xE8, 0x9B, 0x4C),
        selection: Color::rgb(0x44, 0x45, 0x3B),
        muted: Color::rgb(0x86, 0x82, 0x70),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0x2A, 0x2B, 0x24),
            ..derived_chrome(Color::rgb(0x22, 0x23, 0x1E), Color::rgb(0xF4, 0xF3, 0xEC))
        },
    };

    /// Modernized Mariana: deep oceanic slate blue, seafoam teal accent, and
    /// calmed punctuation hierarchy (ADR 0025).
    pub const MARIANA: Theme = Theme {
        name: "Mariana",
        background: Color::rgb(0x26, 0x2E, 0x37),
        foreground: Color::rgb(0xDC, 0xE3, 0xEC),
        accent: Color::rgb(0x64, 0xBD, 0xBD),
        selection: Color::rgb(0x3C, 0x4B, 0x5C),
        muted: Color::rgb(0x83, 0x91, 0xA1),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0x2D, 0x36, 0x41),
            ..derived_chrome(Color::rgb(0x26, 0x2E, 0x37), Color::rgb(0xDC, 0xE3, 0xEC))
        },
    };

    /// Modernized Breakers: deep-sea midnight navy, luminous cyan accent, and
    /// anti-halation soft white ink (ADR 0025).
    pub const BREAKERS: Theme = Theme {
        name: "Breakers",
        background: Color::rgb(0x0F, 0x14, 0x1B),
        foreground: Color::rgb(0xEA, 0xF0, 0xF7),
        accent: Color::rgb(0x38, 0xC8, 0xD4),
        selection: Color::rgb(0x22, 0x34, 0x47),
        muted: Color::rgb(0x7A, 0x8D, 0x9E),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0x16, 0x1D, 0x27),
            ..derived_chrome(Color::rgb(0x0F, 0x14, 0x1B), Color::rgb(0xEA, 0xF0, 0xF7))
        },
    };

    /// Modernized Celeste: sunlit coastal paper, macOS cobalt accent, and
    /// WCAG AA+ botanical jewel syntax hues (ADR 0025).
    pub const CELESTE: Theme = Theme {
        name: "Celeste",
        background: Color::rgb(0xF5, 0xF7, 0xFA),
        foreground: Color::rgb(0x1F, 0x24, 0x2B),
        accent: Color::rgb(0x16, 0x68, 0xC4),
        selection: Color::rgb(0xB3, 0xCE, 0xF0),
        muted: Color::rgb(0x5E, 0x69, 0x76),
        chrome: ChromeColors {
            line_highlight: Color::rgb(0xEB, 0xEE, 0xF4),
            ..derived_chrome(Color::rgb(0xF5, 0xF7, 0xFA), Color::rgb(0x1F, 0x24, 0x2B))
        },
    };

    pub const fn lux_dark() -> Self {
        Self::LUX_DARK
    }

    pub const fn lux_light() -> Self {
        Self::LUX_LIGHT
    }

    pub const fn high_contrast() -> Self {
        Self::LUX_DARK_HIGH_CONTRAST
    }

    pub const fn monokai() -> Self {
        Self::MONOKAI
    }

    pub const fn mariana() -> Self {
        Self::MARIANA
    }

    pub const fn breakers() -> Self {
        Self::BREAKERS
    }

    pub const fn celeste() -> Self {
        Self::CELESTE
    }

    /// Looks up a built-in theme by name (case-insensitive, ignoring hyphens and spaces).
    pub fn by_name(name: &str) -> Option<Self> {
        let n = name.trim().to_ascii_lowercase();
        let normalized = n.replace(['-', '_', ' '], "");
        match normalized.as_str() {
            "monokai" => Some(Self::MONOKAI),
            "mariana" => Some(Self::MARIANA),
            "breakers" => Some(Self::BREAKERS),
            "celeste" => Some(Self::CELESTE),
            "luxdark" | "dark" => Some(Self::LUX_DARK),
            "luxlight" | "light" => Some(Self::LUX_LIGHT),
            "luxhighcontrast" | "highcontrast" => Some(Self::LUX_DARK_HIGH_CONTRAST),
            _ => None,
        }
    }
}

/// All built-in themes available in the editor, flagship family first.
pub const ALL_THEMES: &[Theme] = &[
    Theme::LUX_DARK,
    Theme::LUX_LIGHT,
    Theme::LUX_DARK_HIGH_CONTRAST,
    Theme::MONOKAI,
    Theme::MARIANA,
    Theme::BREAKERS,
    Theme::CELESTE,
];

mod contrast;

pub use contrast::{SELECTION_CONTRAST_MIN, composite, contrast_ratio, fit_line_highlight};

/// Side length, in pixels, of each solid color square in [`capture_swatch`].
pub const SWATCH_SIZE: u32 = 8;
const SWATCH_COUNT: u32 = 5;

/// Renders a tiny, fixed-layout strip of solid squares — background,
/// foreground, accent, selection, muted, left to right — as a tightly
/// packed RGBA8 buffer (`wgpu::Queue::write_texture`'s own layout). This is
/// what a "golden capture" of a theme can mean without an actual `wgpu`
/// framebuffer, which doesn't exist yet: a deterministic, real pixel
/// buffer derived only from `theme`'s actual color values, suitable for
/// exact byte comparison in a test — the same "tolerance" a real
/// framebuffer golden test would use is simply zero here, since flat color
/// fills have no antialiasing to tolerate.
pub fn capture_swatch(theme: &Theme) -> Vec<u8> {
    let colors = [
        theme.background,
        theme.foreground,
        theme.accent,
        theme.selection,
        theme.muted,
    ];
    let width = SWATCH_SIZE * SWATCH_COUNT;
    let mut buffer = vec![0u8; (width * SWATCH_SIZE * 4) as usize];
    for y in 0..SWATCH_SIZE {
        for (i, color) in colors.iter().enumerate() {
            for x in 0..SWATCH_SIZE {
                let px = i as u32 * SWATCH_SIZE + x;
                let offset = ((y * width + px) * 4) as usize;
                buffer[offset] = color.r;
                buffer[offset + 1] = color.g;
                buffer[offset + 2] = color.b;
                buffer[offset + 3] = color.a;
            }
        }
    }
    buffer
}

#[cfg(test)]
mod tests;
