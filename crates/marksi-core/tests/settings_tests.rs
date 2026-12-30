use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use marksi_core::custom_themes::{
    find_custom_theme, import_safe_legacy_css_tokens, list_custom_themes, sanitize_custom_css,
    CustomThemePalette,
};
use marksi_core::i18n::Language;
use marksi_core::markdown::TextDirection;
use marksi_core::security::TrustedToolsConfig;
use marksi_core::settings::{
    clamp_zoom, conflict_label, default_shortcuts, event_to_shortcut, is_valid_binding,
    normalize_export_options, normalize_shortcuts, parse_settings_json, serialize_settings,
    shortcut_for_event, step_zoom, zoom_percent, AppSettings, ExportOptions, ExportProfile,
    ResolvedTheme, ShortcutKeyEvent, ThemeMode, ViewMode, MAX_SETTINGS_BYTES, SHORTCUT_DEFINITIONS,
    ZOOM_MAX, ZOOM_MIN,
};
use serde_json::json;

#[test]
fn settings_defaults_match_original_main() {
    let s = AppSettings::default();
    assert_eq!(s.language, Language::ZhHans);
    assert_eq!(s.theme, ThemeMode::System);
    assert_eq!(s.editor_font_size, 16);
    assert_eq!(s.content_width, 860);
    assert_eq!(s.sidebar_width, 270);
    assert!(s.sidebar_open);
    assert_eq!(s.zoom_level, 1.0);
    assert!(s.spellcheck);
    assert!(!s.auto_save);
    assert_eq!(s.auto_save_delay_ms, 1_500);
    assert_eq!(s.image_asset_folder, "assets");
    assert!(!s.focus_mode);
    assert!(!s.typewriter_mode);
    assert!(!s.read_only_mode);
    assert!(s.auto_pair);
    assert!(!s.smart_punctuation);
    assert!(s.emoji_autocomplete);
    assert!(s.strict_mode);
    assert!(!s.render_raw_html);
    assert_eq!(s.export_options, ExportOptions::default());
    assert_eq!(s.custom_export_program, "");
    assert_eq!(s.custom_export_args, "");
    assert_eq!(s.pandoc_path, "");
    assert!(!s.load_remote_images);
    assert_eq!(s.image_root_path, "");
    assert_eq!(s.image_root_url, "");
    assert!(!s.flat_file_list);
    assert!(s.local_history);
    assert!(s.large_file_optimizations);
    assert!(!s.native_title_bar);
    assert_eq!(s.text_direction, TextDirection::Auto);
    assert!(s.remember_window_frame);
    assert!(s.restore_session);
    assert!(!s.check_updates_automatically);
    assert_eq!(s.custom_theme, "");
    assert_eq!(s.shortcuts.len(), 23);
    assert_eq!(
        s.shortcuts.get("copyMarkdown").map(String::as_str),
        Some("Ctrl+Alt+C")
    );
    assert!(!s.shortcuts.contains_key("commandPalette"));
    assert!(!s.shortcuts.contains_key("toggleSplit"));
}

#[test]
fn theme_view_mode_and_zoom_match_main() {
    assert_eq!(ThemeMode::System.resolve(true), ResolvedTheme::Dark);
    assert_eq!(ThemeMode::System.resolve(false), ResolvedTheme::Light);
    assert_eq!(ThemeMode::System.next_theme(true), ResolvedTheme::Light);
    assert_eq!(ThemeMode::System.next_theme(false), ResolvedTheme::Dark);
    assert_eq!(ThemeMode::Sepia.next_theme(false), ResolvedTheme::Dark);
    assert_eq!(ThemeMode::Contrast.next_theme(true), ResolvedTheme::Light);
    assert!(ResolvedTheme::Dark.is_dark());
    assert!(ResolvedTheme::Contrast.is_dark());
    assert!(!ResolvedTheme::Sepia.is_dark());
    assert_eq!(ResolvedTheme::Light.theme_color(), "#fbfbfa");
    assert_eq!(ResolvedTheme::Dark.theme_color(), "#1d2024");
    assert_eq!(ResolvedTheme::Sepia.theme_color(), "#f4ecd8");
    assert_eq!(ResolvedTheme::Contrast.theme_color(), "#000000");
    assert_eq!(ThemeMode::normalize("solarized"), ThemeMode::System);

    assert_eq!(ViewMode::default(), ViewMode::Preview);
    assert_eq!(ViewMode::Preview.toggle(), ViewMode::Source);
    assert_eq!(ViewMode::Source.toggle(), ViewMode::Preview);
    assert_eq!(ViewMode::Reading.toggle(), ViewMode::Source);
    assert_eq!(ViewMode::normalize("reading"), ViewMode::Reading);
    assert_eq!(ViewMode::normalize("other"), ViewMode::Preview);

    assert_eq!(clamp_zoom(0.2), ZOOM_MIN);
    assert_eq!(clamp_zoom(3.0), ZOOM_MAX);
    assert_eq!(clamp_zoom(1.04), 1.04);
    assert_eq!(clamp_zoom(f32::NAN), 1.0);
    assert_eq!(step_zoom(1.0, 1), 1.1);
    assert_eq!(step_zoom(1.0, -1), 0.9);
    assert_eq!(step_zoom(ZOOM_MAX, 1), ZOOM_MAX);
    assert_eq!(zoom_percent(1.25), 125);
}

