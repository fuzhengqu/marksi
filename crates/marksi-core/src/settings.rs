use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

pub use crate::custom_themes::*;
use crate::document::write_atomic;
use crate::i18n::{normalize_language, Language};
use crate::markdown::TextDirection;
use crate::security::TrustedToolsConfig;
pub use crate::settings_export::*;
pub use crate::settings_json::*;
pub use crate::settings_shortcuts::*;

pub const MAX_RECENT: usize = 12;
pub const MAX_PINNED: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PinnedEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    pub path: String,
    pub name: String,
    pub last_opened: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowBoundsRecord {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SessionRecord {
    #[serde(alias = "activeTab")]
    pub document_path: Option<String>,
    pub workspace_path: Option<String>,
    pub view_mode: ViewMode,
}

mod text_direction_serde {
    use super::*;

    pub fn serialize<S: Serializer>(dir: &TextDirection, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(text_direction_as_str(*dir))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<TextDirection, D::Error> {
        let raw = String::deserialize(d)?;
        match raw.to_ascii_lowercase().as_str() {
            "auto" => Ok(TextDirection::Auto),
            "ltr" => Ok(TextDirection::Ltr),
            "rtl" => Ok(TextDirection::Rtl),
            _ => Ok(TextDirection::Auto),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub language: Language,
    pub theme: ThemeMode,
    pub custom_theme: String,
    pub editor_font_size: u16,
    pub content_width: u16,
    pub sidebar_open: bool,
    pub sidebar_width: u16,
    pub zoom_level: f32,
    pub spellcheck: bool,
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
    pub export_options: ExportOptions,
    pub custom_export_program: String,
    pub custom_export_args: String,
    pub pandoc_path: String,
    pub flat_file_list: bool,
    pub local_history: bool,
    pub large_file_optimizations: bool,
    pub native_title_bar: bool,
    #[serde(with = "text_direction_serde")]
    pub text_direction: TextDirection,
    pub remember_window_frame: bool,
    pub restore_session: bool,
    pub check_updates_automatically: bool,
    pub shortcuts: BTreeMap<String, String>,
    pub recent: Vec<RecentFile>,
    pub pinned: Vec<PinnedEntry>,
    pub window_bounds: Option<WindowBoundsRecord>,
    pub last_session: Option<SessionRecord>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::ZhHans,
            theme: ThemeMode::System,
            custom_theme: String::new(),
            editor_font_size: 16,
            content_width: 860,
            sidebar_open: true,
            sidebar_width: 270,
            zoom_level: 1.0,
            spellcheck: true,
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
            export_options: ExportOptions::default(),
            custom_export_program: String::new(),
            custom_export_args: String::new(),
            pandoc_path: String::new(),
            flat_file_list: false,
            local_history: true,
            large_file_optimizations: true,
            native_title_bar: false,
            text_direction: TextDirection::Auto,
            remember_window_frame: true,
            restore_session: true,
            check_updates_automatically: false,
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
        self.zoom_level = clamp_zoom(self.zoom_level);
        if !AUTO_SAVE_DELAYS.contains(&self.auto_save_delay_ms) {
            self.auto_save_delay_ms = 1_500;
        }
        self.image_asset_folder = normalize_relative_folder(&self.image_asset_folder)
            .filter(|f| !f.is_empty() && f.chars().count() <= 120)
            .unwrap_or_else(|| "assets".to_string());
        self.custom_export_program = self.custom_export_program.chars().take(1_024).collect();
        self.custom_export_args = self.custom_export_args.chars().take(32_768).collect();
        self.pandoc_path = self.pandoc_path.chars().take(4_096).collect();
        self.image_root_path = self.image_root_path.chars().take(4_096).collect();
        self.image_root_url = self.image_root_url.chars().take(4_096).collect();
        if !is_valid_custom_theme_name(&self.custom_theme) {
            self.custom_theme.clear();
        }
        self.export_options = self.export_options.normalized();
        self.shortcuts = normalize_shortcuts(&self.shortcuts);
        self.recent.truncate(MAX_RECENT);
        dedupe_pins(&mut self.pinned);
        self
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(meta) = fs::metadata(path) else {
            return Self::with_system_language();
        };
        if !meta.is_file() || meta.len() > MAX_SETTINGS_BYTES as u64 {
            return Self::with_system_language();
        }
        let Ok(bytes) = fs::read(path) else {
            return Self::with_system_language();
        };
        let Ok(raw) = serde_json::from_slice::<Value>(&bytes) else {
            return Self::with_system_language();
        };
        Self::from_persisted_value(&raw)
    }

    fn with_system_language() -> Self {
        Self {
            language: Language::from_system_locale(),
            ..Self::default()
        }
    }

    fn from_persisted_value(raw: &Value) -> Self {
        let Some(root) = raw.as_object() else {
            return Self::with_system_language();
        };
        // Support legacy Zustand persist wrapper `{ "state": { "theme": ..., "settings": { ... } } }`.
        let merged_obj = if let Some(state) = root.get("state").and_then(Value::as_object) {
            flatten_legacy_store(state)
        } else if root.get("settings").and_then(Value::as_object).is_some() {
            flatten_legacy_store(root)
        } else {
            root.clone()
        };

        let explicit_language = merged_obj
            .get("language")
            .and_then(Value::as_str)
            .and_then(normalize_language);
        let mut sanitized = merged_obj.clone();
        if explicit_language.is_none() {
            sanitized.remove("language");
        }
        if let Some(theme_val) = merged_obj.get("theme").and_then(Value::as_str) {
            let norm = ThemeMode::normalize(theme_val);
            sanitized.insert("theme".to_string(), serde_json::to_value(norm).unwrap());
        } else {
            sanitized.remove("theme");
        }

        let mut loaded = serde_json::from_value::<Self>(Value::Object(sanitized))
            .unwrap_or_else(|_| Self::with_system_language());
        loaded.language = explicit_language.unwrap_or_else(Language::from_system_locale);
        if let Some(eo) = merged_obj.get("exportOptions") {
            loaded.export_options = normalize_export_options(eo);
        }
        if let Some(sc) = merged_obj.get("shortcuts") {
            loaded.shortcuts = normalize_shortcuts_value(Some(sc));
        }
        loaded.clamped()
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

    /// Saves `current` after merging it onto whatever is already on disk, using
    /// `baseline` (the snapshot loaded when this window opened) as the common
    /// ancestor. Top-level keys changed by this window win; keys this window did
    /// not touch keep the value another window wrote. Prevents one window from
    /// silently reverting theme, shortcuts, recent files, or pins edited in
    /// another window.
    pub fn save_merged_to(path: &Path, baseline: &Self, current: &Self) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create settings folder: {e}"))?;
        }
        let current_value =
            serde_json::to_value(current).map_err(|e| format!("Cannot encode settings: {e}"))?;
        let disk_value = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let merged = match (serde_json::to_value(baseline).ok(), disk_value) {
            (Some(baseline_value), Some(disk)) => {
                merge_settings_values(&baseline_value, &current_value, &disk)
            }
            _ => current_value,
        };
        let bytes = serde_json::to_vec_pretty(&merged)
            .map_err(|e| format!("Cannot encode settings: {e}"))?;
        write_atomic(path, &bytes)
    }

    pub fn to_trusted_tools_config(&self) -> TrustedToolsConfig {
        TrustedToolsConfig {
            pandoc_path: self.pandoc_path.clone(),
            custom_export_program: self.custom_export_program.clone(),
            custom_export_args: self.custom_export_args.clone(),
        }
    }

    pub fn sync_from_trusted_tools(&mut self, tools: &TrustedToolsConfig) {
        self.pandoc_path = tools.pandoc_path.clone();
        self.custom_export_program = tools.custom_export_program.clone();
        self.custom_export_args = tools.custom_export_args.clone();
    }
}

fn merge_settings_values(baseline: &Value, current: &Value, disk: &Value) -> Value {
    let Some(current_map) = current.as_object() else {
        return current.clone();
    };
    let Some(disk_map) = disk.as_object() else {
        return current.clone();
    };
    // Legacy wrapped 0.72 settings files are replaced by the flat schema.
    if disk_map.contains_key("state") || disk_map.contains_key("settings") {
        return current.clone();
    }
    let baseline_map = baseline.as_object();
    let mut merged = disk_map.clone();
    for (key, value) in current_map {
        let unchanged = baseline_map.and_then(|map| map.get(key)) == Some(value);
        if !unchanged {
            merged.insert(key.clone(), value.clone());
        }
    }
    Value::Object(merged)
}

fn flatten_legacy_store(state: &serde_json::Map<String, Value>) -> serde_json::Map<String, Value> {
    let mut out = state
        .get("settings")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for key in [
        "theme",
        "sidebarOpen",
        "sidebarWidth",
        "recent",
        "pinned",
        "windowBounds",
        "lastSession",
    ] {
        if let Some(val) = state.get(key) {
            out.insert(key.to_string(), val.clone());
        }
    }
    out
}

fn dedupe_pins(pinned: &mut Vec<PinnedEntry>) {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for entry in pinned.drain(..) {
        let path = entry.path.trim().to_string();
        let name = entry.name.trim().to_string();
        if path.is_empty() || name.is_empty() {
            continue;
        }
        let key = path
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_ascii_lowercase();
        if seen.insert(key) {
            kept.push(PinnedEntry {
                path,
                name,
                is_dir: entry.is_dir,
            });
            if kept.len() >= MAX_PINNED {
                break;
            }
        }
    }
    *pinned = kept;
}
