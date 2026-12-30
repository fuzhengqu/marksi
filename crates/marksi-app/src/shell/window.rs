use gpui::{
    div, prelude::*, px, App, ClipboardItem, Context, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, Render, Window,
};
use marksi_core::document::Selection;
use marksi_core::settings::{shortcut_for_event, ShortcutKeyEvent};
use marksi_core::smart_typing::FormatCommand;

use crate::actions::*;
use crate::app_state::StudioApp;
use crate::dialogs::{
    handle_dialog_key_down, render_active_modal, render_toast, render_update_notice,
};
use crate::editor::{handle_editor_key_down, render_editor_area};
use crate::shell::{
    menu_overlay::render_menu_overlay, statusbar::render_statusbar, titlebar::render_titlebar,
};
use crate::sidebar::{
    file_op_dialog::{handle_file_op_key_down, render_file_op_dialog},
    render_sidebar,
};
use crate::tab_state::{SearchScope, SidebarTab, ViewMode};
use crate::theme::{
    FONT_UI, SIDEBAR_WIDTH_COMPACT, SIDEBAR_WIDTH_MAX, SIDEBAR_WIDTH_MIN, STATUSBAR_HEIGHT,
    TITLEBAR_HEIGHT,
};

impl Focusable for StudioApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.editor_focus.clone()
    }
}

