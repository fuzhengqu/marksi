use std::fs;

use gpui::{EntityInputHandler, TestAppContext, VisualTestContext};
use marksi_core::custom_themes::CustomThemePalette;
use marksi_core::document::Selection;
use marksi_core::settings::ThemeMode;
use marksi_core::smart_typing::{filter_slash_commands, CompletionTrigger};

use crate::actions::bind_default_keys;
use crate::app_state::StudioApp;
use crate::dialogs::command_palette::{build_palette_entries, execute_palette_entry};
use crate::tab_state::{GalleryFilter, SidebarTab, ViewMode};

fn png_fixture() -> &'static [u8] {
    &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, b'I', b'D', b'A', b'T', 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, b'I',
        b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
    ]
}

#[gpui::test]
fn ui_1_studio_window_boots_with_welcome_doc_and_sidebar(cx: &mut TestAppContext) {
    cx.update(bind_default_keys);
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root entity");
    studio.read_with(cx, |app, _| {
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(app.view_mode, ViewMode::LivePreview);
        assert!(app.sidebar_open);
        assert!(app.active_tab().text().contains("MarkSI"));
    });
}

#[gpui::test]
fn ui_2_cjk_ime_preedit_commit_and_chinese_smart_quotes(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let studio = window.root(&mut vcx).expect("root");

    studio.update_in(&mut vcx, |app, window, cx| {
        app.settings.smart_punctuation = true;
        app.active_tab_mut().buffer.set_text("他说");
        let end = "他说".len();
        app.active_tab_mut()
            .buffer
            .set_selection(Selection::caret(end));

        // Simulate IME marked preedit composition ("nihao"), then commit ("你好")
        app.replace_and_mark_text_in_range(None, "nihao", None, window, cx);
        assert!(app.marked_text_range(window, cx).is_some());
        app.replace_text_in_range(None, "你好", window, cx);
        assert!(app.marked_text_range(window, cx).is_none());
        assert_eq!(app.active_tab().text(), "他说你好");

        // Now type straight quote '"' right after Chinese text -> must open '“' then close '”'
        app.replace_text_in_range(None, "\"", window, cx);
        app.replace_text_in_range(None, "世界", window, cx);
        app.replace_text_in_range(None, "\"", window, cx);
        assert_eq!(app.active_tab().text(), "他说你好“世界”");
    });
}

#[gpui::test]
fn ui_3_three_mode_view_switch_preserves_scroll_anchor_line(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        let mut doc = String::new();
        for n in 1..=30 {
            doc.push_str(&format!("Line {n}\n"));
        }
        app.active_tab_mut().buffer.set_text(&doc);
        app.active_tab_mut().jump_to_line(18);
        assert_eq!(app.active_tab().scroll_anchor_line, 18);

        app.set_view_mode(ViewMode::Source);
        assert_eq!(app.view_mode, ViewMode::Source);
        assert_eq!(app.active_tab().scroll_anchor_line, 18);

        app.set_view_mode(ViewMode::Reading);
        assert_eq!(app.view_mode, ViewMode::Reading);
        assert_eq!(app.active_tab().scroll_anchor_line, 18);

        app.set_view_mode(ViewMode::LivePreview);
        assert_eq!(app.active_tab().scroll_anchor_line, 18);
    });
}

#[gpui::test]
fn ui_4_multi_tabs_dirty_tracking_and_split_view_toggle(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        app.new_tab();
        assert_eq!(app.tabs.len(), 2);
        app.active_tab_mut()
            .buffer
            .insert_at_all_cursors("Draft text");
        assert!(app.active_tab().is_dirty());

        app.toggle_split_view();
        assert!(app.split_enabled);
        assert!(app.secondary_tab_idx.is_some());

        app.close_tab(1);
        assert_eq!(app.tabs.len(), 1);
    });
}

#[gpui::test]
fn ui_5_visual_table_cell_edit_row_insert_alignment_and_undo(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        app.active_tab_mut()
            .buffer
            .set_text("| 名称 | 值 |\n| --- | --- |\n| A | 1 |\n");
        assert_eq!(app.active_tab().tables().len(), 1);
        assert!(app
            .active_tab_mut()
            .set_table_cell(0, 1, 0, "中文单元格".into()));
        assert!(app.active_tab_mut().insert_table_row(0, 1));
        assert!(app.active_tab_mut().cycle_table_align(0, 1));

        let md = app.active_tab().text();
        assert!(md.contains("中文单元格"));
        assert_eq!(app.active_tab().tables()[0].rows.len(), 2);

        // Full Undo reverses table mutations cleanly
        assert!(app.active_tab_mut().buffer.undo());
        assert!(app.active_tab_mut().buffer.undo());
        assert_eq!(app.active_tab().tables()[0].rows.len(), 1);
    });
}

