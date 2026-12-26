use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use latex_rust::{latex_to_svg, Color, Dim, MathFont, SvgOptions};
use marksi_core::settings::ResolvedTheme;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

const MAX_CACHE_ENTRIES: usize = 256;
const MAX_RASTER_SIDE: u32 = 4096;

#[derive(Debug, Clone)]
pub struct RenderedBitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

type MathSvgCache = Mutex<HashMap<(String, bool, ResolvedTheme), String>>;

static MATH_FONT: OnceLock<Result<MathFont, String>> = OnceLock::new();
static SVG_CACHE: OnceLock<MathSvgCache> = OnceLock::new();

fn stix_font() -> Result<&'static MathFont, String> {
    MATH_FONT
        .get_or_init(|| {
            MathFont::stix_two_math().map_err(|e| format!("Failed to load STIX Two Math font: {e}"))
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn cache() -> &'static MathSvgCache {
    SVG_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn math_color_for_theme(theme: ResolvedTheme) -> Color {
    match theme {
        ResolvedTheme::Light => Color::rgb(28, 27, 24),
        ResolvedTheme::Dark => Color::rgb(230, 232, 236),
        ResolvedTheme::Sepia => Color::rgb(47, 38, 29),
        ResolvedTheme::Contrast => Color::rgb(255, 255, 255),
    }
}

/// Renders a TeX/LaTeX math expression into a pure-Rust self-contained SVG
/// using the embedded STIX Two Math OpenType font. Never panics on invalid TeX.
pub fn render_math_svg(
    formula: &str,
    display: bool,
    theme: ResolvedTheme,
) -> Result<String, String> {
    let trimmed = formula.trim();
    if trimmed.is_empty() {
        return Err("Empty math expression.".to_string());
    }
    let key = (trimmed.to_string(), display, theme);
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&key) {
            return Ok(hit.clone());
        }
    }

    let font = stix_font()?;
    let mut opts = SvgOptions::new();
    opts.font_size_pt = Dim::from_i64(if display { 15 } else { 12 });
    opts.color = math_color_for_theme(theme);
    opts.display = display;

    let svg = latex_to_svg(trimmed, font, &opts).map_err(|e| format!("Math render error: {e}"))?;

    if let Ok(mut guard) = cache().lock() {
        if guard.len() >= MAX_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, svg.clone());
    }
    Ok(svg)
}

/// Rasterizes a TeX/LaTeX math expression to an un-premultiplied RGBA bitmap
/// suitable for GPU display (`gpui::RenderImage`) or PNG/PDF embedding.
pub fn render_math_rgba(
    formula: &str,
    display: bool,
    theme: ResolvedTheme,
    scale: f32,
) -> Result<RenderedBitmap, String> {
    let svg = render_math_svg(formula, display, theme)?;
    rasterize_svg_rgba(&svg, scale, None)
}

/// Rasterizes any SVG string to an un-premultiplied RGBA bitmap using `resvg 0.49`.
pub fn rasterize_svg_rgba(
    svg: &str,
    scale: f32,
    fontdb: Option<std::sync::Arc<usvg::fontdb::Database>>,
) -> Result<RenderedBitmap, String> {
    let mut opts = usvg::Options::default();
    if let Some(db) = fontdb {
        opts.fontdb = db;
    }
    let tree = usvg::Tree::from_str(svg, &opts).map_err(|e| format!("SVG parse error: {e}"))?;
    let size = tree.size();
    let clamped_scale = scale.clamp(0.5, 4.0);
    let raw_w = (size.width() * clamped_scale).ceil().max(1.0) as u32;
    let raw_h = (size.height() * clamped_scale).ceil().max(1.0) as u32;

    let downscale = if raw_w > MAX_RASTER_SIDE || raw_h > MAX_RASTER_SIDE {
        let rw = MAX_RASTER_SIDE as f32 / raw_w as f32;
        let rh = MAX_RASTER_SIDE as f32 / raw_h as f32;
        rw.min(rh)
    } else {
        1.0
    };
    let final_scale = clamped_scale * downscale;
    let width = ((size.width() * final_scale).ceil().max(1.0) as u32).min(MAX_RASTER_SIDE);
    let height = ((size.height() * final_scale).ceil().max(1.0) as u32).min(MAX_RASTER_SIDE);

    let mut pixmap =
        Pixmap::new(width, height).ok_or_else(|| "Cannot allocate raster pixmap.".to_string())?;
    let transform = Transform::from_scale(final_scale, final_scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    // Convert premultiplied RGBA -> straight RGBA for `image` / GPUI consumption.
    let mut rgba = pixmap.take();
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = a as f32 / 255.0;
            px[0] = ((px[0] as f32 / af).round()).min(255.0) as u8;
            px[1] = ((px[1] as f32 / af).round()).min(255.0) as u8;
            px[2] = ((px[2] as f32 / af).round()).min(255.0) as u8;
        }
    }
    Ok(RenderedBitmap {
        width,
        height,
        rgba,
    })
}
