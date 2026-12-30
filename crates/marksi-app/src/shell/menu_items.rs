use gpui::{Context, Window};
use marksi_core::settings::{ZOOM_MAX, ZOOM_MIN};

use crate::actions::*;
use crate::app_state::StudioApp;
use crate::tab_state::{CopyFormat, MenuSection, ToastTone, ViewMode};
use crate::theme::StudioPalette;

pub enum MenuRow {
    Separator,
    Item {
        id: &'static str,
        icon: &'static str,
        label: String,
        shortcut: String,
        checked: Option<bool>,
        disabled: bool,
    },
}

fn binding_label(binding: &str) -> String {
    if binding.is_empty() {
        String::new()
    } else {
        binding.replace('+', " ")
    }
}

fn sc(app: &StudioApp, id: &str) -> String {
    app.settings
        .shortcuts
        .get(id)
        .map(|s| binding_label(s))
        .unwrap_or_default()
}

fn item(
    id: &'static str,
    icon: &'static str,
    label: String,
    shortcut: String,
    checked: Option<bool>,
    disabled: bool,
) -> MenuRow {
    MenuRow::Item {
        id,
        icon,
        label,
        shortcut,
        checked,
        disabled,
    }
}

pub fn build_section_rows(
    app: &StudioApp,
    pal: &StudioPalette,
    section: MenuSection,
) -> Vec<MenuRow> {
    let has_path = app.doc().path.is_some();
    let has_ws = app.workspace_root.is_some();
    let has_recent = !app.settings.recent.is_empty();
    let ro = app.settings.read_only_mode;
    let vm = app.view_mode;
    let zoom = app.settings.zoom_level;
    let none = String::new;

    match section {
        MenuSection::File => {
            let mut rows = vec![
                item(
                    "new",
                    "+",
                    app.t("New document"),
                    sc(app, "new"),
                    None,
                    false,
                ),
                item(
                    "new_window",
                    "❐",
                    app.t("New window"),
                    sc(app, "newWindow"),
                    None,
                    false,
                ),
                item(
                    "open",
                    "▤",
                    app.t("Open file…"),
                    sc(app, "open"),
                    None,
                    false,
                ),
                item(
                    "open_folder",
                    "▥",
                    app.t("Open folder…"),
                    sc(app, "openFolder"),
                    None,
                    false,
                ),
                item(
                    "quick_open",
                    "⌕",
                    app.t("Quick open…"),
                    sc(app, "quickOpen"),
                    None,
                    false,
                ),
                item(
                    "search_workspace",
                    "⌕",
                    app.t("Search in folder…"),
                    sc(app, "searchWorkspace"),
                    None,
                    false,
                ),
            ];
            if has_ws {
                rows.push(item(
                    "close_workspace",
                    "✕",
                    app.t("Close folder"),
                    none(),
                    None,
                    false,
                ));
            }
            rows.extend([
                item(
                    "clear_recent",
                    "⌫",
                    app.t("Clear recent files"),
                    none(),
                    None,
                    !has_recent,
                ),
                MenuRow::Separator,
                item("save", "↓", app.t("Save"), sc(app, "save"), None, false),
                item(
                    "save_as",
                    "⇓",
                    app.t("Save as…"),
                    sc(app, "saveAs"),
                    None,
                    false,
                ),
                item(
                    "history",
                    "◷",
                    app.t("Local history…"),
                    none(),
                    None,
                    !has_path,
                ),
                item(
                    "encoding",
                    "↻",
                    app.t("Reopen with encoding…"),
                    none(),
                    None,
                    !has_path,
                ),
                MenuRow::Separator,
                item("export", "⤓", app.t("Export…"), none(), None, false),
                item(
                    "export_image",
                    "▣",
                    app.t("Image (PNG)…"),
                    none(),
                    None,
                    false,
                ),
                item(
                    "pandoc_export",
                    "↗",
                    app.t("Pandoc export…"),
                    none(),
                    None,
                    false,
                ),
                item(
                    "pandoc_import",
                    "↙",
                    app.t("Pandoc import…"),
                    none(),
                    None,
                    false,
                ),
                item(
                    "print",
                    "⎙",
                    app.t("Print / Save as PDF"),
                    none(),
                    None,
                    false,
                ),
                MenuRow::Separator,
                item(
                    "settings",
                    "⚙",
                    app.t("Preferences…"),
                    sc(app, "settings"),
                    None,
                    false,
                ),
                MenuRow::Separator,
                item("quit", "⎋", app.t("Quit MarkSI"), none(), None, false),
            ]);
            rows
        }
        MenuSection::Edit => vec![
            item(
                "copy_markdown",
                "⧉",
                app.t("Copy as Markdown"),
                sc(app, "copyMarkdown"),
                None,
                false,
            ),
            item(
                "copy_html",
                "⟨⟩",
                app.t("Copy as HTML"),
                sc(app, "copyHtml"),
                None,
                false,
            ),
            item(
                "copy_text",
                "≡",
                app.t("Copy as plain text"),
                sc(app, "copyText"),
                None,
                false,
            ),
        ],
        MenuSection::Format => vec![
            item("bold", "B", app.t("Bold"), "Ctrl B".into(), None, ro),
            item("italic", "I", app.t("Italic"), "Ctrl I".into(), None, ro),
            item(
                "strikethrough",
                "S",
                app.t("Strikethrough"),
                "Ctrl ⇧ X".into(),
                None,
                ro,
            ),
            item(
                "inline_code",
                "<>",
                app.t("Inline code"),
                "Ctrl `".into(),
                None,
                ro,
            ),
            item("link", "⛓", app.t("Link"), "Ctrl K".into(), None, ro),
            item(
                "insert_image",
                "▣",
                app.t("Image…"),
                sc(app, "insertImage"),
                None,
                ro,
            ),
        ],
        MenuSection::View => {
            let (v_icon, v_label) = if vm == ViewMode::Source {
                ("◉", app.t("Preview mode"))
            } else {
                ("✎", app.t("Source mode"))
            };
            let (t_icon, t_label) = if pal.is_dark {
                ("☀", app.t("Light appearance"))
            } else {
                ("☾", app.t("Dark appearance"))
            };
            vec![
                item(
                    "toggle_view",
                    v_icon,
                    v_label,
                    sc(app, "toggleView"),
                    None,
                    false,
                ),
                item(
                    "reading_view",
                    "◉",
                    app.t("Reading view"),
                    none(),
                    Some(vm == ViewMode::Reading),
                    false,
                ),
                item(
                    "toggle_sidebar",
                    "◧",
                    app.t("Toggle sidebar"),
                    sc(app, "toggleSidebar"),
                    None,
                    false,
                ),
                item("toggle_theme", t_icon, t_label, none(), None, false),
                item(
                    "fullscreen",
                    "⛶",
                    app.t("Toggle fullscreen"),
                    "F11".into(),
                    Some(app.fullscreen),
                    false,
                ),
                item(
                    "always_on_top",
                    "⌖",
                    app.t("Always on top"),
                    none(),
                    Some(app.always_on_top),
                    false,
                ),
                item(
                    "focus_mode",
                    "◎",
                    app.t("Focus mode"),
                    sc(app, "focusMode"),
                    Some(app.settings.focus_mode),
                    false,
                ),
                item(
                    "typewriter_mode",
                    "↕",
                    app.t("Typewriter mode"),
                    sc(app, "typewriterMode"),
                    Some(app.settings.typewriter_mode),
                    false,
                ),
                item(
                    "read_only",
                    "⊘",
                    app.t("Read-only mode"),
                    sc(app, "readOnly"),
                    Some(ro),
                    false,
                ),
                MenuRow::Separator,
                item(
                    "zoom_in",
                    "+",
                    app.t("Zoom in"),
                    sc(app, "zoomIn"),
                    None,
                    zoom >= ZOOM_MAX - 0.001,
                ),
                item(
                    "zoom_out",
                    "−",
                    app.t("Zoom out"),
                    sc(app, "zoomOut"),
                    None,
                    zoom <= ZOOM_MIN + 0.001,
                ),
                item(
                    "zoom_reset",
                    "↺",
                    app.t("Actual size"),
                    sc(app, "zoomReset"),
                    None,
                    (zoom - 1.0).abs() < 0.001,
                ),
            ]
        }
        MenuSection::Help => vec![
            item(
                "check_updates",
                "↻",
                app.t("Check for updates"),
                none(),
                None,
                false,
            ),
            item("about", "ⓘ", app.t("About MarkSI"), none(), None, false),
        ],
    }
}

