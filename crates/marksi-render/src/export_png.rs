use std::io::Cursor;

use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};
use marksi_core::settings::ResolvedTheme;
use marksi_core::strict_markdown::extract_front_matter;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

use crate::highlight::escape_html;
use crate::mermaid::shared_system_fontdb;

pub const MAX_PNG_HEIGHT: u32 = 32_768;
pub const MAX_PNG_PIXELS: u64 = 67_108_864;

#[derive(Debug, Clone)]
pub struct PngExportOptions {
    pub width_px: u32,
    pub scale: f32,
    pub theme: ResolvedTheme,
}

impl Default for PngExportOptions {
    fn default() -> Self {
        Self {
            width_px: 920,
            scale: 2.0,
            theme: ResolvedTheme::Light,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderedPng {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

struct Palette {
    bg: &'static str,
    fg: &'static str,
    muted: &'static str,
    accent: &'static str,
    code_bg: &'static str,
    border: &'static str,
}

fn palette_for(theme: ResolvedTheme) -> Palette {
    match theme {
        ResolvedTheme::Light => Palette {
            bg: "#FAF8F5",
            fg: "#1C1B18",
            muted: "#6E6A63",
            accent: "#C25E00",
            code_bg: "#F1ECE4",
            border: "#E2DCD2",
        },
        ResolvedTheme::Dark => Palette {
            bg: "#14161A",
            fg: "#E6E8EC",
            muted: "#9BA3B0",
            accent: "#E08A3C",
            code_bg: "#1D212A",
            border: "#2B313E",
        },
        ResolvedTheme::Sepia => Palette {
            bg: "#F5EEDC",
            fg: "#2F261D",
            muted: "#705D49",
            accent: "#9A5B13",
            code_bg: "#EBE1C9",
            border: "#D8C9AA",
        },
        ResolvedTheme::Contrast => Palette {
            bg: "#0A0A0A",
            fg: "#FFFFFF",
            muted: "#CCCCCC",
            accent: "#FFD452",
            code_bg: "#1A1A1A",
            border: "#555555",
        },
    }
}

/// Renders Markdown content to a crisp high-DPI PNG image using pure-Rust SVG
/// layout + `resvg 0.49` + `image`, strictly enforcing safe pixel bounds.
pub fn export_markdown_png(
    title: &str,
    content: &str,
    options: &PngExportOptions,
) -> Result<RenderedPng, String> {
    let width_pt = options.width_px.clamp(480, 2048);
    let pal = palette_for(options.theme);
    let body = match extract_front_matter(content) {
        Some(fm) => &content[fm.block_len..],
        None => content,
    };

    let pad_x: f32 = 48.0;
    let content_w = (width_pt as f32) - pad_x * 2.0;
    let max_chars = ((content_w / 9.2) as usize).max(32);

    let mut svg_body = String::new();
    let mut y: f32 = 52.0;
    let mut in_fence = false;

    if !title.trim().is_empty() && !body.trim_start().starts_with("# ") {
        svg_body.push_str(&format!(
            "<text x=\"{pad_x}\" y=\"{y}\" font-size=\"26\" font-weight=\"700\" fill=\"{}\">{}</text>\n",
            pal.fg,
            escape_html(title.trim())
        ));
        y += 22.0;
        svg_body.push_str(&format!(
            "<line x1=\"{pad_x}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{}\" stroke-width=\"1\"/>\n",
            width_pt as f32 - pad_x,
            pal.border
        ));
        y += 28.0;
    }

    for raw_line in body.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            y += 8.0;
            continue;
        }
        if in_fence {
            svg_body.push_str(&format!(
                "<rect x=\"{pad_x}\" y=\"{}\" width=\"{content_w}\" height=\"21\" fill=\"{}\"/>\n",
                y - 15.0,
                pal.code_bg
            ));
            svg_body.push_str(&format!(
                "<text x=\"{}\" y=\"{y}\" font-family=\"Consolas, monospace\" font-size=\"13\" fill=\"{}\">{}</text>\n",
                pad_x + 12.0,
                pal.fg,
                escape_html(raw_line)
            ));
            y += 21.0;
            continue;
        }
        if trimmed.is_empty() {
            y += 12.0;
            continue;
        }
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            svg_body.push_str(&format!(
                "<line x1=\"{pad_x}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{}\" stroke-width=\"1.2\"/>\n",
                width_pt as f32 - pad_x,
                pal.border
            ));
            y += 22.0;
            continue;
        }
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ') {
            let text = trimmed[hashes + 1..].trim();
            let size = match hashes {
                1 => 26.0,
                2 => 21.0,
                3 => 17.5,
                _ => 15.5,
            };
            y += 8.0;
            svg_body.push_str(&format!(
                "<text x=\"{pad_x}\" y=\"{y}\" font-size=\"{size}\" font-weight=\"700\" fill=\"{}\">{}</text>\n",
                pal.fg,
                escape_html(text)
            ));
            y += size * 1.45;
            continue;
        }
        if let Some(quote) = trimmed.strip_prefix('>') {
            let qtext = quote.trim();
            svg_body.push_str(&format!(
                "<rect x=\"{pad_x}\" y=\"{}\" width=\"3\" height=\"22\" fill=\"{}\"/>\n",
                y - 15.0,
                pal.accent
            ));
            svg_body.push_str(&format!(
                "<text x=\"{}\" y=\"{y}\" font-size=\"15\" fill=\"{}\">{}</text>\n",
                pad_x + 14.0,
                pal.muted,
                escape_html(qtext)
            ));
            y += 25.0;
            continue;
        }

        for chunk in wrap_text_chars(trimmed, max_chars) {
            svg_body.push_str(&format!(
                "<text x=\"{pad_x}\" y=\"{y}\" font-size=\"15\" fill=\"{}\">{}</text>\n",
                pal.fg,
                escape_html(&chunk)
            ));
            y += 24.0;
        }
    }

