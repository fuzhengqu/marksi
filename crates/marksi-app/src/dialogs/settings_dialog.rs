use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, Window};
use marksi_core::i18n::Language;
use marksi_core::settings::ThemeMode;

use crate::app_state::StudioApp;
use crate::tab_state::ActiveModal;
use crate::theme::StudioPalette;

pub fn render_settings_dialog(
    app: &StudioApp,
    active_tab: usize,
    pal: &StudioPalette,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tabs = ["Appearance", "Editor", "Security & Tools", "Language"];

    div()
        .id("settings-modal")
        .w(px(560.0))
        .p(px(16.0))
        .rounded(px(12.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(pal.border)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(app.t("Preferences")),
                )
                .child(
                    div()
                        .id("settings-close")
                        .cursor_pointer()
                        .text_color(pal.fg_muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_modal = ActiveModal::None;
                            cx.notify();
                        }))
                        .child("×"),
                ),
        )
        // Tab switcher
        .child(
            div()
                .flex()
                .gap(px(6.0))
                .children(tabs.iter().enumerate().map(|(idx, lbl)| {
                    let sel = idx == active_tab;
                    div()
                        .id(("set-tab", idx))
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .text_xs()
                        .bg(if sel { pal.accent_soft } else { pal.badge_bg })
                        .text_color(if sel { pal.accent } else { pal.fg_muted })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.active_modal = ActiveModal::Settings { tab: idx };
                            cx.notify();
                        }))
                        .child(*lbl)
                })),
        )
        // Tab 0: Appearance
        .when(active_tab == 0, |el| {
            let modes = [
                (ThemeMode::System, "System"),
                (ThemeMode::Light, "Warm Paper Light"),
                (ThemeMode::Dark, "Blue-Graphite Dark"),
                (ThemeMode::Sepia, "Sepia"),
                (ThemeMode::Contrast, "High Contrast"),
            ];
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(modes.into_iter().enumerate().map(|(idx, (mode, name))| {
                                let is_sel =
                                    app.active_custom_theme.is_none() && app.settings.theme == mode;
                                div()
                                    .id(("theme-opt", idx))
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .text_xs()
                                    .bg(if is_sel { pal.accent_soft } else { pal.bg })
                                    .border_1()
                                    .border_color(if is_sel { pal.accent } else { pal.border })
                                    .text_color(if is_sel { pal.accent } else { pal.fg })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.active_custom_theme = None;
                                        this.settings.theme = mode;
                                        this.save_settings();
                                        cx.notify();
                                    }))
                                    .child(name)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(pal.fg)
                            .child(format!("Font size: {}px", app.settings.editor_font_size))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(6.0))
                                    .child(step_btn(
                                        "font-dec",
                                        "−",
                                        pal,
                                        cx.listener(|this, _, _, cx| {
                                            this.settings.editor_font_size =
                                                this.settings.editor_font_size.saturating_sub(1).max(12);
                                            this.save_settings();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(step_btn(
                                        "font-inc",
                                        "+",
                                        pal,
                                        cx.listener(|this, _, _, cx| {
                                            this.settings.editor_font_size =
                                                (this.settings.editor_font_size + 1).min(24);
                                            this.save_settings();
                                            cx.notify();
                                        }),
                                    )),
                            ),
                    ),
            )
        })
        // Tab 1: Editor toggles
        .when(active_tab == 1, |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(toggle_row(
                        "set-autopair",
                        "Auto-pair brackets & quotes",
                        app.settings.auto_pair,
                        pal,
                        cx.listener(|this, _, _, cx| {
                            this.settings.auto_pair = !this.settings.auto_pair;
                            this.save_settings();
                            cx.notify();
                        }),
                    ))
                    .child(toggle_row(
                        "set-smartpunc",
                        "CJK-aware smart punctuation",
                        app.settings.smart_punctuation,
                        pal,
                        cx.listener(|this, _, _, cx| {
                            this.settings.smart_punctuation = !this.settings.smart_punctuation;
                            this.save_settings();
                            cx.notify();
                        }),
                    ))
                    .child(toggle_row(
                        "set-linenums",
                        "Show line numbers in Source Mode",
                        app.settings.show_line_numbers_in_code,
                        pal,
                        cx.listener(|this, _, _, cx| {
                            this.settings.show_line_numbers_in_code =
                                !this.settings.show_line_numbers_in_code;
                            this.save_settings();
                            cx.notify();
                        }),
                    ))
                    .child(toggle_row(
                        "set-strict",
                        "Strict CommonMark / GFM mode",
                        app.settings.strict_mode,
                        pal,
                        cx.listener(|this, _, _, cx| {
                            this.settings.strict_mode = !this.settings.strict_mode;
                            this.save_settings();
                            cx.notify();
                        }),
                    )),
            )
        })
        // Tab 2: Security & Trusted External Tools
        .when(active_tab == 2, |el| {
            let pandoc = if app.trusted_tools.pandoc_path.is_empty() {
                "pandoc (PATH)".to_string()
            } else {
                app.trusted_tools.pandoc_path.clone()
            };
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(toggle_row(
                        "set-remote-img",
                        "Allow hardened remote HTTPS images (SSRF + DNS-pinned)",
                        app.settings.load_remote_images,
                        pal,
                        cx.listener(|this, _, _, cx| {
                            this.settings.load_remote_images = !this.settings.load_remote_images;
                            this.save_settings();
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .p(px(10.0))
                            .rounded(px(7.0))
                            .bg(pal.bg)
                            .border_1()
                            .border_color(pal.border)
                            .text_xs()
                            .text_color(pal.fg_muted)
                            .child(format!(
                                "Trusted Tools (machine-local only, never workspace): Pandoc = {pandoc}"
                            )),
                    ),
            )
        })
        // Tab 3: Language (`简体中文` / `繁體中文` / `English`)
        .when(active_tab == 3, |el| {
            let langs = [
                (Language::ZhHans, "简体中文"),
                (Language::ZhHant, "繁體中文"),
                (Language::En, "English"),
            ];
            el.child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .children(langs.into_iter().enumerate().map(|(idx, (lang, label))| {
                        let sel = app.settings.language == lang;
                        div()
                            .id(("lang-opt", idx))
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(7.0))
                            .cursor_pointer()
                            .text_xs()
                            .bg(if sel { pal.accent_soft } else { pal.bg })
                            .border_1()
                            .border_color(if sel { pal.accent } else { pal.border })
                            .text_color(if sel { pal.accent } else { pal.fg })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.settings.language = lang;
                                this.save_settings();
                                cx.notify();
                            }))
                            .child(label)
                    })),
            )
        })
}

fn toggle_row(
    id: &'static str,
    label: &'static str,
    enabled: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(7.0))
        .cursor_pointer()
        .bg(pal.bg)
        .border_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .justify_between()
        .text_xs()
        .on_click(on_click)
        .child(div().text_color(pal.fg).child(label))
        .child(
            div()
                .px(px(8.0))
                .py(px(2.0))
                .rounded(px(10.0))
                .bg(if enabled { pal.accent } else { pal.badge_bg })
                .text_color(if enabled {
                    pal.bg_elevated
                } else {
                    pal.fg_muted
                })
                .child(if enabled { "ON" } else { "OFF" }),
        )
}

fn step_btn(
    id: &'static str,
    label: &'static str,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .cursor_pointer()
        .bg(pal.badge_bg)
        .text_color(pal.fg)
        .on_click(on_click)
        .child(label)
}
