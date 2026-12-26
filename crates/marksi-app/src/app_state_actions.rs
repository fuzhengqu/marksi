use gpui::{Context, Window};

use crate::actions::{
    CycleTheme, CycleViewMode, OpenAbout, OpenCommandPalette, OpenExport, OpenFile, OpenFolder,
    OpenGallery, OpenHistory, OpenKnowledge, OpenQuickOpen, OpenSettings, SaveFile, SetReadingMode,
    ToggleFocusMode, ToggleSidebar, ToggleSplitView, ToggleTypewriterMode,
};
use crate::app_state::StudioApp;
use crate::tab_state::{ActiveModal, SidebarTab, ViewMode};

/// GPUI action handlers wired from key bindings and application menus.
impl StudioApp {
    pub fn on_open_file(&mut self, _: &OpenFile, _w: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "txt", "mdx"])
            .pick_file()
        {
            if let Err(e) = self.open_file_path(&path) {
                self.status_toast = Some(e);
            }
            cx.notify();
        }
    }

    pub fn on_open_folder(&mut self, _: &OpenFolder, _w: &mut Window, cx: &mut Context<Self>) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            if let Err(e) = self.open_workspace(&dir) {
                self.status_toast = Some(e);
            }
            cx.notify();
        }
    }

    pub fn on_save_file(&mut self, _: &SaveFile, _w: &mut Window, cx: &mut Context<Self>) {
        if self.active_tab().path.is_none() {
            if let Some(dest) = rfd::FileDialog::new()
                .set_file_name(&self.active_tab().title)
                .add_filter("Markdown", &["md"])
                .save_file()
            {
                if let Err(e) = self.save_active_tab(Some(dest)) {
                    self.status_toast = Some(e);
                }
            }
        } else if let Err(e) = self.save_active_tab(None) {
            self.status_toast = Some(e);
        }
        cx.notify();
    }

    pub fn on_toggle_split(
        &mut self,
        _: &ToggleSplitView,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_split_view();
        cx.notify();
    }

    pub fn on_toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    pub fn on_toggle_focus(
        &mut self,
        _: &ToggleFocusMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.focus_mode = !self.settings.focus_mode;
        cx.notify();
    }

    pub fn on_toggle_typewriter(
        &mut self,
        _: &ToggleTypewriterMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.typewriter_mode = !self.settings.typewriter_mode;
        cx.notify();
    }

    pub fn on_cycle_theme(&mut self, _: &CycleTheme, _w: &mut Window, cx: &mut Context<Self>) {
        self.cycle_theme_mode();
        cx.notify();
    }

    pub fn on_open_command_palette(
        &mut self,
        _: &OpenCommandPalette,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_modal = ActiveModal::CommandPalette {
            query: String::new(),
            selected: 0,
            files_only: false,
        };
        cx.notify();
    }

    pub fn on_open_quick_open(
        &mut self,
        _: &OpenQuickOpen,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_modal = ActiveModal::CommandPalette {
            query: String::new(),
            selected: 0,
            files_only: true,
        };
        cx.notify();
    }

    pub fn on_open_export(&mut self, _: &OpenExport, _w: &mut Window, cx: &mut Context<Self>) {
        self.active_modal = ActiveModal::Export {
            selected_format: "html".to_string(),
            status: None,
        };
        cx.notify();
    }

    pub fn on_open_history(&mut self, _: &OpenHistory, _w: &mut Window, cx: &mut Context<Self>) {
        self.open_history_modal();
        cx.notify();
    }

    pub fn on_open_settings(&mut self, _: &OpenSettings, _w: &mut Window, cx: &mut Context<Self>) {
        self.active_modal = ActiveModal::Settings { tab: 0 };
        cx.notify();
    }

    pub fn on_open_about(&mut self, _: &OpenAbout, _w: &mut Window, cx: &mut Context<Self>) {
        self.active_modal = ActiveModal::About {
            update_status: None,
        };
        cx.notify();
    }

    pub fn on_open_gallery(&mut self, _: &OpenGallery, _w: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open = true;
        self.sidebar_tab = SidebarTab::Gallery;
        self.refresh_workspace_indexes();
        cx.notify();
    }

    pub fn on_open_knowledge(
        &mut self,
        _: &OpenKnowledge,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_open = true;
        self.sidebar_tab = SidebarTab::Knowledge;
        self.refresh_workspace_indexes();
        cx.notify();
    }

    pub fn on_cycle_view_mode(
        &mut self,
        _: &CycleViewMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = self.view_mode.cycle();
        self.set_view_mode(next);
        cx.notify();
    }

    pub fn on_set_reading_mode(
        &mut self,
        _: &SetReadingMode,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = if self.view_mode == ViewMode::Reading {
            ViewMode::LivePreview
        } else {
            ViewMode::Reading
        };
        self.set_view_mode(next);
        cx.notify();
    }
}
