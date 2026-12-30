use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::i18n::{normalize_language, Language};
use crate::markdown::TextDirection;
use crate::security::TrustedToolsConfig;
use crate::settings::{
    clamp_zoom, normalize_export_options, AppSettings, ExportOptions, ZOOM_MAX, ZOOM_MIN,
};
use crate::settings_shortcuts::normalize_shortcuts_value;

/// Maximum serialized settings JSON size (1 MiB) to enforce bounded parsing.
pub const MAX_SETTINGS_BYTES: usize = 1024 * 1024;

pub const AUTO_SAVE_DELAYS: [u64; 4] = [800, 1500, 3000, 5000];

pub const SETTING_KEYS: [&str; 33] = [
    "language",
    "editorFontSize",
    "contentWidth",
    "zoomLevel",
    "spellcheck",
    "autoSave",
    "autoSaveDelayMs",
    "imageAssetFolder",
    "focusMode",
    "typewriterMode",
    "readOnlyMode",
    "autoPair",
    "smartPunctuation",
    "emojiAutocomplete",
    "strictMode",
    "renderRawHtml",
    "exportOptions",
    "customExportProgram",
    "customExportArgs",
    "pandocPath",
    "loadRemoteImages",
    "imageRootPath",
    "imageRootUrl",
    "flatFileList",
    "localHistory",
    "largeFileOptimizations",
    "nativeTitleBar",
    "textDirection",
    "rememberWindowFrame",
    "restoreSession",
    "checkUpdatesAutomatically",
    "customTheme",
    "shortcuts",
];

#[derive(Debug, Clone)]
pub struct SettingsParseResult {
    pub settings: AppSettings,
    pub warnings: Vec<String>,
}

/// Returns a workspace-relative folder path, an empty string for the root, or
/// `None` when the input attempts drive paths, control chars, or `..` traversal.
pub fn normalize_relative_folder(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Some(String::new());
    }
    let bytes = trimmed.as_bytes();
    if (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
        || trimmed.chars().any(|c| (c as u32) <= 0x1f)
    {
        return None;
    }
    let normalized = trimmed.replace('\\', "/");
    let mut cleaned = Vec::new();
    for segment in normalized.split('/') {
        let value = segment.trim();
        if value.is_empty() || value == "." {
            continue;
        }
        if value == ".." || value.contains(':') {
            return None;
        }
        cleaned.push(value);
    }
    Some(cleaned.join("/"))
}

pub(crate) fn is_valid_custom_theme_name(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }
    if name.chars().count() > 128
        || name.chars().any(|c| (c as u32) <= 0x1f || c == '\u{7f}')
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
    {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".css") || lower.ends_with(".json")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SerializableSettings<'a> {
    language: Language,
    editor_font_size: u16,
    content_width: u16,
    zoom_level: f32,
    spellcheck: bool,
    auto_save: bool,
    auto_save_delay_ms: u64,
    image_asset_folder: &'a str,
    focus_mode: bool,
    typewriter_mode: bool,
    read_only_mode: bool,
    auto_pair: bool,
    smart_punctuation: bool,
    emoji_autocomplete: bool,
    strict_mode: bool,
    render_raw_html: bool,
    export_options: &'a ExportOptions,
    custom_export_program: &'a str,
    custom_export_args: &'a str,
    pandoc_path: &'a str,
    load_remote_images: bool,
    image_root_path: &'a str,
    image_root_url: &'a str,
    flat_file_list: bool,
    local_history: bool,
    large_file_optimizations: bool,
    native_title_bar: bool,
    text_direction: &'static str,
    remember_window_frame: bool,
    restore_session: bool,
    check_updates_automatically: bool,
    custom_theme: &'a str,
    shortcuts: &'a BTreeMap<String, String>,
}

/// Serializes the 33 user-editable settings matching `main:src/lib/settingsJson.ts`.
pub fn serialize_settings(settings: &AppSettings) -> String {
    let view = SerializableSettings {
        language: settings.language,
        editor_font_size: settings.editor_font_size,
        content_width: settings.content_width,
        zoom_level: settings.zoom_level,
        spellcheck: settings.spellcheck,
        auto_save: settings.auto_save,
        auto_save_delay_ms: settings.auto_save_delay_ms,
        image_asset_folder: &settings.image_asset_folder,
        focus_mode: settings.focus_mode,
        typewriter_mode: settings.typewriter_mode,
        read_only_mode: settings.read_only_mode,
        auto_pair: settings.auto_pair,
        smart_punctuation: settings.smart_punctuation,
        emoji_autocomplete: settings.emoji_autocomplete,
        strict_mode: settings.strict_mode,
        render_raw_html: settings.render_raw_html,
        export_options: &settings.export_options,
        custom_export_program: &settings.custom_export_program,
        custom_export_args: &settings.custom_export_args,
        pandoc_path: &settings.pandoc_path,
        load_remote_images: settings.load_remote_images,
        image_root_path: &settings.image_root_path,
        image_root_url: &settings.image_root_url,
        flat_file_list: settings.flat_file_list,
        local_history: settings.local_history,
        large_file_optimizations: settings.large_file_optimizations,
        native_title_bar: settings.native_title_bar,
        text_direction: text_direction_as_str(settings.text_direction),
        remember_window_frame: settings.remember_window_frame,
        restore_session: settings.restore_session,
        check_updates_automatically: settings.check_updates_automatically,
        custom_theme: &settings.custom_theme,
        shortcuts: &settings.shortcuts,
    };
    serde_json::to_string_pretty(&view).unwrap_or_else(|_| "{}".to_string())
}

