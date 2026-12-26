use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, Window};

use crate::actions::{
    CycleTheme, OpenAbout, OpenCommandPalette, OpenExport, OpenFile, OpenFolder, OpenHistory,
    OpenSettings, SaveFile, ToggleFocusMode, ToggleSidebar, ToggleSplitView, ToggleTypewriterMode,
};
use crate::app_state::StudioApp;
use crate::tab_state::{MenuSection, ViewMode};
use crate::theme::StudioPalette;

pub fn render_titlebar(
    app: &StudioApp,
    pal: &StudioPalette,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let breadcrumb = breadcrumb_label(app);
    let view_mode = app.view_mode;
    let split = app.split_enabled;

    let menu_items: &[(MenuSection, &str)] = &[
        (MenuSection::File, "File"),
        (MenuSection::Edit, "Edit"),
        (MenuSection::Paragraph, "Paragraph"),
        (MenuSection::Format, "Format"),
        (MenuSection::View, "View"),
        (MenuSection::Themes, "Themes"),
        (MenuSection::Help, "Help"),
    ];

    div()
        .id("marksi-titlebar")
        .relative()
        .w_full()
        .h(px(40.0))
        .px(px(12.0))
        .bg(pal.titlebar_bg)
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        // Left: Brand + 1-click Menu Bar
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .id("sidebar-toggle-top")
                        .px(px(7.0))
                        .py(px(3.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.accent)
                        .bg(pal.accent_soft)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sidebar_open = !this.sidebar_open;
                            cx.notify();
                        }))
                        .child("MarkSI"),
                )
                .children(menu_items.iter().map(|&(section, label_key)| {
                    let is_open = app.active_menu == Some(section);
                    let text = app.t(label_key);
                    div()
                        .id(("menu-btn", section as usize))
                        .px(px(7.0))
                        .py(px(3.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .text_xs()
                        .text_color(if is_open { pal.fg } else { pal.fg_muted })
                        .bg(if is_open {
                            pal.badge_bg
                        } else {
                            pal.titlebar_bg
                        })
                        .hover(|s| s.bg(pal.badge_bg).text_color(pal.fg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.active_menu = if this.active_menu == Some(section) {
                                None
                            } else {
                                Some(section)
                            };
                            cx.notify();
                        }))
                        .child(text)
                })),
        )
        // Center: Breadcrumb + 3-Mode Segmented Pill (源码 · 实时预览 · 阅读)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(pal.fg_muted)
                        .max_w(px(260.0))
                        .truncate()
                        .child(breadcrumb),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .p(px(2.0))
                        .rounded(px(8.0))
                        .bg(pal.badge_bg)
                        .border_1()
                        .border_color(pal.border)
                        .gap(px(2.0))
                        .child(mode_pill(
                            "mode-source",
                            app.t("Source"),
                            view_mode == ViewMode::Source,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.set_view_mode(ViewMode::Source);
                                cx.notify();
                            }),
                        ))
                        .child(mode_pill(
                            "mode-live",
                            app.t("Live Preview"),
                            view_mode == ViewMode::LivePreview,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.set_view_mode(ViewMode::LivePreview);
                                cx.notify();
                            }),
                        ))
                        .child(mode_pill(
                            "mode-reading",
                            app.t("Reading"),
                            view_mode == ViewMode::Reading,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.set_view_mode(ViewMode::Reading);
                                cx.notify();
                            }),
                        )),
                ),
        )
        // Right: Split View, Command Palette, Theme, Export, Settings
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(toolbar_btn(
                    "btn-split",
                    if split { "⊞ Split" } else { "⊟ Split" },
                    split,
                    pal,
                    cx.listener(|this, _, window, cx| {
                        this.on_toggle_split(&ToggleSplitView, window, cx);
                    }),
                ))
                .child(toolbar_btn(
                    "btn-palette",
                    "⌘P",
                    false,
                    pal,
                    cx.listener(|this, _, window, cx| {
                        this.on_open_command_palette(&OpenCommandPalette, window, cx);
                    }),
                ))
                .child(toolbar_btn(
                    "btn-theme",
                    if pal.is_dark { "◐" } else { "☀" },
                    false,
                    pal,
                    cx.listener(|this, _, window, cx| {
                        this.on_cycle_theme(&CycleTheme, window, cx);
                    }),
                ))
                .child(toolbar_btn(
                    "btn-export",
                    &app.t("Export"),
                    false,
                    pal,
                    cx.listener(|this, _, window, cx| {
                        this.on_open_export(&OpenExport, window, cx);
                    }),
                ))
                .child(toolbar_btn(
                    "btn-settings",
                    "⚙",
                    false,
                    pal,
                    cx.listener(|this, _, window, cx| {
                        this.on_open_settings(&OpenSettings, window, cx);
                    }),
                )),
        )
}