#[gpui::test]
fn ui_6_slash_command_filter_and_block_insertion(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        app.active_tab_mut().buffer.set_text("/merm");
        app.active_tab_mut()
            .buffer
            .set_selection(Selection::caret("/merm".len()));
        let trigger = app.active_completion_trigger().expect("slash trigger");
        if let CompletionTrigger::Slash { range, query } = trigger {
            let cmds = filter_slash_commands(&query);
            assert!(!cmds.is_empty());
            app.accept_completion(range, cmds[0].insert, cmds[0].caret_back_bytes);
            assert!(app.active_tab().text().contains("```mermaid"));
        } else {
            panic!("expected slash trigger");
        }
    });
}

#[gpui::test]
fn ui_7_wikilinks_backlinks_unlinked_mention_conversion_and_tags(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("ws");
    let a = dir.path().join("Architecture.md");
    let b = dir.path().join("Design.md");
    fs::write(&a, "# Architecture\n\nSee [[Design]] #core/rust\n").expect("write a");
    fs::write(
        &b,
        "# Design\n\nRefers to Architecture in plain text #core/ui\n",
    )
    .expect("write b");

    let window = cx.add_window(|_window, cx| StudioApp::new(Some(dir.path().to_path_buf()), cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        app.open_file_path(&a).expect("open Architecture");
        assert!(app.knowledge.tag_tree.contains_key("core"));

        // Unlinked mention of Architecture inside Design.md -> convert to [[Architecture]]
        let (linked_before, unlinked_before) = app.backlinks_for_active();
        assert_eq!(linked_before.len(), 0);
        assert_eq!(unlinked_before.len(), 1);
        app.link_unlinked_mention(&unlinked_before[0])
            .expect("convert mention");

        let (linked_after, unlinked_after) = app.backlinks_for_active();
        assert_eq!(linked_after.len(), 1);
        assert_eq!(unlinked_after.len(), 0);

        // Navigate via [[WikiLink]] to Design
        app.open_wikilink("Design", None).expect("open wikilink");
        assert_eq!(app.active_tab().title, "Design.md");
    });
}

#[gpui::test]
fn ui_8_gallery_scan_orphan_filter_and_link_rewriting_rename(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("ws");
    let assets = dir.path().join("assets");
    fs::create_dir_all(&assets).expect("mkdir");
    let used = assets.join("cover.png");
    let orphan = assets.join("unused.png");
    fs::write(&used, png_fixture()).expect("write used");
    fs::write(&orphan, png_fixture()).expect("write orphan");
    let note = dir.path().join("Index.md");
    fs::write(&note, "# Home\n\n![cover](assets/cover.png)\n").expect("write note");

    let window = cx.add_window(|_window, cx| StudioApp::new(Some(dir.path().to_path_buf()), cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        assert_eq!(app.gallery_items.len(), 2);
        app.gallery_filter = GalleryFilter::Orphan;
        let orphans = app.filtered_gallery_items();
        assert_eq!(orphans.len(), 1);
        assert_eq!(orphans[0].name, "unused.png");

        let updated = app
            .rename_gallery_image(&used, "hero.png")
            .expect("rename gallery image");
        assert_eq!(updated, 1);
        assert!(fs::read_to_string(&note).unwrap().contains("hero.png"));
    });
}

#[gpui::test]
fn ui_9_command_palette_fuzzy_filter_and_action_execution(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, _| {
        let entries = build_palette_entries(app, "gallery", false);
        assert_eq!(entries.len(), 1);
        execute_palette_entry(app, &entries[0]);
        assert_eq!(app.sidebar_tab, SidebarTab::Gallery);

        let split_entries = build_palette_entries(app, "split", false);
        execute_palette_entry(app, &split_entries[0]);
        assert!(app.split_enabled);
    });
}

#[gpui::test]
fn ui_10_all_builtin_themes_and_safe_custom_json_theme_switch(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let studio = window.root(&mut vcx).expect("root");

    studio.update_in(&mut vcx, |app, window, _| {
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
        }

        // Custom typed JSON palette overrides cleanly without CSS execution
        app.custom_themes.push(CustomThemePalette {
            name: "Nordic Ink".into(),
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
        app.active_custom_theme = Some("Nordic Ink".into());
        assert!(app.palette(window).is_dark);
    });
}
