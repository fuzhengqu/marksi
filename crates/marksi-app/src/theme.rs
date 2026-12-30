use std::sync::Arc;

use gpui::{hsla, rgba, Hsla, RenderImage, WindowAppearance};
use image::{Frame, RgbaImage};
use marksi_core::settings::{CustomThemePalette, ResolvedTheme, ThemeMode};
use smallvec::smallvec;

// Exact layout dimensions from main:src/styles/tokens.css & app.css.
#[allow(dead_code)]
pub const TITLEBAR_HEIGHT: f32 = 38.0;
pub const STATUSBAR_HEIGHT: f32 = 30.0;
#[allow(dead_code)]
pub const SIDEBAR_WIDTH_DEFAULT: f32 = 270.0;
pub const SIDEBAR_WIDTH_COMPACT: f32 = 242.0;
pub const SIDEBAR_WIDTH_MIN: f32 = 180.0;
pub const SIDEBAR_WIDTH_MAX: f32 = 520.0;
#[allow(dead_code)]
pub const CONTENT_WIDTH_DEFAULT: f32 = 860.0;
pub const CONTENT_WIDTH_MIN: f32 = 680.0;
pub const CONTENT_WIDTH_MAX: f32 = 1100.0;
#[allow(dead_code)]
pub const EDITOR_FONT_SIZE_DEFAULT: f32 = 16.0;
pub const EDITOR_FONT_SIZE_MIN: f32 = 14.0;
pub const EDITOR_FONT_SIZE_MAX: f32 = 22.0;
#[allow(dead_code)]
pub const CODE_FONT_SIZE: f32 = 13.5;

// Exact radii from tokens.css.
pub const RADIUS_SM: f32 = 6.0;
pub const RADIUS_MD: f32 = 10.0;
pub const RADIUS_LG: f32 = 14.0;

// Spacing scale from ui-spec.md (4 / 8 / 12 / 16 / 24 / 32).
#[allow(dead_code)]
pub const SPACE_1: f32 = 4.0;
#[allow(dead_code)]
pub const SPACE_2: f32 = 8.0;
#[allow(dead_code)]
pub const SPACE_3: f32 = 12.0;
#[allow(dead_code)]
pub const SPACE_4: f32 = 16.0;
#[allow(dead_code)]
pub const SPACE_6: f32 = 24.0;
#[allow(dead_code)]
pub const SPACE_8: f32 = 32.0;

// Font families matching tokens.css.
pub const FONT_UI: &str = "Segoe UI";
pub const FONT_EDITOR: &str = "Segoe UI";
pub const FONT_MONO: &str = "Cascadia Code";
pub const FONT_BRAND_SERIF: &str = "Georgia";

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct StudioPalette {
    pub is_dark: bool,
    pub resolved: ResolvedTheme,
    // Surfaces
    pub bg: Hsla,
    pub bg_elevated: Hsla,
    pub sidebar_bg: Hsla,
    pub titlebar_bg: Hsla,
    // Text
    pub fg: Hsla,
    pub fg_muted: Hsla,
    pub fg_faint: Hsla,
    // Borders
    pub border: Hsla,
    pub border_strong: Hsla,
    // Brand & feedback
    pub accent: Hsla,
    pub accent_strong: Hsla,
    pub accent_soft: Hsla,
    pub selection: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    // Interactive & overlay
    pub hover: Hsla,
    pub hover_strong: Hsla,
    pub scrim: Hsla,
    // Search & tables
    pub search_match: Hsla,
    pub search_match_selected: Hsla,
    pub table_stripe: Hsla,
    // Syntax tokens
    pub syntax_code: Hsla,
    pub syntax_keyword: Hsla,
    pub syntax_string: Hsla,
    pub syntax_number: Hsla,
    pub syntax_type: Hsla,
    pub syntax_function: Hsla,
    pub syntax_variable: Hsla,
    // GitHub Alert tokens
    pub alert_note: Hsla,
    pub alert_tip: Hsla,
    pub alert_important: Hsla,
    pub alert_warning: Hsla,
    pub alert_caution: Hsla,
    // Chrome helpers
    pub window_close_hover: Hsla,
    pub brand_mark_fg: Hsla,
    // Compatibility aliases derived from original tokens
    pub code_bg: Hsla,
    pub code_fg: Hsla,
    pub badge_bg: Hsla,
    pub find_hit: Hsla,
    pub find_active: Hsla,
}