pub fn render_menu_dropdown(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let section = app.active_menu?;
    let left_px = match section {
        MenuSection::File => 68.0,
        MenuSection::Edit => 112.0,
        MenuSection::Paragraph => 156.0,
        MenuSection::Format => 210.0,
        MenuSection::View => 260.0,
        MenuSection::Themes => 306.0,
        MenuSection::Help => 360.0,
    };

    let entries: Vec<(&'static str, String, &'static str)> = match section {
        MenuSection::File => vec![
            ("new", app.t("New"), "Ctrl+N"),
            ("open", app.t("Open"), "Ctrl+O"),
            ("open_folder", app.t("Open Folder"), "Ctrl+Shift+O"),
            ("save", app.t("Save"), "Ctrl+S"),
            ("export", app.t("Export"), "Ctrl+Shift+E"),
            ("history", app.t("Local History"), ""),
        ],
        MenuSection::Edit => vec![
            ("undo", app.t("Undo"), "Ctrl+Z"),
            ("redo", app.t("Redo"), "Ctrl+Y"),
            ("find", app.t("Find"), "Ctrl+F"),
            ("replace", app.t("Replace"), "Ctrl+H"),
        ],
        MenuSection::Paragraph => vec![
            ("h1", app.t("Heading 1"), "Ctrl+1"),
            ("h2", app.t("Heading 2"), "Ctrl+2"),
            ("h3", app.t("Heading 3"), "Ctrl+3"),
            ("table", app.t("Table"), ""),
            ("code_block", app.t("Code Block"), ""),
            ("math_block", app.t("Math Block"), ""),
            ("mermaid", "Mermaid".to_string(), ""),
            ("task", app.t("Task List"), ""),
        ],
        MenuSection::Format => vec![
            ("bold", app.t("Bold"), "Ctrl+B"),
            ("italic", app.t("Italic"), "Ctrl+I"),
            ("strike", app.t("Strikethrough"), ""),
            ("inline_code", app.t("Inline Code"), "Ctrl+E"),
            ("highlight", app.t("Highlight"), ""),
            ("link", app.t("Link"), "Ctrl+K"),
            ("wikilink", "[[WikiLink]]".to_string(), ""),
        ],
        MenuSection::View => vec![
            ("toggle_sidebar", app.t("Sidebar"), "Ctrl+Shift+B"),
            ("toggle_split", app.t("Split View"), "Ctrl+\\"),
            ("focus", app.t("Focus Mode"), "F8"),
            ("typewriter", app.t("Typewriter Mode"), "F9"),
            ("palette", app.t("Command Palette"), "Ctrl+Shift+P"),
        ],
        MenuSection::Themes => vec![
            ("theme_light", "Warm Paper Light".to_string(), ""),
            ("theme_dark", "Blue-Graphite Dark".to_string(), ""),
            ("theme_sepia", "Sepia Paper".to_string(), ""),
            ("theme_contrast", "High Contrast".to_string(), ""),
            ("theme_system", app.t("System"), ""),
        ],
        MenuSection::Help => vec![
            ("settings", app.t("Preferences"), "Ctrl+,"),
            ("about", app.t("About MarkSI"), ""),
        ],
    };

    Some(
        div()
            .id("menu-dropdown")
            .absolute()
            .top(px(40.0))
            .left(px(left_px))
            .w(px(228.0))
            .py(px(5.0))
            .bg(pal.bg_elevated)
            .border_1()
            .border_color(pal.border)
            .rounded(px(8.0))
            .shadow_lg()
            .flex()
            .flex_col()
            .children(
                entries
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (id, label, shortcut))| {
                        div()
                            .id(("menu-item", idx))
                            .px(px(12.0))
                            .py(px(6.0))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(pal.fg)
                            .hover(|s| s.bg(pal.accent_soft))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.active_menu = None;
                                this.dispatch_menu_id(id, window, cx);
                            }))
                            .child(label)
                            .child(div().text_color(pal.fg_muted).child(shortcut))
                    }),
            ),
    )
}

