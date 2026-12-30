use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::i18n::LANGUAGES;
use marksi_core::markdown::TextDirection;
use marksi_core::settings::{zoom_percent, ThemeMode, ZOOM_MAX, ZOOM_MIN};

use crate::app_state::StudioApp;
use crate::dialogs::state::SelectDropdownId;
use crate::dialogs::widgets::{
    compact_button, range_slider, section_heading, select_control, settings_note, settings_row,
};
use crate::tab_state::ToastTone;
use crate::theme::StudioPalette;

fn toggle_select(app: &mut StudioApp, id: SelectDropdownId) {
    app.dialogs.open_select = if app.dialogs.open_select == Some(id) {
        None
    } else {
        Some(id)
    };
}

fn theme_code(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::System => "system",
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::Sepia => "sepia",
        ThemeMode::Contrast => "contrast",
    }
}

fn theme_label(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::System => "System",
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
        ThemeMode::Sepia => "Sepia",
        ThemeMode::Contrast => "High contrast",
    }
}

fn direction_code(dir: TextDirection) -> &'static str {
    match dir {
        TextDirection::Auto => "auto",
        TextDirection::Ltr => "ltr",
        TextDirection::Rtl => "rtl",
    }
}

fn direction_label(dir: TextDirection) -> &'static str {
    match dir {
        TextDirection::Auto => "Automatic",
        TextDirection::Ltr => "Left to right",
        TextDirection::Rtl => "Right to left",
    }
}

