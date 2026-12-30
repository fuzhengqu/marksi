use std::fs;

use gpui::{EntityInputHandler, TestAppContext, VisualTestContext};
use marksi_core::custom_themes::CustomThemePalette;
use marksi_core::document::{LineEnding, Selection};
use marksi_core::i18n::Language;
use marksi_core::settings::{ResolvedTheme, ThemeMode};

use crate::actions::bind_default_keys;
use crate::app_state::StudioApp;
use crate::shell::menu_items::{build_section_rows, MenuRow};
use crate::tab_state::{MenuSection, SearchScope, SidebarTab, ViewMode};
use crate::theme::{
    hex, StudioPalette, CONTENT_WIDTH_DEFAULT, EDITOR_FONT_SIZE_DEFAULT, SIDEBAR_WIDTH_DEFAULT,
    STATUSBAR_HEIGHT, TITLEBAR_HEIGHT,
};

fn item_ids(rows: &[MenuRow]) -> Vec<&'static str> {
    rows.iter()
        .filter_map(|row| match row {
            MenuRow::Item { id, .. } => Some(*id),
            MenuRow::Separator => None,
        })
        .collect()
}

#[gpui::test]
fn ui_1_original_shell_boot_single_doc_titlebar_and_statusbar(cx: &mut TestAppContext) {
    cx.update(bind_default_keys);
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let studio = window.root(&mut vcx).expect("root entity");

    studio.update_in(&mut vcx, |app, window, _cx| {
        // Exact original layout dimensions
        assert_eq!(TITLEBAR_HEIGHT, 38.0);
        assert_eq!(STATUSBAR_HEIGHT, 30.0);
        assert_eq!(SIDEBAR_WIDTH_DEFAULT, 270.0);
        assert_eq!(CONTENT_WIDTH_DEFAULT, 860.0);
        assert_eq!(EDITOR_FONT_SIZE_DEFAULT, 16.0);

        // Single-document-per-window model, empty untitled boot in LivePreview (no welcome page)
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(app.view_mode, ViewMode::LivePreview);
        assert!(!app.menu_open);
        assert!(app.active_menu.is_none());
        assert!(!app.settings.native_title_bar);

        // Title bar dirty tracking & native window title format
        app.new_document();
        assert_eq!(app.doc().text(), "");
        assert!(!app.doc().is_dirty());
        let clean_title = app.window_title_text();
        assert!(clean_title.ends_with(" — MarkSI"));
        assert!(!clean_title.contains(" *"));

        app.doc_mut()
            .buffer
            .insert_at_all_cursors("# Title\n\nBody");
        assert!(app.doc().is_dirty());
        assert!(app.window_title_text().contains(" * — MarkSI"));

        // Statusbar state: encoding, EOL toggle, counts, cursor position
        assert_eq!(app.doc().encoding, "UTF-8");
        assert_eq!(app.doc().line_ending, LineEnding::Lf);
        app.toggle_line_ending();
        assert_eq!(app.doc().line_ending, LineEnding::Crlf);
        let stats = app.doc().full_stats();
        assert!(stats.words >= 2);
        assert!(stats.chars >= 10);
        let (line, col) = app.doc().active_line_col();
        assert_eq!(line, 3);
        assert_eq!(col, 5);

        // Light/dark theme toggle exits System mode and flips resolved appearance
        app.settings.theme = ThemeMode::Light;
        app.toggle_theme(window);
        assert_eq!(app.settings.theme, ThemeMode::Dark);
        app.toggle_theme(window);
        assert_eq!(app.settings.theme, ThemeMode::Light);
    });
}