pub(crate) fn text_direction_as_str(dir: TextDirection) -> &'static str {
    match dir {
        TextDirection::Auto => "auto",
        TextDirection::Ltr => "ltr",
        TextDirection::Rtl => "rtl",
    }
}

pub(crate) fn clean_text(value: &Value, fallback: &str, limit: usize) -> String {
    let Some(raw) = value.as_str() else {
        return fallback.to_string();
    };
    raw.chars()
        .map(|c| {
            if (c as u32) <= 0x1f || c == '\u{7f}' {
                ' '
            } else {
                c
            }
        })
        .take(limit)
        .collect()
}

fn clean_multiline_args(value: &Value, fallback: &str, limit: usize) -> String {
    let Some(raw) = value.as_str() else {
        return fallback.to_string();
    };
    raw.replace("\r\n", "\n")
        .chars()
        .map(|c| {
            if c == '\n' {
                '\n'
            } else if (c as u32) <= 0x1f || c == '\u{7f}' {
                ' '
            } else {
                c
            }
        })
        .take(limit)
        .collect()
}

fn integer_in_range(value: &Value, min: i64, max: i64) -> Option<i64> {
    let n = value.as_i64()?;
    if n >= min && n <= max {
        Some(n)
    } else {
        None
    }
}

/// Validates and merges a raw JSON document into `current` settings, matching
/// `main:src/lib/settingsJson.ts` plus bounded size & trusted-tool validation.
pub fn parse_settings_json(
    text: &str,
    current: &AppSettings,
) -> Result<SettingsParseResult, String> {
    if text.len() > MAX_SETTINGS_BYTES {
        return Err("Settings JSON exceeds maximum allowed size.".to_string());
    }
    let parsed: Value =
        serde_json::from_str(text).map_err(|error| format!("Invalid JSON: {error}"))?;
    let Some(input) = parsed.as_object() else {
        return Err("Settings must be a JSON object.".to_string());
    };

    let mut warnings = Vec::new();
    for key in input.keys() {
        if !SETTING_KEYS.contains(&key.as_str()) {
            warnings.push(format!("Unknown setting ignored: {key}"));
        }
    }

    let mut settings = current.clone();

    if let Some(v) = input.get("language") {
        if let Some(lang) = v.as_str().and_then(normalize_language) {
            settings.language = lang;
        } else {
            warnings.push("language must be \"zh-Hans\", \"zh-Hant\", or \"en\".".to_string());
        }
    }

    if let Some(v) = input.get("editorFontSize") {
        if let Some(n) = integer_in_range(v, 14, 22) {
            settings.editor_font_size = n as u16;
        } else {
            warnings.push("editorFontSize must be an integer from 14 to 22.".to_string());
        }
    }

    if let Some(v) = input.get("contentWidth") {
        if let Some(n) = integer_in_range(v, 680, 1100) {
            settings.content_width = n as u16;
        } else {
            warnings.push("contentWidth must be an integer from 680 to 1100.".to_string());
        }
    }

    if let Some(v) = input.get("zoomLevel") {
        if let Some(raw) = v.as_f64().filter(|n| n.is_finite()) {
            let zoom = clamp_zoom(raw as f32);
            let rounded_raw = (raw * 100.0).round() / 100.0;
            if ((zoom as f64) - rounded_raw).abs() > 1e-5 {
                warnings.push(format!("zoomLevel was clamped to {ZOOM_MIN}–{ZOOM_MAX}."));
            }
            settings.zoom_level = zoom;
        } else {
            warnings.push("zoomLevel must be a number.".to_string());
        }
    }

    apply_boolean_fields(input, &mut settings, &mut warnings);

    if let Some(v) = input.get("textDirection") {
        match v.as_str() {
            Some("auto") => settings.text_direction = TextDirection::Auto,
            Some("ltr") => settings.text_direction = TextDirection::Ltr,
            Some("rtl") => settings.text_direction = TextDirection::Rtl,
            _ => warnings.push("textDirection must be \"auto\", \"ltr\", or \"rtl\".".to_string()),
        }
    }

    if let Some(v) = input.get("autoSaveDelayMs") {
        if let Some(ms) = v.as_u64().filter(|n| AUTO_SAVE_DELAYS.contains(n)) {
            settings.auto_save_delay_ms = ms;
        } else {
            warnings.push("autoSaveDelayMs must be one of 800, 1500, 3000, 5000.".to_string());
        }
    }

    if let Some(v) = input.get("imageAssetFolder") {
        let folder = v.as_str().and_then(normalize_relative_folder);
        match folder {
            Some(ref f) if !f.is_empty() && f.chars().count() <= 120 => {
                settings.image_asset_folder = f.clone();
            }
            _ => warnings.push(
                "imageAssetFolder must be a non-empty relative folder inside the document."
                    .to_string(),
            ),
        }
    }

    if let Some(v) = input.get("customExportProgram") {
        let cleaned = clean_text(v, &current.custom_export_program, 1_000);
        if cleaned.trim().is_empty() {
            settings.custom_export_program = cleaned;
        } else if let Err(reason) = TrustedToolsConfig::validate_command(&cleaned, &[]) {
            warnings.push(format!("customExportProgram rejected: {reason}"));
        } else {
            settings.custom_export_program = cleaned;
        }
    }

    if let Some(v) = input.get("customExportArgs") {
        settings.custom_export_args = clean_multiline_args(v, &current.custom_export_args, 4_000);
    }

    if let Some(v) = input.get("pandocPath") {
        let cleaned = clean_text(v, &current.pandoc_path, 1_000);
        if cleaned.trim().is_empty() {
            settings.pandoc_path = cleaned;
        } else if let Err(reason) = TrustedToolsConfig::validate_command(&cleaned, &[]) {
            warnings.push(format!("pandocPath rejected: {reason}"));
        } else {
            settings.pandoc_path = cleaned;
        }
    }

    if let Some(v) = input.get("imageRootPath") {
        settings.image_root_path = clean_text(v, &current.image_root_path, 1_000);
    }

    if let Some(v) = input.get("imageRootUrl") {
        settings.image_root_url = clean_text(v, &current.image_root_url, 2_000);
    }

    if let Some(v) = input.get("customTheme") {
        if let Some(name) = v.as_str().filter(|s| is_valid_custom_theme_name(s)) {
            settings.custom_theme = name.to_string();
        } else {
            warnings.push("customTheme must be an empty string or a .css file name.".to_string());
        }
    }

    if let Some(v) = input.get("exportOptions") {
        if let Some(patch) = v.as_object() {
            let mut merged = serde_json::to_value(&current.export_options)
                .ok()
                .and_then(|val| val.as_object().cloned())
                .unwrap_or_default();
            for (k, val) in patch {
                merged.insert(k.clone(), val.clone());
            }
            settings.export_options = normalize_export_options(&Value::Object(merged));
        } else {
            warnings.push("exportOptions must be a JSON object.".to_string());
        }
    }

    if let Some(v) = input.get("shortcuts") {
        if v.is_object() {
            settings.shortcuts = normalize_shortcuts_value(Some(v));
        } else {
            warnings.push("shortcuts must be a JSON object.".to_string());
        }
    }

    Ok(SettingsParseResult { settings, warnings })
}

