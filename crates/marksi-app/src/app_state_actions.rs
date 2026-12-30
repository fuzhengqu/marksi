use gpui::{Context, Window};
use marksi_core::settings::step_zoom;

use crate::actions::*;
use crate::app_state::StudioApp;
use crate::tab_state::{CopyFormat, SearchScope, SidebarTab, ToastTone, ViewMode};

/// GPUI action handlers and customizable 23-shortcut dispatch matching `main:src/App.tsx`.
impl StudioApp {
    pub fn dispatch_shortcut_id(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            "new" => self.on_new_document(&NewDocument, window, cx),
            "newWindow" => self.on_new_window(&NewWindow, window, cx),
            "open" => self.on_open_file(&OpenFile, window, cx),
            "openFolder" => self.on_open_folder(&OpenFolder, window, cx),
            "save" => self.on_save_file(&SaveFile, window, cx),
            "saveAs" => self.on_save_as(&SaveAs, window, cx),
            "quickOpen" => self.on_open_quick_open(&OpenQuickOpen, window, cx),
            "searchWorkspace" => self.on_open_workspace_search(&OpenWorkspaceSearch, window, cx),
            "insertImage" => self.on_insert_image(&InsertImage, window, cx),
            "find" => self.on_open_find(&OpenFind, window, cx),
            "replace" => self.on_open_replace(&OpenReplace, window, cx),
            "copyMarkdown" => self.copy_document(CopyFormat::Markdown, cx),
            "copyHtml" => self.copy_document(CopyFormat::Html, cx),
            "copyText" => self.copy_document(CopyFormat::Text, cx),
            "toggleSidebar" => self.on_toggle_sidebar(&ToggleSidebar, window, cx),
            "toggleView" => self.on_toggle_view_mode(&ToggleViewMode, window, cx),
            "zoomIn" => self.on_zoom_in(&ZoomIn, window, cx),
            "zoomOut" => self.on_zoom_out(&ZoomOut, window, cx),
            "zoomReset" => self.on_zoom_reset(&ZoomReset, window, cx),
            "settings" => self.on_open_settings(&OpenSettings, window, cx),
            "focusMode" => self.on_toggle_focus(&ToggleFocusMode, window, cx),
            "typewriterMode" => self.on_toggle_typewriter(&ToggleTypewriterMode, window, cx),
            "readOnly" => self.on_toggle_read_only(&ToggleReadOnly, window, cx),
            _ => return false,
        }
        true
    }

    pub fn on_new_document(
        &mut self,
        _: &NewDocument,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.new_document();
        self.editor_focus.focus(window, cx);
        let msg = self.t("New blank document created.");
        self.show_toast(msg, ToastTone::Success, cx);
    }

    pub fn on_new_window(&mut self, _: &NewWindow, _w: &mut Window, cx: &mut Context<Self>) {
        crate::open_editor_window(None, false, cx);
    }

    pub fn on_open_file(&mut self, _: &OpenFile, _w: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Markdown",
                &[
                    "md", "markdown", "mdown", "mkd", "mdwn", "mmd", "mdx", "txt", "text",
                ],
            )
            .pick_file()
        {
            match self.open_file_path(&path) {
                Ok(()) => {
                    if self.doc().had_errors {
                        let msg = self
                            .t("This file contains characters that could not be decoded cleanly.");
                        self.show_toast(msg, ToastTone::Error, cx);
                    }
                }
                Err(e) => self.show_toast(e, ToastTone::Error, cx),
            }
            cx.notify();
        }
    }

    pub fn on_open_folder(&mut self, _: &OpenFolder, _w: &mut Window, cx: &mut Context<Self>) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            if let Err(e) = self.open_workspace(&dir) {
                self.show_toast(e, ToastTone::Error, cx);
            }
            cx.notify();
        }
    }

    pub fn on_close_workspace(
        &mut self,
        _: &CloseWorkspace,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_workspace();
        cx.notify();
    }

    pub fn on_save_file(&mut self, _: &SaveFile, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().path.is_none() {
            self.on_save_as(&SaveAs, w, cx);
            return;
        }
        match self.save_active_tab(None) {
            Ok(name) => {
                let msg = self.t_args("Saved {name}", &[("name", name)]);
                self.show_toast(msg, ToastTone::Success, cx);
            }
            Err(e) => self.show_toast(e, ToastTone::Error, cx),
        }
        cx.notify();
    }

    pub fn on_save_as(&mut self, _: &SaveAs, _w: &mut Window, cx: &mut Context<Self>) {
        let suggested = self.suggest_save_filename();
        if let Some(dest) = rfd::FileDialog::new()
            .set_file_name(&suggested)
            .add_filter("Markdown", &["md", "markdown", "txt"])
            .save_file()
        {
            match self.save_active_tab(Some(dest)) {
                Ok(name) => {
                    let msg = self.t_args("Saved {name}", &[("name", name)]);
                    self.show_toast(msg, ToastTone::Success, cx);
                }
                Err(e) => self.show_toast(e, ToastTone::Error, cx),
            }
            cx.notify();
        }
    }

    pub fn on_open_quick_open(
        &mut self,
        _: &OpenQuickOpen,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.open_quick_open();
        cx.notify();
    }

    pub fn on_open_workspace_search(
        &mut self,
        _: &OpenWorkspaceSearch,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.close_all();
        self.sidebar_open = true;
        self.sidebar_tab = SidebarTab::Search;
        self.sidebar_search_focused = true;
        if self.workspace_root.is_some() {
            self.search_scope = SearchScope::Workspace;
            self.run_workspace_search();
        } else {
            self.search_scope = SearchScope::Document;
            let msg = self.t("Open a folder to search across files.");
            self.show_toast(msg, ToastTone::Info, cx);
        }
        cx.notify();
    }

    pub fn on_insert_image(&mut self, _: &InsertImage, _w: &mut Window, cx: &mut Context<Self>) {
        if self.settings.read_only_mode {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Images",
                &["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "avif"],
            )
            .pick_file()
        {
            if let Err(e) = self.insert_image_path(&path) {
                self.show_toast(e, ToastTone::Error, cx);
            }
            cx.notify();
        }
    }

    pub fn on_open_find(&mut self, _: &OpenFind, _w: &mut Window, cx: &mut Context<Self>) {
        if self.view_mode == ViewMode::Reading {
            self.set_view_mode(ViewMode::LivePreview);
        }
        let doc = self.doc_mut();
        doc.find_open = true;
        doc.replace_open = false;
        self.editor_ui.find_focus = crate::editor::state::FindFocusField::Search;
        cx.notify();
    }

    pub fn on_open_replace(&mut self, _: &OpenReplace, _w: &mut Window, cx: &mut Context<Self>) {
        if self.view_mode == ViewMode::Reading {
            self.set_view_mode(ViewMode::LivePreview);
        }
        let doc = self.doc_mut();
        doc.find_open = true;
        doc.replace_open = true;
        self.editor_ui.find_focus = crate::editor::state::FindFocusField::Search;
        cx.notify();
    }

    pub fn on_toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_open = !self.sidebar_open;
        self.settings.sidebar_open = self.sidebar_open;
        self.save_settings();
        cx.notify();
    }

    pub fn on_toggle_view_mode(
        &mut self,
        _: &ToggleViewMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = self.view_mode.toggle_source_preview();
        self.set_view_mode(next);
        cx.notify();
    }

    pub fn on_zoom_in(&mut self, _: &ZoomIn, _w: &mut Window, cx: &mut Context<Self>) {
        self.settings.zoom_level = step_zoom(self.settings.zoom_level, 1);
        self.save_settings();
        cx.notify();
    }

    pub fn on_zoom_out(&mut self, _: &ZoomOut, _w: &mut Window, cx: &mut Context<Self>) {
        self.settings.zoom_level = step_zoom(self.settings.zoom_level, -1);
        self.save_settings();
        cx.notify();
    }

    pub fn on_zoom_reset(&mut self, _: &ZoomReset, _w: &mut Window, cx: &mut Context<Self>) {
        self.settings.zoom_level = 1.0;
        self.save_settings();
        cx.notify();
    }

    pub fn on_open_settings(&mut self, _: &OpenSettings, _w: &mut Window, cx: &mut Context<Self>) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.open_settings();
        cx.notify();
    }

    pub fn on_toggle_focus(
        &mut self,
        _: &ToggleFocusMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.focus_mode = !self.settings.focus_mode;
        self.save_settings();
        cx.notify();
    }

    pub fn on_toggle_typewriter(
        &mut self,
        _: &ToggleTypewriterMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.typewriter_mode = !self.settings.typewriter_mode;
        self.save_settings();
        cx.notify();
    }

    pub fn on_toggle_read_only(
        &mut self,
        _: &ToggleReadOnly,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.read_only_mode = !self.settings.read_only_mode;
        self.save_settings();
        cx.notify();
    }

    pub fn on_toggle_fullscreen(
        &mut self,
        _: &ToggleFullscreen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.toggle_fullscreen();
        self.fullscreen = window.is_fullscreen();
        cx.notify();
    }

    pub fn on_toggle_always_on_top(
        &mut self,
        _: &ToggleAlwaysOnTop,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.always_on_top = !self.always_on_top;
        cx.notify();
    }

    pub fn on_open_export(&mut self, _: &OpenExport, _w: &mut Window, cx: &mut Context<Self>) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.open_export();
        cx.notify();
    }

    pub fn on_export_image_png(
        &mut self,
        _: &ExportImagePng,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.doc().text().trim().is_empty() {
            let msg = self.t("There is nothing to export yet.");
            self.show_toast(msg, ToastTone::Info, cx);
            return;
        }
        let default_name = format!("{}.png", self.doc().title.trim_end_matches(".md"));
        if let Some(dest) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("PNG Image", &["png"])
            .save_file()
        {
            match self.export_png_to(&dest) {
                Ok(_) => {
                    let name = dest
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or(default_name);
                    let msg = self.t_args("Exported {name}", &[("name", name)]);
                    self.show_toast(msg, ToastTone::Success, cx);
                }
                Err(e) => self.show_toast(e, ToastTone::Error, cx),
            }
            cx.notify();
        }
    }

    pub fn on_open_pandoc_export(
        &mut self,
        _: &OpenPandocExport,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.open_pandoc();
        cx.notify();
    }

    pub fn on_pandoc_import(&mut self, _: &PandocImport, _w: &mut Window, cx: &mut Context<Self>) {
        if let Some(src) = rfd::FileDialog::new()
            .add_filter("Documents", &["docx", "odt", "epub", "rtf", "html", "htm"])
            .pick_file()
        {
            match self.pandoc_import_file(&src) {
                Ok(name) => {
                    let msg = self.t_args("Imported {name}", &[("name", name)]);
                    self.show_toast(msg, ToastTone::Success, cx);
                }
                Err(e) => self.show_toast(e, ToastTone::Error, cx),
            }
            cx.notify();
        }
    }

    pub fn on_print_pdf(&mut self, _: &PrintPdf, _w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().text().trim().is_empty() {
            let msg = self.t("There is nothing to export yet.");
            self.show_toast(msg, ToastTone::Info, cx);
            return;
        }
        let default_name = format!("{}.pdf", self.doc().title.trim_end_matches(".md"));
        if let Some(dest) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("PDF", &["pdf"])
            .save_file()
        {
            let opts = self.settings.export_options.clone();
            match self.export_pdf_to(&opts, &dest) {
                Ok(()) => {
                    let name = dest
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or(default_name);
                    let msg = self.t_args("Exported {name}", &[("name", name)]);
                    self.show_toast(msg, ToastTone::Success, cx);
                }
                Err(e) => self.show_toast(e, ToastTone::Error, cx),
            }
            cx.notify();
        }
    }

    pub fn on_open_history(&mut self, _: &OpenHistory, _w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().path.is_none() {
            return;
        }
        self.menu_open = false;
        self.active_menu = None;
        self.open_history_modal();
        cx.notify();
    }

    pub fn on_open_encoding(&mut self, _: &OpenEncoding, _w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().path.is_none() {
            return;
        }
        self.menu_open = false;
        self.active_menu = None;
        let current = self.doc().encoding.clone();
        self.dialogs.open_encoding(&current);
        cx.notify();
    }

    pub fn on_check_for_updates(
        &mut self,
        _: &CheckForUpdates,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.open_update();
        cx.notify();
    }

    pub fn on_open_about(&mut self, _: &OpenAbout, _w: &mut Window, cx: &mut Context<Self>) {
        self.menu_open = false;
        self.active_menu = None;
        self.dialogs.open_about();
        cx.notify();
    }

    pub fn on_quit_app(&mut self, _: &QuitApp, window: &mut Window, cx: &mut Context<Self>) {
        self.persist_draft_snapshot();
        window.remove_window();
        cx.quit();
    }
}