impl Render for StudioApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title_now = self.window_title_text();
        if self.last_window_title != title_now {
            self.last_window_title = title_now.clone();
            window.set_window_title(&title_now);
        }
        window.set_rem_size(px(16.0 * self.settings.zoom_level));
        self.fullscreen = window.is_fullscreen();

        let pal = self.palette(window);
        let win_w: f32 = window.viewport_size().width.into();
        let narrow = win_w < 760.0;
        let overlay_sidebar_w = self
            .sidebar_width
            .clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_COMPACT);

        let titlebar = render_titlebar(self, &pal, window, cx);
        let sidebar = if self.sidebar_open {
            Some(render_sidebar(self, &pal, window, cx))
        } else {
            None
        };
        let editor = render_editor_area(self, &pal, window, cx);
        let statusbar = render_statusbar(self, &pal, window, cx);
        let menu_overlay = render_menu_overlay(self, &pal, window, cx);
        let update_notice = render_update_notice(self, &pal, cx);
        let toast = render_toast(self, &pal, cx);
        let file_op = render_file_op_dialog(self, &pal, cx);
        let modal = render_active_modal(self, &pal, window, cx);

        let workspace_row = if narrow {
            let has_sb = self.sidebar_open;
            div()
                .id("workspace-shell")
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .min_w_0()
                        .flex()
                        .when(has_sb, |d| d.pl(px(overlay_sidebar_w)))
                        .child(editor),
                )
        } else {
            div()
                .id("workspace-shell")
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .flex()
                .when_some(sidebar, |r, sb| r.child(sb))
                .child(editor)
        };

        div()
            .id("marksi-studio-root")
            .key_context("MarksiStudio")
            .track_focus(&self.focus_handle)
            .font_family(FONT_UI)
            .on_key_down(cx.listener(Self::handle_root_key_down))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.dragging_sidebar {
                    let x: f32 = event.position.x.into();
                    this.sidebar_width = x.clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    if this.dragging_sidebar {
                        this.dragging_sidebar = false;
                        this.settings.sidebar_width = this.sidebar_width.round() as u16;
                        this.save_settings();
                        cx.notify();
                    }
                }),
            )
            // Global actions
            .on_action(cx.listener(StudioApp::on_new_document))
            .on_action(cx.listener(StudioApp::on_new_window))
            .on_action(cx.listener(StudioApp::on_open_file))
            .on_action(cx.listener(StudioApp::on_open_folder))
            .on_action(cx.listener(StudioApp::on_save_file))
            .on_action(cx.listener(StudioApp::on_save_as))
            .on_action(cx.listener(StudioApp::on_close_workspace))
            .on_action(cx.listener(StudioApp::on_open_quick_open))
            .on_action(cx.listener(StudioApp::on_open_workspace_search))
            .on_action(cx.listener(StudioApp::on_insert_image))
            .on_action(cx.listener(StudioApp::on_open_find))
            .on_action(cx.listener(StudioApp::on_open_replace))
            .on_action(cx.listener(StudioApp::on_toggle_sidebar))
            .on_action(cx.listener(StudioApp::on_toggle_view_mode))
            .on_action(cx.listener(|this, _: &SetSourceMode, _, cx| {
                this.set_view_mode(ViewMode::Source);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SetLiveMode, _, cx| {
                this.set_view_mode(ViewMode::LivePreview);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SetReadingMode, _, cx| {
                this.set_view_mode(ViewMode::Reading);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, window, cx| {
                this.toggle_theme(window);
                cx.notify();
            }))
            .on_action(cx.listener(StudioApp::on_toggle_fullscreen))
            .on_action(cx.listener(StudioApp::on_toggle_always_on_top))
            .on_action(cx.listener(StudioApp::on_toggle_focus))
            .on_action(cx.listener(StudioApp::on_toggle_typewriter))
            .on_action(cx.listener(StudioApp::on_toggle_read_only))
            .on_action(cx.listener(StudioApp::on_zoom_in))
            .on_action(cx.listener(StudioApp::on_zoom_out))
            .on_action(cx.listener(StudioApp::on_zoom_reset))
            .on_action(cx.listener(StudioApp::on_open_settings))
            .on_action(cx.listener(StudioApp::on_open_export))
            .on_action(cx.listener(StudioApp::on_export_image_png))
            .on_action(cx.listener(StudioApp::on_open_pandoc_export))
            .on_action(cx.listener(StudioApp::on_pandoc_import))
            .on_action(cx.listener(StudioApp::on_print_pdf))
            .on_action(cx.listener(StudioApp::on_open_history))
            .on_action(cx.listener(StudioApp::on_open_encoding))
            .on_action(cx.listener(StudioApp::on_check_for_updates))
            .on_action(cx.listener(StudioApp::on_open_about))
            .on_action(cx.listener(StudioApp::on_quit_app))
            // Editor formatting actions
            .on_action(cx.listener(|this, _: &FormatBold, _, cx| {
                this.format_active(FormatCommand::Bold);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FormatItalic, _, cx| {
                this.format_active(FormatCommand::Italic);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FormatStrike, _, cx| {
                this.format_active(FormatCommand::Strikethrough);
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
            // Standard text editing actions
            .on_action(cx.listener(|this, _: &UndoEdit, _, cx| {
                if !this.settings.read_only_mode {
                    this.doc_mut().buffer.undo();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &RedoEdit, _, cx| {
                if !this.settings.read_only_mode {
                    this.doc_mut().buffer.redo();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &SelectAllText, _, cx| {
                let doc = this.doc_mut();
                let len = doc.buffer.len_bytes();
                doc.buffer.set_selection(Selection {
                    anchor: 0,
                    head: len,
                });
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CopySelection, _, cx| {
                let doc = this.doc();
                let sel = doc.buffer.main_selection().range();
                let txt = doc.buffer.text();
                if sel.end <= txt.len() && !sel.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(txt[sel].to_string()));
                }
            }))
            .on_action(cx.listener(|this, _: &CutSelection, _, cx| {
                if this.settings.read_only_mode {
                    return;
                }
                let doc = this.doc_mut();
                let sel = doc.buffer.main_selection().range();
                let txt = doc.buffer.text();
                if sel.end <= txt.len() && !sel.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(txt[sel.clone()].to_string()));
                    doc.buffer.replace_byte_range(sel, "");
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
            .on_action(cx.listener(|this, _: &DeleteChar, _, cx| {
                this.handle_delete();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &InsertNewline, _, cx| {
                if !this.settings.read_only_mode {
                    this.doc_mut().buffer.insert_at_all_cursors("\n");
                    this.doc_mut().sync_anchor_to_cursor();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &InsertTab, _, cx| {
                if !this.settings.read_only_mode {
                    this.doc_mut().buffer.insert_at_all_cursors("  ");
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &EscapeOverlay, _, cx| {
                if this.dialogs.is_modal_open() {
                    this.dialogs.handle_escape();
                } else if this.file_op_modal.is_some() {
                    this.file_op_modal = None;
                } else if this.menu_open {
                    this.menu_open = false;
                    this.active_menu = None;
                } else if this.file_actions_menu.is_some() {
                    this.file_actions_menu = None;
                } else if this.doc().find_open {
                    this.doc_mut().find_open = false;
                    this.doc_mut().replace_open = false;
                } else {
                    this.doc_mut().editing_cell = None;
                    this.editor_ui.dismiss_image_context_menu();
                }
                cx.notify();
            }))
            .relative()
            .size_full()
            .bg(pal.bg)
            .text_color(pal.fg)
            .flex()
            .flex_col()
            .child(titlebar)
            .child(workspace_row)
            // Responsive overlay sidebar below 760px
            .when(narrow && self.sidebar_open, |root| {
                root.child(
                    div()
                        .id("sidebar-overlay")
                        .absolute()
                        .top(px(TITLEBAR_HEIGHT))
                        .bottom(px(STATUSBAR_HEIGHT))
                        .left_0()
                        .shadow_lg()
                        .child(render_sidebar(self, &pal, window, cx)),
                )
            })
            .child(statusbar)
            .when_some(menu_overlay, |root, ov| root.child(ov))
            .when_some(update_notice, |root, notice| root.child(notice))
            .when_some(toast, |root, t| root.child(t))
            .when_some(file_op, |root, op| root.child(op))
            .when_some(modal, |root, m| root.child(m))
    }
}

impl StudioApp {
    fn handle_root_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialogs.is_modal_open() {
            if handle_dialog_key_down(self, event, window, cx) {
                cx.stop_propagation();
            }
            return;
        }
        if self.file_op_modal.is_some() {
            if handle_file_op_key_down(self, event, cx) {
                cx.stop_propagation();
            }
            return;
        }

        // Ignore application shortcuts while recording a shortcut or composing CJK IME text.
        if !self.dialogs.is_recording_shortcut() && self.doc().marked_range.is_none() {
            let mods = event.keystroke.modifiers;
            if mods.control || mods.platform {
                let sk = ShortcutKeyEvent {
                    key: event.keystroke.key.as_str(),
                    ctrl: mods.control,
                    meta: mods.platform,
                    alt: mods.alt,
                    shift: mods.shift,
                };
                if let Some(cmd_id) = shortcut_for_event(&self.settings.shortcuts, &sk) {
                    if self.dispatch_shortcut_id(cmd_id, window, cx) {
                        cx.stop_propagation();
                        return;
                    }
                }
            }
        }

        // Route plain typing into the sidebar search box when focused.
        if self.sidebar_open
            && self.sidebar_tab == SidebarTab::Search
            && self.sidebar_search_focused
        {
            let mods = event.keystroke.modifiers;
            if !mods.control && !mods.alt && !mods.platform {
                match event.keystroke.key.as_str() {
                    "escape" => {
                        self.sidebar_search_focused = false;
                        self.editor_focus.focus(window, cx);
                        cx.notify();
                        cx.stop_propagation();
                        return;
                    }
                    "backspace" => {
                        self.sidebar_search_query.pop();
                        if self.search_scope == SearchScope::Workspace {
                            self.run_workspace_search();
                        }
                        cx.notify();
                        cx.stop_propagation();
                        return;
                    }
                    _ => {
                        if let Some(ch) = &event.keystroke.key_char {
                            if !ch.chars().any(char::is_control) {
                                self.sidebar_search_query.push_str(ch);
                                if self.search_scope == SearchScope::Workspace {
                                    self.run_workspace_search();
                                }
                                cx.notify();
                                cx.stop_propagation();
                                return;
                            }
                        }
                    }
                }
            }
        }

        // Route editor-local key handling (Find/Replace bar, table cells, image menu).
        if handle_editor_key_down(self, event, window, cx) {
            cx.stop_propagation();
        }
    }
}
