use std::sync::Arc;

use gpui::{rgba, Hsla, RenderImage, WindowAppearance};
use image::{Frame, RgbaImage};
use marksi_core::settings::{CustomThemePalette, ResolvedTheme, ThemeMode};
use smallvec::smallvec;

#[derive(Debug, Clone, Copy)]
pub struct StudioPalette {
    pub is_dark: bool,
    pub resolved: ResolvedTheme,
    pub bg: Hsla,
    pub bg_elevated: Hsla,
    pub sidebar_bg: Hsla,
    pub titlebar_bg: Hsla,
    pub fg: Hsla,
    pub fg_muted: Hsla,
    pub border: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
    pub selection: Hsla,
    pub danger: Hsla,
    pub code_bg: Hsla,
    pub code_fg: Hsla,
    pub badge_bg: Hsla,
    pub alert_note: Hsla,
    pub alert_tip: Hsla,
    pub alert_warning: Hsla,
    pub alert_caution: Hsla,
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

    pub fn from_resolved(resolved: ResolvedTheme, custom: Option<&CustomThemePalette>) -> Self {
        if let Some(c) = custom {
            return Self::from_custom(resolved, c);
        }
        match resolved {
            ResolvedTheme::Light => Self::warm_paper_light(),
            ResolvedTheme::Dark => Self::blue_graphite_dark(),
            ResolvedTheme::Sepia => Self::sepia_paper(),
            ResolvedTheme::Contrast => Self::high_contrast(),
        }
    }

    /// Signature Warm Paper Light palette: calm linen canvas + crisp ink + amber-copper accent.
    pub fn warm_paper_light() -> Self {
        Self {
            is_dark: false,
            resolved: ResolvedTheme::Light,
            bg: hex("#FAF8F5"),
            bg_elevated: hex("#FFFFFF"),
            sidebar_bg: hex("#F3EFEA"),
            titlebar_bg: hex("#F6F3EE"),
            fg: hex("#1C1B18"),
            fg_muted: hex("#6E6A63"),
            border: hex("#E2DCD2"),
            accent: hex("#C25E00"),
            accent_soft: hex("#F7E8D8"),
            selection: hex("#F2D9BF"),
            danger: hex("#B83B32"),
            code_bg: hex("#F1ECE4"),
            code_fg: hex("#262420"),
            badge_bg: hex("#EAE4DA"),
            alert_note: hex("#2D6CDF"),
            alert_tip: hex("#208454"),
            alert_warning: hex("#C27803"),
            alert_caution: hex("#C4372E"),
            find_hit: hex("#FCE29F"),
            find_active: hex("#F4A236"),
        }
    }

    /// Signature Blue-Graphite Dark palette: restful slate surface + warm tungsten accent.
    pub fn blue_graphite_dark() -> Self {
        Self {
            is_dark: true,
            resolved: ResolvedTheme::Dark,
            bg: hex("#14161A"),
            bg_elevated: hex("#1C2027"),
            sidebar_bg: hex("#101216"),
            titlebar_bg: hex("#111318"),
            fg: hex("#E6E8EC"),
            fg_muted: hex("#949CA8"),
            border: hex("#262C37"),
            accent: hex("#E08A3C"),
            accent_soft: hex("#2C241B"),
            selection: hex("#3B2E1E"),
            danger: hex("#F0746A"),
            code_bg: hex("#1A1E26"),
            code_fg: hex("#DDE2EA"),
            badge_bg: hex("#222732"),
            alert_note: hex("#67A3FF"),
            alert_tip: hex("#4EC78E"),
            alert_warning: hex("#E6A94B"),
            alert_caution: hex("#F2756B"),
            find_hit: hex("#5C4A1F"),
            find_active: hex("#B0731C"),
        }
    }

    pub fn sepia_paper() -> Self {
        Self {
            is_dark: false,
            resolved: ResolvedTheme::Sepia,
            bg: hex("#F5EEDC"),
            bg_elevated: hex("#FBF6E8"),
            sidebar_bg: hex("#EDE3CC"),
            titlebar_bg: hex("#F0E7D2"),
            fg: hex("#2F261D"),
            fg_muted: hex("#705D49"),
            border: hex("#D8C9AA"),
            accent: hex("#9A5B13"),
            accent_soft: hex("#EBD9BA"),
            selection: hex("#E4CCA4"),
            danger: hex("#A8382F"),
            code_bg: hex("#EBE1C9"),
            code_fg: hex("#33291F"),
            badge_bg: hex("#E4D8BE"),
            alert_note: hex("#2D62B5"),
            alert_tip: hex("#247A4E"),
            alert_warning: hex("#A96B08"),
            alert_caution: hex("#AD362E"),
            find_hit: hex("#F5D68E"),
            find_active: hex("#D98E26"),
        }
    }

    pub fn high_contrast() -> Self {
        Self {
            is_dark: true,
            resolved: ResolvedTheme::Contrast,
            bg: hex("#0A0A0A"),
            bg_elevated: hex("#141414"),
            sidebar_bg: hex("#000000"),
            titlebar_bg: hex("#050505"),
            fg: hex("#FFFFFF"),
            fg_muted: hex("#C8C8C8"),
            border: hex("#6A6A6A"),
            accent: hex("#FFD452"),
            accent_soft: hex("#332B10"),
            selection: hex("#4D4016"),
            danger: hex("#FF7A70"),
            code_bg: hex("#161616"),
            code_fg: hex("#FFFFFF"),
            badge_bg: hex("#242424"),
            alert_note: hex("#82B8FF"),
            alert_tip: hex("#6BF0AE"),
            alert_warning: hex("#FFD452"),
            alert_caution: hex("#FF7A70"),
            find_hit: hex("#665500"),
            find_active: hex("#CCB000"),
        }
    }

    fn from_custom(resolved: ResolvedTheme, c: &CustomThemePalette) -> Self {
        let base = if c.dark {
            Self::blue_graphite_dark()
        } else {
            Self::warm_paper_light()
        };
        Self {
            is_dark: c.dark,
            resolved,
            bg: hex(&c.bg),
            bg_elevated: hex(&c.bg_elevated),
            sidebar_bg: hex(&c.sidebar_bg),
            titlebar_bg: hex(&c.titlebar_bg),
            fg: hex(&c.fg),
            fg_muted: hex(&c.fg_muted),
            border: hex(&c.border),
            accent: hex(&c.accent),
            accent_soft: hex(&c.accent_soft),
            selection: hex(&c.selection),
            danger: hex(&c.danger),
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
            .unwrap_or(0x1C1B18FF),
        8 => u32::from_str_radix(clean, 16).unwrap_or(0x1C1B18FF),
        _ => 0x1C1B18FF,
    };
    rgba(val).into()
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