/// Section 1: Appearance (exact 1:1 port of `SettingsDialog.tsx`).
pub fn section_appearance(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let settings = &app.settings;
    let state = &app.dialogs.settings;
    let open_sel = app.dialogs.open_select;

    let theme_options = vec![
        ("system".to_string(), app.t("System")),
        ("light".to_string(), app.t("Light")),
        ("dark".to_string(), app.t("Dark")),
        ("sepia".to_string(), app.t("Sepia")),
        ("contrast".to_string(), app.t("High contrast")),
    ];
    let dir_options = vec![
        ("auto".to_string(), app.t("Automatic")),
        ("ltr".to_string(), app.t("Left to right")),
        ("rtl".to_string(), app.t("Right to left")),
    ];
    let mut custom_theme_options = vec![(String::new(), app.t("None"))];
    for ct in &app.custom_themes {
        custom_theme_options.push((ct.name.clone(), ct.name.clone()));
    }
    let current_ct_label = if settings.custom_theme.is_empty() {
        app.t("None")
    } else {
        settings.custom_theme.clone()
    };
    let missing_theme = !settings.custom_theme.is_empty()
        && !state.themes_loading
        && !app
            .custom_themes
            .iter()
            .any(|t| t.name == settings.custom_theme);
    let zoom_pct = zoom_percent(settings.zoom_level);
    let hover_fg = pal.fg;

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("Aa", app.t("Appearance"), pal))
        .child(settings_row(
            app.t("Theme"),
            app.t("Follow the operating system or choose a fixed appearance."),
            select_control(
                "settings-theme-select",
                app.t(theme_label(settings.theme)),
                theme_options,
                theme_code(settings.theme),
                open_sel == Some(SelectDropdownId::SettingsTheme),
                false,
                130.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    toggle_select(this, SelectDropdownId::SettingsTheme);
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            let mode = match val.as_str() {
                                "light" => ThemeMode::Light,
                                "dark" => ThemeMode::Dark,
                                "sepia" => ThemeMode::Sepia,
                                "contrast" => ThemeMode::Contrast,
                                _ => ThemeMode::System,
                            };
                            this.set_theme(mode);
                            this.save_settings();
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Text direction"),
            app.t("Automatic follows the first strong character in the document. Code and math stay left to right."),
            select_control(
                "settings-direction-select",
                app.t(direction_label(settings.text_direction)),
                dir_options,
                direction_code(settings.text_direction),
                open_sel == Some(SelectDropdownId::SettingsTextDirection),
                false,
                130.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    toggle_select(this, SelectDropdownId::SettingsTextDirection);
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.settings.text_direction = match val.as_str() {
                                "ltr" => TextDirection::Ltr,
                                "rtl" => TextDirection::Rtl,
                                _ => TextDirection::Auto,
                            };
                            this.save_settings();
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Custom CSS theme"),
            app.t("Load a local .css file from the themes folder."),
            select_control(
                "settings-custom-theme-select",
                current_ct_label,
                custom_theme_options,
                &settings.custom_theme,
                open_sel == Some(SelectDropdownId::SettingsCustomTheme),
                false,
                130.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    toggle_select(this, SelectDropdownId::SettingsCustomTheme);
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.settings.custom_theme = val;
                            this.save_settings();
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .pt(px(2.0))
                .pb(px(8.0))
                .child(compact_button(
                    "reload-custom-themes",
                    if state.themes_loading {
                        app.t("Loading themes…")
                    } else {
                        app.t("Reload themes")
                    },
                    state.themes_loading,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.dialogs.settings.themes_loading = true;
                        this.dialogs.settings.themes_error = None;
                        if let Err(err) = this.reload_custom_themes() {
                            this.dialogs.settings.themes_error = Some(err);
                        }
                        this.dialogs.settings.themes_loading = false;
                        cx.notify();
                    }),
                ))
                .child(compact_button(
                    "open-custom-themes-folder",
                    app.t("Open themes folder"),
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if let Err(err) = this.open_custom_themes_folder() {
                            this.show_toast(err, ToastTone::Error, cx);
                        }
                        cx.notify();
                    }),
                )),
        )
        .when_some(state.themes_error.clone(), |el, err| {
            el.child(
                div()
                    .text_size(px(11.0))
                    .text_color(pal.danger)
                    .child(err),
            )
        })
        .when(missing_theme, |el| {
            el.child(
                div()
                    .text_size(px(11.0))
                    .text_color(pal.danger)
                    .child(app.t_args(
                        "Theme file not found: {name}",
                        &[("name", settings.custom_theme.clone())],
                    )),
            )
        })
        .child(settings_note(
            app.t("Remote @import rules and every non-data url() are removed before a theme is applied. Only load CSS files that you trust."),
            false,
            pal,
        ))
        .child(settings_row(
            app.t("Language"),
            app.t("Interface language"),
            div()
                .flex()
                .flex_none()
                .gap(px(2.0))
                .p(px(2.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(pal.border)
                .bg(pal.sidebar_bg)
                .children(LANGUAGES.iter().enumerate().map(|(idx, &lang)| {
                    let active = settings.language == lang;
                    div()
                        .id(("settings-lang", idx))
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_w(px(54.0))
                        .h(px(25.0))
                        .px(px(8.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .text_size(px(10.5))
                        .when(active, |b| {
                            b.bg(pal.bg_elevated)
                                .shadow_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.accent)
                        })
                        .when(!active, |b| {
                            b.text_color(pal.fg_muted)
                                .hover(move |s| s.text_color(hover_fg))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings.language = lang;
                            this.save_settings();
                            cx.notify();
                        }))
                        .child(lang.display_label())
                })),
            pal,
        ))
        .child(settings_row(
            app.t("Editor text size"),
            format!("{}px", settings.editor_font_size),
            range_slider(
                "settings-font-size",
                i32::from(settings.editor_font_size),
                14,
                22,
                1,
                pal,
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.settings.editor_font_size = val.clamp(14, 22) as u16;
                            this.save_settings();
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Interface zoom"),
            format!("{}% · {}", zoom_pct, app.t("Scale the whole window.")),
            range_slider(
                "settings-zoom",
                i32::from(zoom_pct),
                (ZOOM_MIN * 100.0).round() as i32,
                (ZOOM_MAX * 100.0).round() as i32,
                10,
                pal,
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.settings.zoom_level = (val as f32 / 100.0).clamp(ZOOM_MIN, ZOOM_MAX);
                            this.save_settings();
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Writing column"),
            format!("{}px", settings.content_width),
            range_slider(
                "settings-content-width",
                i32::from(settings.content_width),
                680,
                1100,
                20,
                pal,
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.settings.content_width = val.clamp(680, 1100) as u16;
                            this.save_settings();
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
}
