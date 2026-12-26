use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const MAX_CUSTOM_THEMES: usize = 48;
const MAX_THEME_BYTES: u64 = 256 * 1024;

/// Safe typed JSON theme palette. Custom themes can never execute scripts or
/// trigger external network loads (eliminating CSS `@import` / `url()` bypasses).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomThemePalette {
    pub name: String,
    pub dark: bool,
    pub bg: String,
    pub bg_elevated: String,
    pub sidebar_bg: String,
    pub titlebar_bg: String,
    pub fg: String,
    pub fg_muted: String,
    pub border: String,
    pub accent: String,
    pub accent_soft: String,
    pub selection: String,
    pub danger: String,
}

pub fn list_custom_themes(themes_dir: &Path) -> Vec<CustomThemePalette> {
    let Ok(entries) = fs::read_dir(themes_dir) else {
        return Vec::new();
    };
    let mut themes = Vec::new();
    for entry in entries.flatten() {
        if themes.len() >= MAX_CUSTOM_THEMES {
            break;
        }
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_THEME_BYTES {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if ext == "json" {
            if let Ok(bytes) = fs::read(&path) {
                if let Ok(palette) = serde_json::from_slice::<CustomThemePalette>(&bytes) {
                    if is_valid_hex_palette(&palette) {
                        themes.push(palette);
                    }
                }
            }
        } else if ext == "css" {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Some(palette) = import_safe_legacy_css_tokens(&path, &text) {
                    themes.push(palette);
                }
            }
        }
    }
    themes.sort_by_key(|a| a.name.to_lowercase());
    themes
}

pub fn is_valid_hex(value: &str) -> bool {
    let Some(hex) = value.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn is_valid_hex_palette(p: &CustomThemePalette) -> bool {
    !p.name.trim().is_empty()
        && is_valid_hex(&p.bg)
        && is_valid_hex(&p.bg_elevated)
        && is_valid_hex(&p.sidebar_bg)
        && is_valid_hex(&p.titlebar_bg)
        && is_valid_hex(&p.fg)
        && is_valid_hex(&p.fg_muted)
        && is_valid_hex(&p.border)
        && is_valid_hex(&p.accent)
        && is_valid_hex(&p.accent_soft)
        && is_valid_hex(&p.selection)
        && is_valid_hex(&p.danger)
}

/// Safely imports ONLY explicit `--token: #RRGGBB` declarations from a legacy
/// `.css` file, completely ignoring all `@import`, `url()`, CSS escapes, or selectors.
pub fn import_safe_legacy_css_tokens(path: &Path, css: &str) -> Option<CustomThemePalette> {
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    for line in css.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("--") {
            if let Some((name, value_raw)) = rest.split_once(':') {
                let val = value_raw.trim().trim_end_matches(';').trim();
                if is_valid_hex(val) {
                    vars.insert(name.trim().to_string(), val.to_string());
                }
            }
        }
    }
    if vars.is_empty() {
        return None;
    }
    let get = |key: &str, fallback: &str| {
        vars.get(key)
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    };
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Custom".to_string());
    let bg = get("bg", "#fbfbfa");
    let dark = hex_luminance(&bg) < 0.4;
    Some(CustomThemePalette {
        name,
        dark,
        bg,
        bg_elevated: get("bg-elevated", if dark { "#252930" } else { "#ffffff" }),
        sidebar_bg: get("sidebar-bg", if dark { "#191c20" } else { "#f3f2ef" }),
        titlebar_bg: get("titlebar-bg", if dark { "#1b1e22" } else { "#f7f6f3" }),
        fg: get("fg", if dark { "#e7e9ec" } else { "#26282b" }),
        fg_muted: get("fg-muted", if dark { "#9aa0a8" } else { "#6f7378" }),
        border: get("border", if dark { "#30353c" } else { "#e4e2dd" }),
        accent: get("accent", if dark { "#78c6b5" } else { "#2f6f62" }),
        accent_soft: get("accent-soft", if dark { "#1f3b36" } else { "#e5f1ee" }),
        selection: get("selection", if dark { "#2e5a52" } else { "#cfe7e2" }),
        danger: get("danger", if dark { "#f08a80" } else { "#b8473d" }),
    })
}

fn hex_luminance(hex: &str) -> f32 {
    let raw = hex.trim_start_matches('#');
    if raw.len() < 6 {
        return 1.0;
    }
    let r = u8::from_str_radix(&raw[0..2], 16).unwrap_or(255) as f32 / 255.0;
    let g = u8::from_str_radix(&raw[2..4], 16).unwrap_or(255) as f32 / 255.0;
    let b = u8::from_str_radix(&raw[4..6], 16).unwrap_or(255) as f32 / 255.0;
    0.299 * r + 0.587 * g + 0.114 * b
}

pub fn themes_folder_path(data_dir: &Path) -> PathBuf {
    data_dir.join("themes")
}