#[gpui::test]
fn ui_2_menu_overlay_sections_exact_items_and_states(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let studio = window.root(&mut vcx).expect("root entity");

    studio.update_in(&mut vcx, |app, window, _cx| {
        app.new_document();
        app.workspace_root = None;
        let pal = app.palette(window);

        // Exact 5 sections: File, Edit, Format, View, Help
        let file_rows = build_section_rows(app, &pal, MenuSection::File);
        let file_ids = item_ids(&file_rows);
        assert_eq!(
            file_ids,
            vec![
                "new",
                "new_window",
                "open",
                "open_folder",
                "quick_open",
                "search_workspace",
                "clear_recent",
                "save",
                "save_as",
                "history",
                "encoding",
                "export",
                "export_image",
                "pandoc_export",
                "pandoc_import",
                "print",
                "settings",
                "quit",
            ]
        );
        // History and Encoding disabled when document has no path
        for row in &file_rows {
            if let MenuRow::Item { id, disabled, .. } = row {
                if *id == "history" || *id == "encoding" {
                    assert!(*disabled, "{id} must be disabled without doc path");
                }
            }
        }

        let edit_rows = build_section_rows(app, &pal, MenuSection::Edit);
        assert_eq!(
            item_ids(&edit_rows),
            vec!["copy_markdown", "copy_html", "copy_text"]
        );

        let format_rows = build_section_rows(app, &pal, MenuSection::Format);
        assert_eq!(
            item_ids(&format_rows),
            vec![
                "bold",
                "italic",
                "strikethrough",
                "inline_code",
                "link",
                "insert_image"
            ]
        );

        let view_rows = build_section_rows(app, &pal, MenuSection::View);
        assert_eq!(
            item_ids(&view_rows),
            vec![
                "toggle_view",
                "reading_view",
                "toggle_sidebar",
                "toggle_theme",
                "fullscreen",
                "always_on_top",
                "focus_mode",
                "typewriter_mode",
                "read_only",
                "zoom_in",
                "zoom_out",
                "zoom_reset",
            ]
        );

        let help_rows = build_section_rows(app, &pal, MenuSection::Help);
        assert_eq!(item_ids(&help_rows), vec!["check_updates", "about"]);

        // Read-only mode disables all Format items
        app.settings.read_only_mode = true;
        let ro_format = build_section_rows(app, &pal, MenuSection::Format);
        assert!(ro_format.iter().all(|r| match r {
            MenuRow::Item { disabled, .. } => *disabled,
            MenuRow::Separator => true,
        }));
    });
}

#[gpui::test]
fn ui_3_sidebar_has_exactly_three_tabs_files_outline_search(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("ws");
    let note = dir.path().join("guide.md");
    fs::write(
        &note,
        "# Main Heading\n\n## Section One\n\nSearchable keyword here.\n",
    )
    .expect("write note");

    let window = cx.add_window(|_window, cx| StudioApp::new(Some(dir.path().to_path_buf()), cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        // Exhaustive match proves SidebarTab has ONLY Files, Outline, Search
        let all_tabs = [SidebarTab::Files, SidebarTab::Outline, SidebarTab::Search];
        for tab in all_tabs {
            app.sidebar_tab = tab;
            let name = match app.sidebar_tab {
                SidebarTab::Files => "files",
                SidebarTab::Outline => "outline",
                SidebarTab::Search => "search",
            };
            assert!(!name.is_empty());
        }

        // Open file & verify Outline + Search panels
        app.open_file_path(&note).expect("open guide.md");
        let outline = app.doc().outline(app.settings.strict_mode);
        assert_eq!(outline.len(), 2);
        assert_eq!(outline[0].level, 1);
        assert_eq!(outline[0].text, "Main Heading");
        assert_eq!(outline[1].level, 2);
        assert_eq!(outline[1].text, "Section One");

        // Workspace search scope + case toggle
        app.search_scope = SearchScope::Workspace;
        app.sidebar_search_query = "searchable".to_string();
        app.sidebar_search_case = false;
        app.run_workspace_search();
        assert_eq!(app.workspace_search_hits.len(), 1);

        app.sidebar_search_case = true;
        app.run_workspace_search();
        assert!(app.workspace_search_hits.is_empty());
    });
}