#[test]
fn export_options_normalize_and_page_css() {
    let invalid = normalize_export_options(&json!({
        "profile": "unknown",
        "pageSize": "a0",
        "orientation": "diagonal",
        "margin": "huge",
        "useFrontMatter": "yes"
    }));
    assert_eq!(invalid, ExportOptions::default());

    let demoted = normalize_export_options(&json!({
        "profile": "document",
        "margin": "wide"
    }));
    assert_eq!(demoted.profile, ExportProfile::Custom);
    assert_eq!(demoted.margin, "wide");

    let ctrl = normalize_export_options(&json!({
        "header": format!("A\nB\tC{}", "x".repeat(300)),
        "footer": "{page}\r\n{pages}"
    }));
    assert!(ctrl.header.starts_with("A B C"));
    assert_eq!(ctrl.header.chars().count(), 120);
    assert_eq!(ctrl.footer, "{page}  {pages}");

    let css = ExportOptions {
        profile: ExportProfile::Print,
        header: "{title} · Draft".to_string(),
        footer: "Page {page} of {pages}".to_string(),
        ..ExportOptions::preset(ExportProfile::Print)
    }
    .page_css(r#"A "quoted" \ title"#);
    assert!(css.contains(r#"content: "A \"quoted\" \\ title" "· Draft";"#));
    assert!(css.contains(r#"content: "Page" counter(page) "of" counter(pages);"#));
    assert!(css.contains("@top-center"));
    assert!(css.contains("@bottom-center"));
}

#[test]
fn shortcuts_normalization_events_and_conflicts() {
    let defs: HashSet<&str> = SHORTCUT_DEFINITIONS
        .iter()
        .map(|d| d.default_binding)
        .collect();
    assert_eq!(defs.len(), SHORTCUT_DEFINITIONS.len());
    assert_eq!(SHORTCUT_DEFINITIONS.len(), 23);

    let ev = |key, alt, shift| ShortcutKeyEvent {
        key,
        ctrl: true,
        meta: false,
        alt,
        shift,
    };
    assert_eq!(
        event_to_shortcut(&ev("n", false, false)).as_deref(),
        Some("Ctrl+N")
    );
    assert_eq!(
        event_to_shortcut(&ev("N", false, true)).as_deref(),
        Some("Ctrl+Shift+N")
    );
    assert_eq!(
        event_to_shortcut(&ev("+", true, false)).as_deref(),
        Some("Ctrl+Alt+=")
    );
    assert_eq!(
        event_to_shortcut(&ev(" ", false, true)).as_deref(),
        Some("Ctrl+Shift+Space")
    );
    assert_eq!(event_to_shortcut(&ev("Control", false, false)), None);

    assert!(is_valid_binding(""));
    assert!(is_valid_binding("Ctrl+Alt+Shift+N"));
    assert!(!is_valid_binding("Shift+N"));
    assert!(!is_valid_binding("Ctrl+Ctrl+N"));
    assert!(!is_valid_binding("Ctrl+"));

    let mut raw = BTreeMap::new();
    raw.insert("new".into(), "Shift+N".into());
    raw.insert("open".into(), "Ctrl+S".into());
    raw.insert("save".into(), "Ctrl+S".into());
    let norm = normalize_shortcuts(&raw);
    assert_eq!(norm.get("new").map(String::as_str), Some("Ctrl+N"));
    assert_eq!(norm.get("open").map(String::as_str), Some("Ctrl+S"));
    assert_eq!(norm.get("save").map(String::as_str), Some(""));

    let defaults = default_shortcuts();
    assert_eq!(
        shortcut_for_event(&defaults, &ev("n", false, false)),
        Some("new")
    );
    assert_eq!(
        conflict_label(&defaults, "new", "Ctrl+O"),
        Some("Open file")
    );
    assert_eq!(conflict_label(&defaults, "new", ""), None);
}

#[test]
fn settings_json_roundtrip_validation_and_security() {
    let defaults = AppSettings::default();
    let json_text = serialize_settings(&defaults);
    let parsed = parse_settings_json(&json_text, &defaults).expect("round-trip");
    assert!(
        parsed.warnings.is_empty(),
        "warnings: {:?}",
        parsed.warnings
    );
    assert_eq!(parsed.settings.language, defaults.language);
    assert_eq!(parsed.settings.shortcuts, defaults.shortcuts);

    let partial = parse_settings_json(
        r#"{
            "language": "zh-TW",
            "editorFontSize": 18,
            "contentWidth": 900,
            "autoSaveDelayMs": 3000,
            "imageAssetFolder": "media/images",
            "textDirection": "rtl",
            "theme": "dark"
        }"#,
        &defaults,
    )
    .expect("partial");
    assert_eq!(partial.settings.language, Language::ZhHant);
    assert_eq!(partial.settings.editor_font_size, 18);
    assert_eq!(partial.settings.text_direction, TextDirection::Rtl);
    assert!(partial
        .warnings
        .iter()
        .any(|w| w == "Unknown setting ignored: theme"));

    let bad = parse_settings_json(
        r#"{
            "language": "fr",
            "editorFontSize": 40,
            "zoomLevel": 4,
            "autoSaveDelayMs": 123,
            "imageAssetFolder": "../outside",
            "spellcheck": "yes",
            "customExportProgram": "cmd.exe",
            "pandocPath": "\\\\attacker\\share\\pandoc.exe"
        }"#,
        &defaults,
    )
    .expect("bad fields handled with warnings");
    assert_eq!(bad.settings.zoom_level, ZOOM_MAX);
    assert_eq!(bad.settings.custom_export_program, "");
    assert_eq!(bad.settings.pandoc_path, "");
    assert!(bad
        .warnings
        .iter()
        .any(|w| w.contains("customExportProgram rejected")));
    assert!(bad
        .warnings
        .iter()
        .any(|w| w.contains("pandocPath rejected")));

    assert!(parse_settings_json("{", &defaults)
        .unwrap_err()
        .contains("Invalid JSON"));
    assert!(parse_settings_json("[]", &defaults)
        .unwrap_err()
        .contains("JSON object"));
    let oversized = " ".repeat(MAX_SETTINGS_BYTES + 1);
    assert!(parse_settings_json(&oversized, &defaults).is_err());
}

#[test]
fn settings_load_from_backward_compatibility_and_trusted_tools_sync() {
    let dir = tempfile::tempdir().expect("tempdir");

    let legacy_path = dir.path().join("legacy.json");
    fs::write(
        &legacy_path,
        r#"{
            "state": {
                "theme": "sepia",
                "sidebarOpen": false,
                "settings": {
                    "language": "zh-CN",
                    "spellcheck": false,
                    "largeFileOptimizations": false,
                    "textDirection": "rtl"
                }
            }
        }"#,
    )
    .unwrap();
    let loaded = AppSettings::load_from(&legacy_path);
    assert_eq!(loaded.theme, ThemeMode::Sepia);
    assert!(!loaded.sidebar_open);
    assert_eq!(loaded.language, Language::ZhHans);
    assert!(!loaded.spellcheck);
    assert!(!loaded.large_file_optimizations);
    assert_eq!(loaded.text_direction, TextDirection::Rtl);

    let v073_path = dir.path().join("v073.json");
    fs::write(
        &v073_path,
        r#"{
            "language": "en",
            "textDirection": "Ltr",
            "showLineNumbersInCode": true,
            "lastSession": { "activeTab": "/notes/a.md", "viewMode": "reading" }
        }"#,
    )
    .unwrap();
    let loaded_v073 = AppSettings::load_from(&v073_path);
    assert_eq!(loaded_v073.language, Language::En);
    assert_eq!(loaded_v073.text_direction, TextDirection::Ltr);
    let sess = loaded_v073.last_session.expect("session");
    assert_eq!(sess.document_path.as_deref(), Some("/notes/a.md"));
    assert_eq!(sess.view_mode, ViewMode::Reading);

    let mut synced = AppSettings::default();
    let tools = TrustedToolsConfig {
        pandoc_path: "pandoc".into(),
        custom_export_program: "wkhtmltopdf".into(),
        custom_export_args: "{input}\nout.pdf".into(),
    };
    synced.sync_from_trusted_tools(&tools);
    assert_eq!(synced.to_trusted_tools_config(), tools);
}

#[test]
fn custom_themes_sanitization_and_token_import() {
    let ok = sanitize_custom_css(
        ":root { --accent: #123456; } .markdown-body { background-image: url(data:image/png;base64,AA==); }",
    );
    assert_eq!(ok.blocked, 0);
    assert!(ok.css.contains("--accent: #123456"));

    let remote = sanitize_custom_css(
        r#"
      @import url("https://example.com/theme.css");
      @import "https://example.com/other.css";
      body {
        background: url(https://example.com/a.png);
        mask: url( '//example.com/b.svg' );
        cursor: url(file:///C:/secret.cur), auto;
        background-image: image-set("https://example.com/c.png" 1x);
      }
    "#,
    );
    assert!(!remote.css.contains("https://"));
    assert!(!remote.css.contains("file:"));
    assert!(!remote.css.contains("@import"));
    assert_eq!(remote.blocked, 6);

    let legacy = sanitize_custom_css(
        "a { behavior: url(x.htc); -moz-binding: url(x.xml); width: expression(alert(1)); }",
    );
    assert_eq!(legacy.blocked, 5);

    let escaped = sanitize_custom_css(
        r#"@\69mport url("https://evil.example/x.css"); a { background: \75rl(https://evil.example/t.png); }"#,
    );
    assert!(!escaped.css.contains("https://"));
    assert!(escaped.blocked >= 2);

    let commented = sanitize_custom_css("/* url(https://example.com) */ body { color: red; }");
    assert_eq!(commented.blocked, 0);

    let single_line = import_safe_legacy_css_tokens(
        Path::new("ocean.css"),
        "/* --bg: #000000; */ :root { --bg: #14161a; --accent: #78c6b5; }",
    )
    .expect("single-line css");
    assert_eq!(single_line.bg, "#14161a");
    assert_eq!(single_line.accent, "#78c6b5");
    assert!(single_line.dark);

    let dir = tempfile::tempdir().expect("themes dir");
    fs::write(
        dir.path().join("ocean.css"),
        ":root { --bg: #fbfbfa; --accent: #2f6f62; }",
    )
    .unwrap();
    let themes = list_custom_themes(dir.path());
    assert!(find_custom_theme(&themes, "ocean.css").is_some());
    assert!(find_custom_theme(&themes, "Ocean.css").is_none());
    assert!(CustomThemePalette::eq(&themes[0], &themes[0]));
}

#[test]
fn merged_settings_save_preserves_other_window_changes() {
    let dir = tempfile::tempdir().expect("settings dir");
    let path = dir.path().join("settings.json");
    let baseline = AppSettings::default();
    baseline.save_to(&path).expect("seed settings");

    // Window A changes the theme and saves.
    let mut window_a = baseline.clone();
    window_a.theme = ThemeMode::Dark;
    AppSettings::save_merged_to(&path, &baseline, &window_a).expect("window a save");

    // Window B opened before A's change, edits recent files, and saves.
    let mut window_b = baseline.clone();
    window_b.recent.insert(
        0,
        marksi_core::settings::RecentFile {
            path: "C:/notes/guide.md".into(),
            name: "guide.md".into(),
            last_opened: 42,
        },
    );
    AppSettings::save_merged_to(&path, &baseline, &window_b).expect("window b save");

    let merged = AppSettings::load_from(&path);
    assert_eq!(merged.theme, ThemeMode::Dark, "theme from window A kept");
    assert_eq!(
        merged.recent[0].path, "C:/notes/guide.md",
        "recent list from window B kept"
    );
    assert_eq!(merged.language, baseline.language);
}
