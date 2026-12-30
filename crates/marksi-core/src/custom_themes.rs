use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanitizedCss {
    pub css: String,
    pub blocked: usize,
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

pub fn find_custom_theme<'a>(
    themes: &'a [CustomThemePalette],
    name: &str,
) -> Option<&'a CustomThemePalette> {
    themes.iter().find(|theme| theme.name == name)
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

/// Sanitizes custom theme CSS matching `main:src/lib/customThemes.ts`, plus
/// decoding ASCII CSS hex escapes (e.g. `@\69mport`, `\75rl(`) first so
/// escape-obfuscated imports/URLs/expressions are also stripped and counted.
pub fn sanitize_custom_css(css: &str) -> SanitizedCss {
    static RE_COMMENT: OnceLock<Regex> = OnceLock::new();
    static RE_IMPORT: OnceLock<Regex> = OnceLock::new();
    static RE_URL: OnceLock<Regex> = OnceLock::new();
    static RE_QUOTED_ABS: OnceLock<Regex> = OnceLock::new();
    static RE_EXPR: OnceLock<Regex> = OnceLock::new();
    static RE_LEGACY_BIND: OnceLock<Regex> = OnceLock::new();

    let re_comment = RE_COMMENT.get_or_init(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());
    let re_import = RE_IMPORT.get_or_init(|| Regex::new(r"(?i)@import\b[^;]*(?:;|$)").unwrap());
    let re_url = RE_URL.get_or_init(|| {
        Regex::new(r#"(?i)url\s*\(\s*(?:"([^"]*)"|'([^']*)'|([^)]*))\s*\)"#).unwrap()
    });
    let re_quoted_abs = RE_QUOTED_ABS.get_or_init(|| {
        Regex::new(r#"(?i)"\s*(?:https?:)?//[^"]*"|'\s*(?:https?:)?//[^']*'"#).unwrap()
    });
    let re_expr = RE_EXPR.get_or_init(|| Regex::new(r"(?i)\bexpression\s*\(").unwrap());
    let re_legacy_bind =
        RE_LEGACY_BIND.get_or_init(|| Regex::new(r"(?i)(?:behavior|-moz-binding)\s*:").unwrap());

    let mut blocked = 0usize;
    let stripped = re_comment.replace_all(css, "");
    let mut output = decode_ascii_css_escapes(&stripped);

    output = re_import
        .replace_all(&output, |_: &regex::Captures<'_>| {
            blocked += 1;
            ""
        })
        .into_owned();

    output = re_url
        .replace_all(&output, |caps: &regex::Captures<'_>| {
            let value = caps
                .get(1)
                .or_else(|| caps.get(2))
                .or_else(|| caps.get(3))
                .map(|m| m.as_str().trim())
                .unwrap_or_default();
            let lower = value.to_ascii_lowercase();
            if lower.starts_with("data:") || value.starts_with('#') {
                caps[0].to_string()
            } else {
                blocked += 1;
                "none".to_string()
            }
        })
        .into_owned();

    output = re_quoted_abs
        .replace_all(&output, |_: &regex::Captures<'_>| {
            blocked += 1;
            "\"\""
        })
        .into_owned();

    output = re_expr
        .replace_all(&output, |_: &regex::Captures<'_>| {
            blocked += 1;
            "none("
        })
        .into_owned();

    output = re_legacy_bind
        .replace_all(&output, |_: &regex::Captures<'_>| {
            blocked += 1;
            "blocked:"
        })
        .into_owned();

    SanitizedCss {
        css: output,
        blocked,
    }
}

/// Decodes CSS `\HHHHHH` escapes that map to printable ASCII characters so
/// obfuscated attacks like `@\69mport` or `\75rl(` cannot bypass sanitization.
fn decode_ascii_css_escapes(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && end - start < 6 && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if let Ok(code) = u32::from_str_radix(&input[start..end], 16) {
                if (0x20..=0x7e).contains(&code) {
                    out.push(char::from(code as u8));
                    i = end;
                    if i < bytes.len() && bytes[i] == b' ' {
                        i += 1;
                    }
                    continue;
                }
            }
        }
        let ch = input[i..].chars().next().expect("valid utf8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Safely imports ONLY explicit `--token: #RRGGBB` declarations from a legacy
/// `.css` file, completely ignoring all comments, `@import`, `url()`, CSS
/// escapes, expressions, or selectors.
pub fn import_safe_legacy_css_tokens(path: &Path, css: &str) -> Option<CustomThemePalette> {
    static RE_COMMENT: OnceLock<Regex> = OnceLock::new();
    let re_comment = RE_COMMENT.get_or_init(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());
    let cleaned = re_comment.replace_all(css, "");

    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    for segment in cleaned.split([';', '{', '}', '\n', '\r']) {
        let trimmed = segment.trim();
        let Some(rest) = trimmed.strip_prefix("--") else {
            continue;
        };
        let Some((name_raw, value_raw)) = rest.split_once(':') else {
            continue;
        };
        let name = name_raw.trim();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            continue;
        }
        let val = value_raw.trim();
        if is_valid_hex(val) {
            vars.insert(name.to_string(), val.to_string());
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