#[gpui::test]
fn ui_4_three_view_modes_and_scroll_anchor_preservation(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        let mut doc = String::new();
        for n in 1..=30 {
            doc.push_str(&format!("Line {n}\n"));
        }
        app.doc_mut().buffer.set_text(&doc);
        app.doc_mut().jump_to_line(18);
        assert_eq!(app.doc().scroll_anchor_line, 18);

        // Exhaustive 3 modes: LivePreview <-> Source <-> Reading
        app.set_view_mode(ViewMode::Source);
        assert_eq!(app.view_mode, ViewMode::Source);
        assert_eq!(app.doc().scroll_anchor_line, 18);
        let source_y: f32 = app.editor_ui.editor_scroll.offset().y.into();
        assert!(
            source_y < -400.0,
            "Source view scrolled to anchor: {source_y}"
        );
        assert_eq!(app.view_mode.toggle_source_preview(), ViewMode::LivePreview);

        app.set_view_mode(ViewMode::Reading);
        assert_eq!(app.view_mode, ViewMode::Reading);
        assert_eq!(app.doc().scroll_anchor_line, 18);
        let reading_y: f32 = app.editor_ui.reading_scroll.offset().y.into();
        assert!(
            reading_y < -400.0,
            "Reading view scrolled to anchor: {reading_y}"
        );
        // Status bar returns to Source from Reading
        assert_eq!(app.view_mode.toggle_source_preview(), ViewMode::Source);

        app.set_view_mode(ViewMode::LivePreview);
        assert_eq!(app.view_mode, ViewMode::LivePreview);
        assert_eq!(app.doc().scroll_anchor_line, 18);
        let live_y: f32 = app.editor_ui.editor_scroll.offset().y.into();
        assert!(live_y < -400.0, "Live Preview scrolled to anchor: {live_y}");

        // Explicit line jumps (outline, search, links) consume the anchor too.
        crate::editor::scroll::jump_to_line_and_scroll(app, 26);
        assert_eq!(app.doc().scroll_anchor_line, 26);
        let jumped_y: f32 = app.editor_ui.editor_scroll.offset().y.into();
        assert!(
            jumped_y < live_y,
            "later line scrolls further down: {jumped_y}"
        );
        // Line 1 resets the offset to the top.
        crate::editor::scroll::jump_to_line_and_scroll(app, 1);
        let top_y: f32 = app.editor_ui.editor_scroll.offset().y.into();
        assert_eq!(top_y, 0.0);
    });
}

#[gpui::test]
fn ui_9_handoff_opens_files_and_workspace_folders(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");
    let dir = tempfile::tempdir().expect("tempdir");
    let note = dir.path().join("handoff.md");
    fs::write(&note, "# Handoff\n\nOpened by a second launch.\n").expect("write note");

    studio.update(cx, |app, _| {
        // Folder targets forwarded by another instance open as workspaces.
        app.open_target(dir.path()).expect("open workspace");
        let canon = dunce::canonicalize(dir.path()).expect("canonical workspace");
        assert_eq!(app.workspace_root.as_deref(), Some(canon.as_path()));

        // File targets open as documents.
        app.open_target(&note).expect("open file");
        assert_eq!(app.doc().title, "handoff.md");
        assert!(app.doc().text().contains("Opened by a second launch."));
    });
}

