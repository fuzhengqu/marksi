use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub use crate::custom_themes::*;
use crate::document::write_atomic;
use crate::i18n::Language;
use crate::markdown::TextDirection;

pub const ZOOM_MIN: f32 = 0.8;
pub const ZOOM_MAX: f32 = 1.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
    Sepia,
    Contrast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResolvedTheme {
    Light,
    Dark,
    Sepia,
    Contrast,
}

impl ThemeMode {
    pub fn resolve(self, system_dark: bool) -> ResolvedTheme {
        match self {
            Self::System => {
                if system_dark {
                    ResolvedTheme::Dark
                } else {
                    ResolvedTheme::Light
                }
            }
            Self::Light => ResolvedTheme::Light,
            Self::Dark => ResolvedTheme::Dark,
            Self::Sepia => ResolvedTheme::Sepia,
            Self::Contrast => ResolvedTheme::Contrast,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    Source,
    Preview,
    Reading,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportProfile {
    Document,
    Print,
    Minimal,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportOptions {
    pub profile: ExportProfile,
    pub use_front_matter: bool,
    pub include_metadata_tags: bool,
    pub include_document_info: bool,
    pub page_size: String,
    pub orientation: String,
    pub margin: String,
    pub header: String,
    pub footer: String,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            profile: ExportProfile::Document,
            use_front_matter: true,
            include_metadata_tags: true,
            include_document_info: false,
            page_size: "a4".to_string(),
            orientation: "portrait".to_string(),
            margin: "normal".to_string(),
            header: String::new(),
            footer: String::new(),
        }
    }
}

impl ExportOptions {
    pub fn preset(profile: ExportProfile) -> Self {
        match profile {
            ExportProfile::Document => Self::default(),
            ExportProfile::Print => Self {
                profile: ExportProfile::Print,
                header: "{title}".to_string(),
                footer: "{page} / {pages}".to_string(),
                ..Self::default()
            },
            ExportProfile::Minimal => Self {
                profile: ExportProfile::Minimal,
                use_front_matter: false,
                include_metadata_tags: false,
                margin: "narrow".to_string(),
                ..Self::default()
            },
            ExportProfile::Custom => Self {
                profile: ExportProfile::Custom,
                ..Self::default()
            },
        }
    }

    pub fn page_css(&self, title: &str) -> String {
        let size = match self.page_size.as_str() {
            "letter" => "Letter",
            "legal" => "Legal",
            _ => "A4",
        };
        let orient = if self.orientation == "landscape" {
            "landscape"
        } else {
            "portrait"
        };
        let margin = match self.margin.as_str() {
            "narrow" => "10mm 12mm",
            "wide" => "26mm 24mm",
            _ => "18mm 16mm",
        };
        let mut boxes = String::new();
        if !self.header.trim().is_empty() {
            boxes.push_str(&format!(
                "  @top-center {{ content: {}; color: #6f7378; font-size: 9pt; }}\n",
                css_content_expr(&self.header, title)
            ));
        }
        if !self.footer.trim().is_empty() {
            boxes.push_str(&format!(
                "  @bottom-center {{ content: {}; color: #6f7378; font-size: 9pt; }}\n",
                css_content_expr(&self.footer, title)
            ));
        }
        format!("@page {{\n  size: {size} {orient};\n  margin: {margin};\n{boxes}}}")
    }
}

fn css_escape_str(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace(['\r', '\n'], " ")
    )
}

fn css_content_expr(template: &str, title: &str) -> String {
    let replaced = template
        .replace("{title}", title)
        .replace("{page}", "\" counter(page) \"")
        .replace("{pages}", "\" counter(pages) \"");
    let _ = replaced;
    let mut parts = Vec::new();
    let mut rest = template;
    while !rest.is_empty() {
        let next_pos = ["{title}", "{page}", "{pages}"]
            .iter()
            .filter_map(|tok| rest.find(tok).map(|idx| (idx, *tok)))
            .min_by_key(|(idx, _)| *idx);
        match next_pos {
            Some((idx, tok)) => {
                let prefix = rest[..idx].trim();
                if !prefix.is_empty() {
                    parts.push(css_escape_str(prefix));
                }
                match tok {
                    "{title}" => parts.push(css_escape_str(title)),
                    "{page}" => parts.push("counter(page)".to_string()),
                    "{pages}" => parts.push("counter(pages)".to_string()),
                    _ => {}
                }
                rest = &rest[idx + tok.len()..];
            }
            None => {
                let tail = rest.trim();
                if !tail.is_empty() {
                    parts.push(css_escape_str(tail));
                }
                break;
            }
        }
    }
    if parts.is_empty() {
        "\"\"".to_string()
    } else {
        parts.join(" ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PinnedEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    pub path: String,
    pub name: String,
    pub last_opened: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowBoundsRecord {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRecord {
    pub open_tabs: Vec<String>,
    pub active_tab: Option<String>,
    pub workspace_path: Option<String>,
    pub view_mode: ViewMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub language: Language,
    pub theme: ThemeMode,
    pub custom_theme: String,
    pub editor_font_size: u16,
    pub content_width: u16,
    pub sidebar_width: u16,
    pub zoom_level: f32,
    pub auto_save: bool,
    pub auto_save_delay_ms: u64,
    pub image_asset_folder: String,
    pub image_root_path: String,
    pub image_root_url: String,
    pub load_remote_images: bool,
    pub focus_mode: bool,
    pub typewriter_mode: bool,
    pub read_only_mode: bool,
    pub auto_pair: bool,
    pub smart_punctuation: bool,
    pub emoji_autocomplete: bool,
    pub strict_mode: bool,
    pub render_raw_html: bool,
    pub flat_file_list: bool,
    pub local_history: bool,
    pub native_title_bar: bool,
    pub text_direction: TextDirection,
    pub remember_window_frame: bool,
    pub restore_session: bool,
    pub check_updates_automatically: bool,
    pub show_line_numbers_in_code: bool,
    pub export_options: ExportOptions,
    pub shortcuts: BTreeMap<String, String>,
    pub recent: Vec<RecentFile>,
    pub pinned: Vec<PinnedEntry>,
    pub window_bounds: Option<WindowBoundsRecord>,
    pub last_session: Option<SessionRecord>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::from_system_locale(),
            theme: ThemeMode::System,
            custom_theme: String::new(),
            editor_font_size: 16,
            content_width: 860,
            sidebar_width: 270,
            zoom_level: 1.0,
            auto_save: false,
            auto_save_delay_ms: 1_500,
            image_asset_folder: "assets".to_string(),
            image_root_path: String::new(),
            image_root_url: String::new(),
            load_remote_images: false,
            focus_mode: false,
            typewriter_mode: false,
            read_only_mode: false,
            auto_pair: true,
            smart_punctuation: false,
            emoji_autocomplete: true,
            strict_mode: true,
            render_raw_html: false,
            flat_file_list: false,
            local_history: true,
            native_title_bar: false,
            text_direction: TextDirection::Auto,
            remember_window_frame: true,
            restore_session: true,
            check_updates_automatically: false,
            show_line_numbers_in_code: false,
            export_options: ExportOptions::default(),
            shortcuts: default_shortcuts(),
            recent: Vec::new(),
            pinned: Vec::new(),
            window_bounds: None,
            last_session: None,
        }
    }
}

impl AppSettings {
    pub fn clamped(mut self) -> Self {
        self.editor_font_size = self.editor_font_size.clamp(14, 22);
        self.content_width = self.content_width.clamp(680, 1100);
        self.sidebar_width = self.sidebar_width.clamp(180, 520);
        self.zoom_level = (self.zoom_level.clamp(ZOOM_MIN, ZOOM_MAX) * 10.0).round() / 10.0;
        self.auto_save_delay_ms = self.auto_save_delay_ms.clamp(800, 5_000);
        if self.image_asset_folder.trim().is_empty() || self.image_asset_folder.contains("..") {
            self.image_asset_folder = "assets".to_string();
        }
        self
    }

    pub fn load_from(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .map(Self::clamped)
            .unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create settings folder: {e}"))?;
        }
        let bytes =
            serde_json::to_vec_pretty(self).map_err(|e| format!("Cannot encode settings: {e}"))?;
        write_atomic(path, &bytes)
    }
}

pub fn default_shortcuts() -> BTreeMap<String, String> {
    let pairs = [
        ("new", "Ctrl+N"),
        ("newWindow", "Ctrl+Shift+N"),
        ("open", "Ctrl+O"),
        ("openFolder", "Ctrl+Shift+O"),
        ("save", "Ctrl+S"),
        ("saveAs", "Ctrl+Shift+S"),
        ("quickOpen", "Ctrl+P"),
        ("commandPalette", "Ctrl+Shift+P"),
        ("searchWorkspace", "Ctrl+Shift+F"),
        ("find", "Ctrl+F"),
        ("replace", "Ctrl+H"),
        ("toggleSidebar", "Ctrl+Shift+B"),
        ("toggleView", "Ctrl+/"),
        ("toggleSplit", "Ctrl+\\"),
        ("settings", "Ctrl+,"),
        ("focusMode", "Ctrl+Alt+F"),
        ("typewriterMode", "Ctrl+Alt+T"),
        ("readOnly", "Ctrl+Alt+R"),
        ("insertImage", "Ctrl+Shift+I"),
        ("zoomIn", "Ctrl+="),
        ("zoomOut", "Ctrl+-"),
        ("zoomReset", "Ctrl+0"),
    ];
    pairs
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
