use gpui::{
    div, prelude::*, App, ClipboardItem, Context, FocusHandle, Focusable, IntoElement, Render,
    Window,
};
use marksi_core::document::Selection;
use marksi_core::smart_typing::FormatCommand;

use crate::actions::*;
use crate::app_state::StudioApp;
use crate::dialogs::render_active_modal;
use crate::editor::render_editor_area;
use crate::shell::{
    statusbar::render_statusbar,
    tabs::render_tab_bar,
    titlebar::{render_menu_dropdown, render_titlebar},
};
use crate::sidebar::render_sidebar;
use crate::tab_state::{ActiveModal, InlinePrompt, ViewMode};

impl Focusable for StudioApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.editor_focus.clone()
    }
}

impl Render for StudioApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = self.palette(window);

        let titlebar = render_titlebar(self, &pal, window, cx);
        let tab_bar = render_tab_bar(self, &pal, cx);
        let sidebar = if self.sidebar_open {
            Some(render_sidebar(self, &pal, window, cx))
        } else {
            None
        };
        let editor = render_editor_area(self, &pal, window, cx);
        let statusbar = render_statusbar(self, &pal, cx);
        let menu_dropdown = render_menu_dropdown(self, &pal, cx);
        let modal = render_active_modal(self, &pal, window, cx);

        div()
            .id("marksi-studio-root")
            .key_context("MarksiStudio")
            .track_focus(&self.focus_handle)
            // Global studio actions
            .on_action(cx.listener(|this, _: &NewTab, _, cx| {
                this.new_tab();
                cx.notify();
            }))
            .on_action(cx.listener(StudioApp::on_open_file))
            .on_action(cx.listener(StudioApp::on_open_folder))
            .on_action(cx.listener(StudioApp::on_save_file))
            .on_action(cx.listener(|this, _: &CloseTab, _, cx| {
                let idx = this.focused_tab_index();
                this.close_tab(idx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &NextTab, _, cx| {
                if !this.tabs.is_empty() {
                    this.active_tab_idx = (this.active_tab_idx + 1) % this.tabs.len();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(StudioApp::on_cycle_view_mode))
            .on_action(cx.listener(|this, _: &SetSourceMode, _, cx| {
                this.set_view_mode(ViewMode::Source);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SetLiveMode, _, cx| {
                this.set_view_mode(ViewMode::LivePreview);
                cx.notify();
            }))
            .on_action(cx.listener(StudioApp::on_set_reading_mode))
            .on_action(cx.listener(StudioApp::on_toggle_split))
            .on_action(cx.listener(StudioApp::on_toggle_sidebar))
            .on_action(cx.listener(StudioApp::on_toggle_focus))
            .on_action(cx.listener(StudioApp::on_toggle_typewriter))
            .on_action(cx.listener(|this, _: &ToggleReadOnly, _, cx| {
                this.settings.read_only_mode = !this.settings.read_only_mode;
                cx.notify();
            }))
            .on_action(cx.listener(StudioApp::on_cycle_theme))
            .on_action(cx.listener(StudioApp::on_open_command_palette))
            .on_action(cx.listener(StudioApp::on_open_quick_open))
            .on_action(cx.listener(StudioApp::on_open_gallery))
            .on_action(cx.listener(StudioApp::on_open_knowledge))
            .on_action(cx.listener(StudioApp::on_open_settings))
            .on_action(cx.listener(StudioApp::on_open_export))
            .on_action(cx.listener(StudioApp::on_open_history))
            .on_action(cx.listener(StudioApp::on_open_about))
            .on_action(cx.listener(|this, _: &OpenFind, _, cx| {
                this.active_tab_mut().find_open = true;
                this.sidebar_open = true;
                this.sidebar_tab = crate::tab_state::SidebarTab::Search;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &OpenWorkspaceSearch, _, cx| {
                this.sidebar_open = true;
                this.sidebar_tab = crate::tab_state::SidebarTab::Search;
                cx.notify();
            }))
            // Formatting & Editing actions
            .on_action(cx.listener(|this, _: &FormatBold, _, cx| {
                this.format_active(FormatCommand::Bold);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FormatItalic, _, cx| {
                this.format_active(FormatCommand::Italic);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FormatInlineCode, _, cx| {
                this.format_active(FormatCommand::InlineCode);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FormatLink, _, cx| {
                this.format_active(FormatCommand::Link);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &InsertHeading1, _, cx| {
                this.format_active(FormatCommand::Heading(1));
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &InsertHeading2, _, cx| {
                this.format_active(FormatCommand::Heading(2));
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &InsertHeading3, _, cx| {
                this.format_active(FormatCommand::Heading(3));
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &UndoEdit, _, cx| {
                this.active_tab_mut().buffer.undo();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &RedoEdit, _, cx| {
                this.active_tab_mut().buffer.redo();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectAllText, _, cx| {
                let tab = this.active_tab_mut();
                let len = tab.buffer.len_bytes();
                tab.buffer.set_selection(Selection {
                    anchor: 0,
                    head: len,
                });
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CopySelection, _, cx| {
                let tab = this.active_tab();
                let sel = tab.buffer.main_selection().range();
                let txt = tab.buffer.text();
                if sel.end <= txt.len() && !sel.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(txt[sel].to_string()));
                }
            }))
            .on_action(cx.listener(|this, _: &CutSelection, _, cx| {
                let tab = this.active_tab_mut();
                let sel = tab.buffer.main_selection().range();
                let txt = tab.buffer.text();
                if sel.end <= txt.len() && !sel.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(txt[sel.clone()].to_string()));
                    tab.buffer.replace_byte_range(sel, "");
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &PasteClipboard, _, cx| {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    this.smart_paste_text(&text, None);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &BackspaceChar, _, cx| {
                this.handle_backspace();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &InsertNewline, _, cx| {
                this.active_tab_mut().buffer.insert_at_all_cursors("\n");
                this.active_tab_mut().sync_anchor_to_cursor();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &InsertTab, _, cx| {
                this.active_tab_mut().buffer.insert_at_all_cursors("  ");
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| {
                this.settings.zoom_level = (this.settings.zoom_level + 0.1).min(1.6);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| {
                this.settings.zoom_level = (this.settings.zoom_level - 0.1).max(0.8);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomReset, _, cx| {
                this.settings.zoom_level = 1.0;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &EscapeOverlay, _, cx| {
                this.active_menu = None;
                this.active_modal = ActiveModal::None;
                this.inline_prompt = InlinePrompt::None;
                this.active_tab_mut().editing_cell = None;
                cx.notify();
            }))
            .relative()
            .size_full()
            .bg(pal.bg)
            .text_color(pal.fg)
            .flex()
            .flex_col()
            .child(titlebar)
            .child(tab_bar)
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .flex()
                    .when_some(sidebar, |row, sb| row.child(sb))
                    .child(editor),
            )
            .child(statusbar)
            .when_some(menu_dropdown, |root, dd| root.child(dd))
            .when_some(modal, |root, m| root.child(m))
    }
}

impl StudioApp {
    fn handle_backspace(&mut self) {
        if self.settings.read_only_mode {
            return;
        }
        let tab = self.active_tab_mut();
        let sel = tab.buffer.main_selection();
        if !sel.is_empty() {
            tab.buffer.replace_byte_range(sel.range(), "");
        } else if sel.head > 0 {
            let text = tab.buffer.text();
            let prev = text[..sel.head]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
            tab.buffer.replace_byte_range(prev..sel.head, "");
        }
        tab.sync_anchor_to_cursor();
    }
}