#[gpui::test]
fn ui_5_original_four_token_palettes_and_custom_theme(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let studio = window.root(&mut vcx).expect("root");

    studio.update_in(&mut vcx, |app, window, _| {
        // Exact tokens.css values for all 4 built-in palettes
        let light = StudioPalette::light();
        assert!(!light.is_dark);
        assert_eq!(light.bg, hex("#fbfbfa"));
        assert_eq!(light.sidebar_bg, hex("#f3f2ef"));
        assert_eq!(light.accent, hex("#2f6f62"));
        assert_eq!(light.fg, hex("#26282b"));

        let dark = StudioPalette::dark();
        assert!(dark.is_dark);
        assert_eq!(dark.bg, hex("#1d2024"));
        assert_eq!(dark.sidebar_bg, hex("#191c20"));
        assert_eq!(dark.accent, hex("#78c6b5"));
        assert_eq!(dark.fg, hex("#e7e9ec"));

        let sepia = StudioPalette::sepia();
        assert!(!sepia.is_dark);
        assert_eq!(sepia.bg, hex("#f4ecd8"));
        assert_eq!(sepia.accent, hex("#8a5a2b"));

        let contrast = StudioPalette::contrast();
        assert!(contrast.is_dark);
        assert_eq!(contrast.bg, hex("#000000"));
        assert_eq!(contrast.accent, hex("#66e0ff"));

        for mode in [
            ThemeMode::Light,
            ThemeMode::Dark,
            ThemeMode::Sepia,
            ThemeMode::Contrast,
        ] {
            app.settings.theme = mode;
            let pal = app.palette(window);
            assert_eq!(
                pal.is_dark,
                matches!(mode, ThemeMode::Dark | ThemeMode::Contrast)
            );
            assert_eq!(
                pal.resolved,
                match mode {
                    ThemeMode::Light => ResolvedTheme::Light,
                    ThemeMode::Dark => ResolvedTheme::Dark,
                    ThemeMode::Sepia => ResolvedTheme::Sepia,
                    ThemeMode::Contrast => ResolvedTheme::Contrast,
                    ThemeMode::System => unreachable!(),
                }
            );
        }

        // Safe typed JSON custom theme palette override
        app.custom_themes.push(CustomThemePalette {
            name: "nordic.json".into(),
            dark: true,
            bg: "#1b1f27".into(),
            bg_elevated: "#242936".into(),
            sidebar_bg: "#151820".into(),
            titlebar_bg: "#171b23".into(),
            fg: "#eceff4".into(),
            fg_muted: "#9aa5b4".into(),
            border: "#323a4b".into(),
            accent: "#88c0d0".into(),
            accent_soft: "#263640".into(),
            selection: "#3b4252".into(),
            danger: "#bf616a".into(),
        });
        app.settings.custom_theme = "nordic.json".into();
        let custom_pal = app.palette(window);
        assert!(custom_pal.is_dark);
        assert_eq!(custom_pal.accent, hex("#88c0d0"));
    });
}

#[gpui::test]
fn ui_7_cjk_ime_preedit_commit_and_chinese_smart_quotes(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let studio = window.root(&mut vcx).expect("root");

    studio.update_in(&mut vcx, |app, window, cx| {
        app.settings.smart_punctuation = true;
        app.doc_mut().buffer.set_text("他说");
        let end = "他说".len();
        app.doc_mut().buffer.set_selection(Selection::caret(end));

        // Simulate IME marked preedit composition ("nihao"), then commit ("你好")
        app.replace_and_mark_text_in_range(None, "nihao", None, window, cx);
        assert!(app.marked_text_range(window, cx).is_some());
        app.replace_text_in_range(None, "你好", window, cx);
        assert!(app.marked_text_range(window, cx).is_none());
        assert_eq!(app.doc().text(), "他说你好");

        // Straight quote '"' right after Chinese text opens '“' then closes '”'
        app.replace_text_in_range(None, "\"", window, cx);
        app.replace_text_in_range(None, "世界", window, cx);
        app.replace_text_in_range(None, "\"", window, cx);
        assert_eq!(app.doc().text(), "他说你好“世界”");
    });
}

#[gpui::test]
fn ui_8_table_editing_task_toggle_and_i18n_switch(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        // Table cell edit, row insert, alignment cycle, and undo
        app.doc_mut()
            .buffer
            .set_text("| 名称 | 值 |\n| --- | --- |\n| A | 1 |\n");
        assert_eq!(app.doc().tables().len(), 1);
        assert!(app.doc_mut().set_table_cell(0, 1, 0, "中文单元格".into()));
        assert!(app.doc_mut().insert_table_row(0, 1));
        assert!(app.doc_mut().cycle_table_align(0, 1));
        assert!(app.doc().text().contains("中文单元格"));
        assert_eq!(app.doc().tables()[0].rows.len(), 2);
        assert!(app.doc_mut().buffer.undo());
        assert!(app.doc_mut().buffer.undo());
        assert_eq!(app.doc().tables()[0].rows.len(), 1);

        // Task list toggle in place
        app.doc_mut().buffer.set_text("- [ ] Todo item\n");
        assert!(app.doc_mut().toggle_task_on_line(1));
        assert_eq!(app.doc().text(), "- [x] Todo item\n");

        // Live 3-locale i18n switching
        app.settings.language = Language::ZhHans;
        assert_eq!(app.t("Live preview"), "实时预览");
        app.settings.language = Language::ZhHant;
        assert_eq!(app.t("Live preview"), "即時預覽");
        app.settings.language = Language::En;
        assert_eq!(app.t("Live preview"), "Live preview");
    });
}