impl StudioApp {
    pub fn dispatch_menu_id(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        use marksi_core::settings::ThemeMode;
        use marksi_core::smart_typing::FormatCommand;
        match id {
            "new" => self.new_tab(),
            "open" => self.on_open_file(&OpenFile, window, cx),
            "open_folder" => self.on_open_folder(&OpenFolder, window, cx),
            "save" => self.on_save_file(&SaveFile, window, cx),
            "export" => self.on_open_export(&OpenExport, window, cx),
            "history" => self.on_open_history(&OpenHistory, window, cx),
            "undo" => {
                self.active_tab_mut().buffer.undo();
            }
            "redo" => {
                self.active_tab_mut().buffer.redo();
            }
            "find" => {
                self.active_tab_mut().find_open = true;
            }
            "replace" => {
                let tab = self.active_tab_mut();
                tab.find_open = true;
                tab.replace_open = true;
            }
            "h1" => self.format_active(FormatCommand::Heading(1)),
            "h2" => self.format_active(FormatCommand::Heading(2)),
            "h3" => self.format_active(FormatCommand::Heading(3)),
            "table" => self.format_active(FormatCommand::Table),
            "code_block" => self.format_active(FormatCommand::CodeBlock),
            "math_block" => self.format_active(FormatCommand::MathBlock),
            "mermaid" => self.format_active(FormatCommand::MermaidBlock),
            "task" => self.format_active(FormatCommand::TaskList),
            "bold" => self.format_active(FormatCommand::Bold),
            "italic" => self.format_active(FormatCommand::Italic),
            "strike" => self.format_active(FormatCommand::Strikethrough),
            "inline_code" => self.format_active(FormatCommand::InlineCode),
            "highlight" => self.format_active(FormatCommand::Highlight),
            "link" => self.format_active(FormatCommand::Link),
            "wikilink" => self.format_active(FormatCommand::WikiLink),
            "toggle_sidebar" => self.on_toggle_sidebar(&ToggleSidebar, window, cx),
            "toggle_split" => self.on_toggle_split(&ToggleSplitView, window, cx),
            "focus" => self.on_toggle_focus(&ToggleFocusMode, window, cx),
            "typewriter" => self.on_toggle_typewriter(&ToggleTypewriterMode, window, cx),
            "palette" => self.on_open_command_palette(&OpenCommandPalette, window, cx),
            "theme_light" => {
                self.active_custom_theme = None;
                self.settings.theme = ThemeMode::Light;
                self.save_settings();
            }
            "theme_dark" => {
                self.active_custom_theme = None;
                self.settings.theme = ThemeMode::Dark;
                self.save_settings();
            }
            "theme_sepia" => {
                self.active_custom_theme = None;
                self.settings.theme = ThemeMode::Sepia;
                self.save_settings();
            }
            "theme_contrast" => {
                self.active_custom_theme = None;
                self.settings.theme = ThemeMode::Contrast;
                self.save_settings();
            }
            "theme_system" => {
                self.active_custom_theme = None;
                self.settings.theme = ThemeMode::System;
                self.save_settings();
            }
            "settings" => self.on_open_settings(&OpenSettings, window, cx),
            "about" => self.on_open_about(&OpenAbout, window, cx),
            _ => {}
        }
        cx.notify();
    }
}

fn breadcrumb_label(app: &StudioApp) -> String {
    let tab = app.active_tab();
    if let (Some(root), Some(path)) = (&app.workspace_root, &tab.path) {
        if let Ok(rel) = path.strip_prefix(root) {
            let ws_name = root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let parts = rel.to_string_lossy().replace(['\\', '/'], " › ");
            return format!("{ws_name} › {parts}");
        }
    }
    tab.title.clone()
}

fn mode_pill(
    id: &'static str,
    label: String,
    active: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .bg(if active {
            pal.bg_elevated
        } else {
            pal.badge_bg
        })
        .text_color(if active { pal.accent } else { pal.fg_muted })
        .on_click(on_click)
        .child(label)
}

fn toolbar_btn(
    id: &'static str,
    label: &str,
    active: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .text_xs()
        .bg(if active {
            pal.accent_soft
        } else {
            pal.titlebar_bg
        })
        .text_color(if active { pal.accent } else { pal.fg_muted })
        .hover(|s| s.bg(pal.badge_bg).text_color(pal.fg))
        .on_click(on_click)
        .child(label.to_string())
}