fn apply_boolean_fields(
    input: &serde_json::Map<String, Value>,
    settings: &mut AppSettings,
    warnings: &mut Vec<String>,
) {
    let mut apply = |key: &str, slot: &mut bool| {
        if let Some(v) = input.get(key) {
            if let Some(b) = v.as_bool() {
                *slot = b;
            } else {
                warnings.push(format!("{key} must be true or false."));
            }
        }
    };
    apply("spellcheck", &mut settings.spellcheck);
    apply("autoSave", &mut settings.auto_save);
    apply("focusMode", &mut settings.focus_mode);
    apply("typewriterMode", &mut settings.typewriter_mode);
    apply("readOnlyMode", &mut settings.read_only_mode);
    apply("autoPair", &mut settings.auto_pair);
    apply("smartPunctuation", &mut settings.smart_punctuation);
    apply("emojiAutocomplete", &mut settings.emoji_autocomplete);
    apply("strictMode", &mut settings.strict_mode);
    apply("renderRawHtml", &mut settings.render_raw_html);
    apply("loadRemoteImages", &mut settings.load_remote_images);
    apply("flatFileList", &mut settings.flat_file_list);
    apply("localHistory", &mut settings.local_history);
    apply(
        "largeFileOptimizations",
        &mut settings.large_file_optimizations,
    );
    apply("nativeTitleBar", &mut settings.native_title_bar);
    apply("rememberWindowFrame", &mut settings.remember_window_frame);
    apply("restoreSession", &mut settings.restore_session);
    apply(
        "checkUpdatesAutomatically",
        &mut settings.check_updates_automatically,
    );
}
