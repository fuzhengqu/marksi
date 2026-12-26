use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use marksi_core::settings::ResolvedTheme;
use mermaid_rs_renderer::{compute_layout, parse_mermaid, render_svg, LayoutConfig, Theme};
use resvg::usvg::fontdb;

use crate::math::{rasterize_svg_rgba, RenderedBitmap};

const MAX_CACHE_ENTRIES: usize = 128;

static SYSTEM_FONTDB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
static SVG_CACHE: OnceLock<Mutex<HashMap<(String, ResolvedTheme), String>>> = OnceLock::new();

pub fn shared_system_fontdb() -> Arc<fontdb::Database> {
    SYSTEM_FONTDB
        .get_or_init(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            Arc::new(db)
        })
        .clone()
}

fn cache() -> &'static Mutex<HashMap<(String, ResolvedTheme), String>> {
    SVG_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn mermaid_theme_for(theme: ResolvedTheme) -> Theme {
    let mut t = Theme::modern();
    t.font_family =
        "\"Segoe UI\", \"Microsoft YaHei\", \"Noto Sans CJK SC\", \"DejaVu Sans\", sans-serif"
            .to_string();
    match theme {
        ResolvedTheme::Light => {
            t.background = "#FAF8F5".to_string();
            t.primary_color = "#F3EFEA".to_string();
            t.primary_border_color = "#C25E00".to_string();
            t.primary_text_color = "#1C1B18".to_string();
            t.text_color = "#1C1B18".to_string();
            t.line_color = "#6E6A63".to_string();
            t.secondary_color = "#EFE9DF".to_string();
            t.cluster_background = "#F7F4EE".to_string();
            t.cluster_border = "#DDD6CA".to_string();
            t.edge_label_background = "#FAF8F5".to_string();
        }
        ResolvedTheme::Dark => {
            t.background = "#14161A".to_string();
            t.primary_color = "#1E222A".to_string();
            t.primary_border_color = "#E08A3C".to_string();
            t.primary_text_color = "#E6E8EC".to_string();
            t.text_color = "#E6E8EC".to_string();
            t.line_color = "#9BA3B0".to_string();
            t.secondary_color = "#242934".to_string();
            t.cluster_background = "#181B22".to_string();
            t.cluster_border = "#323846".to_string();
            t.edge_label_background = "#14161A".to_string();
        }
        ResolvedTheme::Sepia => {
            t.background = "#F5EEDC".to_string();
            t.primary_color = "#EDE3CC".to_string();
            t.primary_border_color = "#9A5B13".to_string();
            t.primary_text_color = "#2F261D".to_string();
            t.text_color = "#2F261D".to_string();
            t.line_color = "#705D49".to_string();
            t.secondary_color = "#E7DAC0".to_string();
            t.cluster_background = "#EFE7D2".to_string();
            t.cluster_border = "#D2C3A3".to_string();
            t.edge_label_background = "#F5EEDC".to_string();
        }
        ResolvedTheme::Contrast => {
            t.background = "#0A0A0A".to_string();
            t.primary_color = "#1A1A1A".to_string();
            t.primary_border_color = "#FFD452".to_string();
            t.primary_text_color = "#FFFFFF".to_string();
            t.text_color = "#FFFFFF".to_string();
            t.line_color = "#E0E0E0".to_string();
            t.secondary_color = "#262626".to_string();
            t.cluster_background = "#121212".to_string();
            t.cluster_border = "#666666".to_string();
            t.edge_label_background = "#0A0A0A".to_string();
        }
    }
    t
}

/// Renders Mermaid diagram source into pure-Rust static SVG (no WebView or JS
/// execution, completely eliminating `bindFunctions` XSS risks).
pub fn render_mermaid_svg(diagram: &str, theme: ResolvedTheme) -> Result<String, String> {
    let trimmed = diagram.trim();
    if trimmed.is_empty() {
        return Err("Empty Mermaid diagram.".to_string());
    }
    let key = (trimmed.to_string(), theme);
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&key) {
            return Ok(hit.clone());
        }
    }

    let parsed = parse_mermaid(trimmed).map_err(|e| format!("Mermaid parse error: {e}"))?;
    let m_theme = mermaid_theme_for(theme);
    let config = LayoutConfig::default();
    let layout = compute_layout(&parsed.graph, &m_theme, &config);
    let svg = render_svg(&layout, &m_theme, &config);

    if let Ok(mut guard) = cache().lock() {
        if guard.len() >= MAX_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, svg.clone());
    }
    Ok(svg)
}

/// Renders Mermaid diagram source into an un-premultiplied RGBA bitmap with
/// system fonts loaded for CJK & Latin labels.
pub fn render_mermaid_rgba(
    diagram: &str,
    theme: ResolvedTheme,
    scale: f32,
) -> Result<RenderedBitmap, String> {
    let svg = render_mermaid_svg(diagram, theme)?;
    rasterize_svg_rgba(&svg, scale, Some(shared_system_fontdb()))
}