impl StudioPalette {
    pub fn resolve_mode(mode: ThemeMode, appearance: WindowAppearance) -> ResolvedTheme {
        let system_dark = matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        mode.resolve(system_dark)
    }

    pub fn is_dark_appearance(resolved: ResolvedTheme) -> bool {
        matches!(resolved, ResolvedTheme::Dark | ResolvedTheme::Contrast)
    }

    /// Mirrors `nextTheme()` in `main:src/lib/theme.ts`:
    /// always switches to the opposite resolved light/dark family and exits System mode.
    pub fn next_theme(mode: ThemeMode, appearance: WindowAppearance) -> ThemeMode {
        let resolved = Self::resolve_mode(mode, appearance);
        if Self::is_dark_appearance(resolved) {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    }

    pub fn from_resolved(resolved: ResolvedTheme, custom: Option<&CustomThemePalette>) -> Self {
        if let Some(c) = custom {
            return Self::from_custom(resolved, c);
        }
        match resolved {
            ResolvedTheme::Light => Self::light(),
            ResolvedTheme::Dark => Self::dark(),
            ResolvedTheme::Sepia => Self::sepia(),
            ResolvedTheme::Contrast => Self::contrast(),
        }
    }

    /// Exact `:root` light palette from `main:src/styles/tokens.css`.
    pub fn light() -> Self {
        let sidebar_bg = hex("#f3f2ef");
        let fg = hex("#26282b");
        let hover = rgba_alpha(35, 38, 41, 0.055);
        let search_match = hex("#f4e6ae");
        let search_match_selected = hex("#e8ce75");
        Self {
            is_dark: false,
            resolved: ResolvedTheme::Light,
            bg: hex("#fbfbfa"),
            bg_elevated: hex("#ffffff"),
            sidebar_bg,
            titlebar_bg: hex("#f7f6f3"),
            fg,
            fg_muted: hex("#6f7378"),
            fg_faint: hex("#9b9fa4"),
            border: hex("#e4e2dd"),
            border_strong: hex("#d5d2cb"),
            accent: hex("#2f6f62"),
            accent_strong: hex("#24594f"),
            accent_soft: hex("#e5f1ee"),
            selection: hex("#cfe7e2"),
            danger: hex("#b8473d"),
            danger_soft: hex("#f7e8e6"),
            hover,
            hover_strong: rgba_alpha(35, 38, 41, 0.09),
            scrim: rgba_alpha(31, 35, 37, 0.24),
            search_match,
            search_match_selected,
            table_stripe: hex("#f8f7f4"),
            syntax_code: hex("#4f6f68"),
            syntax_keyword: hex("#7a4c86"),
            syntax_string: hex("#587a44"),
            syntax_number: hex("#a56436"),
            syntax_type: hex("#346a86"),
            syntax_function: hex("#2f6f62"),
            syntax_variable: hex("#5a5f66"),
            alert_note: hex("#3f7fbf"),
            alert_tip: hex("#3f8a64"),
            alert_important: hex("#7b64b6"),
            alert_warning: hex("#a87a2d"),
            alert_caution: hex("#b25050"),
            window_close_hover: hex("#c42b1c"),
            brand_mark_fg: hex("#f9f7f1"),
            code_bg: sidebar_bg,
            code_fg: fg,
            badge_bg: hover,
            find_hit: search_match,
            find_active: search_match_selected,
        }
    }

    /// Exact `:root[data-theme="dark"]` palette from `main:src/styles/tokens.css`.
    pub fn dark() -> Self {
        let sidebar_bg = hex("#191c20");
        let fg = hex("#e7e9ec");
        let hover = rgba_alpha(255, 255, 255, 0.055);
        let search_match = hex("#5b4f24");
        let search_match_selected = hex("#7a672b");
        Self {
            is_dark: true,
            resolved: ResolvedTheme::Dark,
            bg: hex("#1d2024"),
            bg_elevated: hex("#252930"),
            sidebar_bg,
            titlebar_bg: hex("#1b1e22"),
            fg,
            fg_muted: hex("#9aa0a8"),
            fg_faint: hex("#6b717a"),
            border: hex("#30353c"),
            border_strong: hex("#3c424b"),
            accent: hex("#78c6b5"),
            accent_strong: hex("#9ad8ca"),
            accent_soft: hex("#1f3b36"),
            selection: hex("#2e5a52"),
            danger: hex("#f08a80"),
            danger_soft: hex("#3c2625"),
            hover,
            hover_strong: rgba_alpha(255, 255, 255, 0.09),
            scrim: rgba_alpha(0, 0, 0, 0.38),
            search_match,
            search_match_selected,
            table_stripe: hex("#22262b"),
            syntax_code: hex("#9ad8ca"),
            syntax_keyword: hex("#d3a2df"),
            syntax_string: hex("#a8d08d"),
            syntax_number: hex("#e0b07f"),
            syntax_type: hex("#8fc7e8"),
            syntax_function: hex("#78c6b5"),
            syntax_variable: hex("#c4c8ce"),
            alert_note: hex("#3f7fbf"),
            alert_tip: hex("#3f8a64"),
            alert_important: hex("#7b64b6"),
            alert_warning: hex("#a87a2d"),
            alert_caution: hex("#b25050"),
            window_close_hover: hex("#c42b1c"),
            brand_mark_fg: hex("#f9f7f1"),
            code_bg: sidebar_bg,
            code_fg: fg,
            badge_bg: hover,
            find_hit: search_match,
            find_active: search_match_selected,
        }
    }

    /// Exact `:root[data-theme="sepia"]` palette from `main:src/styles/tokens.css`.
    pub fn sepia() -> Self {
        let sidebar_bg = hex("#ece2cc");
        let fg = hex("#3b3125");
        let hover = rgba_alpha(75, 58, 33, 0.06);
        let search_match = hex("#f0d78f");
        let search_match_selected = hex("#e3c268");
        Self {
            is_dark: false,
            resolved: ResolvedTheme::Sepia,
            bg: hex("#f4ecd8"),
            bg_elevated: hex("#fbf5e6"),
            sidebar_bg,
            titlebar_bg: hex("#f0e7d3"),
            fg,
            fg_muted: hex("#75654f"),
            fg_faint: hex("#9a8971"),
            border: hex("#d9cbb1"),
            border_strong: hex("#c8b694"),
            accent: hex("#8a5a2b"),
            accent_strong: hex("#6f451f"),
            accent_soft: hex("#ead9bd"),
            selection: hex("#e3cd9f"),
            danger: hex("#a84236"),
            danger_soft: hex("#f3ddd6"),
            hover,
            hover_strong: rgba_alpha(75, 58, 33, 0.11),
            scrim: rgba_alpha(61, 48, 28, 0.28),
            search_match,
            search_match_selected,
            table_stripe: hex("#f7efdd"),
            syntax_code: hex("#6f5a3a"),
            syntax_keyword: hex("#7a4c86"),
            syntax_string: hex("#5f6e2e"),
            syntax_number: hex("#9a5a24"),
            syntax_type: hex("#346a86"),
            syntax_function: hex("#8a5a2b"),
            syntax_variable: hex("#5a5044"),
            alert_note: hex("#3f7fbf"),
            alert_tip: hex("#3f8a64"),
            alert_important: hex("#7b64b6"),
            alert_warning: hex("#a87a2d"),
            alert_caution: hex("#b25050"),
            window_close_hover: hex("#c42b1c"),
            brand_mark_fg: hex("#f9f7f1"),
            code_bg: sidebar_bg,
            code_fg: fg,
            badge_bg: hover,
            find_hit: search_match,
            find_active: search_match_selected,
        }
    }

    /// Exact `:root[data-theme="contrast"]` palette from `main:src/styles/tokens.css`.
    pub fn contrast() -> Self {
        let sidebar_bg = hex("#050505");
        let fg = hex("#ffffff");
        let hover = rgba_alpha(255, 255, 255, 0.12);
        let search_match = hex("#6b5b00");
        let search_match_selected = hex("#a88b00");
        Self {
            is_dark: true,
            resolved: ResolvedTheme::Contrast,
            bg: hex("#000000"),
            bg_elevated: hex("#0b0b0b"),
            sidebar_bg,
            titlebar_bg: hex("#000000"),
            fg,
            fg_muted: hex("#d6d6d6"),
            fg_faint: hex("#a8a8a8"),
            border: hex("#6a6a6a"),
            border_strong: hex("#9a9a9a"),
            accent: hex("#66e0ff"),
            accent_strong: hex("#a5f3ff"),
            accent_soft: hex("#003b47"),
            selection: hex("#005a6b"),
            danger: hex("#ff8a8a"),
            danger_soft: hex("#3a0d0d"),
            hover,
            hover_strong: rgba_alpha(255, 255, 255, 0.20),
            scrim: rgba_alpha(0, 0, 0, 0.72),
            search_match,
            search_match_selected,
            table_stripe: hex("#111111"),
            syntax_code: hex("#a5f3ff"),
            syntax_keyword: hex("#ff9cf0"),
            syntax_string: hex("#b7f59a"),
            syntax_number: hex("#ffc27a"),
            syntax_type: hex("#9fd8ff"),
            syntax_function: hex("#66e0ff"),
            syntax_variable: hex("#ffffff"),
            alert_note: hex("#3f7fbf"),
            alert_tip: hex("#3f8a64"),
            alert_important: hex("#7b64b6"),
            alert_warning: hex("#a87a2d"),
            alert_caution: hex("#b25050"),
            window_close_hover: hex("#c42b1c"),
            brand_mark_fg: hex("#000000"),
            code_bg: sidebar_bg,
            code_fg: fg,
            badge_bg: hover,
            find_hit: search_match,
            find_active: search_match_selected,
        }
    }

    fn from_custom(resolved: ResolvedTheme, c: &CustomThemePalette) -> Self {
        let base = if c.dark { Self::dark() } else { Self::light() };
        let sidebar_bg = hex(&c.sidebar_bg);
        let fg = hex(&c.fg);
        Self {
            is_dark: c.dark,
            resolved,
            bg: hex(&c.bg),
            bg_elevated: hex(&c.bg_elevated),
            sidebar_bg,
            titlebar_bg: hex(&c.titlebar_bg),
            fg,
            fg_muted: hex(&c.fg_muted),
            border: hex(&c.border),
            accent: hex(&c.accent),
            accent_soft: hex(&c.accent_soft),
            selection: hex(&c.selection),
            danger: hex(&c.danger),
            code_bg: sidebar_bg,
            code_fg: fg,
            ..base
        }
    }
}

/// Parses `#RRGGBB` or `#RRGGBBAA` into GPUI `Hsla`.
pub fn hex(raw: &str) -> Hsla {
    let clean = raw.trim().trim_start_matches('#');
    let val = match clean.len() {
        6 => u32::from_str_radix(clean, 16)
            .map(|rgb_v| (rgb_v << 8) | 0xFF)
            .unwrap_or(0x26282BFF),
        8 => u32::from_str_radix(clean, 16).unwrap_or(0x26282BFF),
        _ => 0x26282BFF,
    };
    rgba(val).into()
}

/// Builds an `Hsla` color from 8-bit RGB channels and a floating alpha in `0.0..=1.0`.
pub fn rgba_alpha(r: u8, g: u8, b: u8, alpha: f32) -> Hsla {
    let base: Hsla =
        rgba(((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF).into();
    hsla(base.h, base.s, base.l, alpha.clamp(0.0, 1.0))
}

/// Converts straight RGBA pixel data into a BGRA `gpui::RenderImage` ready for GPU rendering.
pub fn rgba_to_render_image(
    width: u32,
    height: u32,
    rgba_bytes: &[u8],
) -> Option<Arc<RenderImage>> {
    if width == 0 || height == 0 || rgba_bytes.len() != (width as usize * height as usize * 4) {
        return None;
    }
    let mut bgra = rgba_bytes.to_vec();
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    let img = RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(img)])))
}