    let doc_h = (y + 44.0).clamp(160.0, MAX_PNG_HEIGHT as f32);
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width_pt}\" height=\"{doc_h}\" viewBox=\"0 0 {width_pt} {doc_h}\">\n\
         <style>text {{ font-family: 'Segoe UI', 'Microsoft YaHei', 'Noto Sans CJK SC', 'DejaVu Sans', sans-serif; }}</style>\n\
         <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n\
         {svg_body}\
         </svg>",
        pal.bg
    );

    let mut scale = options.scale.clamp(1.0, 3.0);
    let mut px_w = ((width_pt as f32) * scale).round() as u32;
    let mut px_h = (doc_h * scale).round() as u32;
    if px_h > MAX_PNG_HEIGHT {
        let ratio = MAX_PNG_HEIGHT as f32 / px_h as f32;
        scale *= ratio;
        px_w = ((width_pt as f32) * scale).round().max(1.0) as u32;
        px_h = MAX_PNG_HEIGHT;
    }
    if (px_w as u64) * (px_h as u64) > MAX_PNG_PIXELS {
        let ratio = (MAX_PNG_PIXELS as f64 / ((px_w as f64) * (px_h as f64))).sqrt() as f32;
        scale *= ratio;
        px_w = ((width_pt as f32) * scale).round().max(1.0) as u32;
        px_h = (doc_h * scale).round().max(1.0) as u32;
    }

    let usvg_opts = usvg::Options {
        fontdb: shared_system_fontdb(),
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(&svg, &usvg_opts)
        .map_err(|e| format!("PNG SVG layout parse error: {e}"))?;
    let mut pixmap =
        Pixmap::new(px_w, px_h).ok_or_else(|| "Cannot allocate PNG export surface.".to_string())?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    // Un-premultiply RGBA before PNG encoding.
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

    let mut out = Cursor::new(Vec::new());
    let encoder = PngEncoder::new(&mut out);
    encoder
        .write_image(&rgba, px_w, px_h, ExtendedColorType::Rgba8)
        .map_err(|e| format!("PNG encoding failed: {e}"))?;
    Ok(RenderedPng {
        width: px_w,
        height: px_h,
        bytes: out.into_inner(),
    })
}

pub(crate) fn wrap_text_chars(line: &str, max_units: usize) -> Vec<String> {
    if line.is_empty() {
        return vec![String::new()];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    let mut width = 0usize;
    for ch in line.chars() {
        let cw = if ch.is_ascii() { 1 } else { 2 };
        if width + cw > max_units && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            width = 0;
        }
        current.push(ch);
        width += cw;
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}