impl StudioApp {
    pub fn dispatch_menu_id(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        use marksi_core::smart_typing::FormatCommand;
        match id {
            "new" => self.on_new_document(&NewDocument, window, cx),
            "new_window" => self.on_new_window(&NewWindow, window, cx),
            "open" => self.on_open_file(&OpenFile, window, cx),
            "open_folder" => self.on_open_folder(&OpenFolder, window, cx),
            "quick_open" => self.on_open_quick_open(&OpenQuickOpen, window, cx),
            "search_workspace" => self.on_open_workspace_search(&OpenWorkspaceSearch, window, cx),
            "close_workspace" => self.on_close_workspace(&CloseWorkspace, window, cx),
            "clear_recent" => {
                self.clear_recent();
                let msg = self.t("Recent files cleared.");
                self.show_toast(msg, ToastTone::Success, cx);
            }
            "save" => self.on_save_file(&SaveFile, window, cx),
            "save_as" => self.on_save_as(&SaveAs, window, cx),
            "history" => self.on_open_history(&OpenHistory, window, cx),
            "encoding" => self.on_open_encoding(&OpenEncoding, window, cx),
            "export" => self.on_open_export(&OpenExport, window, cx),
            "export_image" => self.on_export_image_png(&ExportImagePng, window, cx),
            "pandoc_export" => self.on_open_pandoc_export(&OpenPandocExport, window, cx),
            "pandoc_import" => self.on_pandoc_import(&PandocImport, window, cx),
            "print" => self.on_print_pdf(&PrintPdf, window, cx),
            "settings" => self.on_open_settings(&OpenSettings, window, cx),
            "quit" => self.on_quit_app(&QuitApp, window, cx),
            "copy_markdown" => self.copy_document(CopyFormat::Markdown, cx),
            "copy_html" => self.copy_document(CopyFormat::Html, cx),
            "copy_text" => self.copy_document(CopyFormat::Text, cx),
            "bold" => self.format_active(FormatCommand::Bold),
            "italic" => self.format_active(FormatCommand::Italic),
            "strikethrough" => self.format_active(FormatCommand::Strikethrough),
            "inline_code" => self.format_active(FormatCommand::InlineCode),
            "link" => self.format_active(FormatCommand::Link),
            "insert_image" => self.on_insert_image(&InsertImage, window, cx),
            "toggle_view" => self.on_toggle_view_mode(&ToggleViewMode, window, cx),
            "reading_view" => self.set_view_mode(ViewMode::Reading),
            "toggle_sidebar" => self.on_toggle_sidebar(&ToggleSidebar, window, cx),
            "toggle_theme" => self.toggle_theme(window),
            "fullscreen" => self.on_toggle_fullscreen(&ToggleFullscreen, window, cx),
            "always_on_top" => self.on_toggle_always_on_top(&ToggleAlwaysOnTop, window, cx),
            "focus_mode" => self.on_toggle_focus(&ToggleFocusMode, window, cx),
            "typewriter_mode" => self.on_toggle_typewriter(&ToggleTypewriterMode, window, cx),
            "read_only" => self.on_toggle_read_only(&ToggleReadOnly, window, cx),
            "zoom_in" => self.on_zoom_in(&ZoomIn, window, cx),
            "zoom_out" => self.on_zoom_out(&ZoomOut, window, cx),
            "zoom_reset" => self.on_zoom_reset(&ZoomReset, window, cx),
            "check_updates" => self.on_check_for_updates(&CheckForUpdates, window, cx),
            "about" => self.on_open_about(&OpenAbout, window, cx),
            _ => {}
        }
        cx.notify();
    }
}
