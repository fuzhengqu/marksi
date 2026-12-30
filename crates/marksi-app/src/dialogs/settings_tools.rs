use gpui::{div, prelude::*, px, ClipboardItem, Context, IntoElement};
use marksi_core::security::TrustedToolsConfig;
use marksi_core::settings::{parse_settings_json, serialize_settings};
use marksi_render::pandoc::detect_pandoc_version;

use crate::app_state::StudioApp;
use crate::dialogs::settings_files::focus_input;
use crate::dialogs::state::DialogInputField;
use crate::dialogs::widgets::{
    action_button, compact_button, section_heading, settings_note, settings_row,
    settings_row_stacked, text_input_box, ButtonVariant,
};
use crate::tab_state::ToastTone;
use crate::theme::StudioPalette;

/// Section 9: Custom export.
pub fn section_custom_export(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let active = app.dialogs.active_input;
    let prog = if !app.trusted_tools.custom_export_program.is_empty() {
        app.trusted_tools.custom_export_program.as_str()
    } else {
        app.settings.custom_export_program.as_str()
    };
    let args = if !app.trusted_tools.custom_export_args.is_empty() {
        app.trusted_tools.custom_export_args.as_str()
    } else {
        app.settings.custom_export_args.as_str()
    };

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading(">_", app.t("Custom export"), pal))
        .child(settings_row(
            app.t("Program"),
            app.t("Executable to run after HTML export."),
            text_input_box(
                "set-custom-export-program",
                prog,
                "pandoc",
                active == Some(DialogInputField::SettingsCustomExportProgram),
                Some(170.0),
                false,
                29.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    focus_input(this, DialogInputField::SettingsCustomExportProgram);
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row_stacked(
            app.t("Arguments"),
            app.t("One argument per line."),
            text_input_box(
                "set-custom-export-args",
                args,
                "{input}\n-o\n{input}.pdf",
                active == Some(DialogInputField::SettingsCustomExportArgs),
                None,
                true,
                82.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    focus_input(this, DialogInputField::SettingsCustomExportArgs);
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("Placeholders: {input}, {document}, {title}. The HTML file is written first; the command runs without a shell in the exported file's folder, and a non-zero exit code is reported."),
            false,
            pal,
        ))
}

/// Section 10: Pandoc.
pub fn section_pandoc(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let active = app.dialogs.active_input;
    let state = &app.dialogs.settings;
    let pandoc_path = if !app.trusted_tools.pandoc_path.is_empty() {
        app.trusted_tools.pandoc_path.as_str()
    } else {
        app.settings.pandoc_path.as_str()
    };

    let status_note = if state.pandoc_detecting {
        app.t("Checking Pandoc…")
    } else if let Some(ref version) = state.pandoc_detected {
        app.t_args("Detected: {version}", &[("version", version.clone())])
    } else if let Some(ref err) = state.pandoc_error {
        let clipped: String = err.chars().take(300).collect();
        app.t_args("Pandoc error: {error}", &[("error", clipped)])
    } else {
        app.t("Pandoc is not bundled. Install it separately or set its executable path.")
    };

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("📘", app.t("Pandoc"), pal))
        .child(settings_row_stacked(
            app.t("Pandoc executable"),
            app.t("Leave empty to use pandoc from PATH."),
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w_0().child(text_input_box(
                    "set-pandoc-path",
                    pandoc_path,
                    "pandoc",
                    active == Some(DialogInputField::SettingsPandocPath),
                    None,
                    false,
                    29.0,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        focus_input(this, DialogInputField::SettingsPandocPath);
                        cx.notify();
                    }),
                )))
                .child(action_button(
                    "set-pandoc-detect",
                    if state.pandoc_detecting {
                        app.t("Checking…")
                    } else {
                        app.t("Detect")
                    },
                    ButtonVariant::Default,
                    state.pandoc_detecting,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.dialogs.settings.pandoc_detecting = true;
                        this.dialogs.settings.pandoc_detected = None;
                        this.dialogs.settings.pandoc_error = None;
                        let mut tools = TrustedToolsConfig {
                            pandoc_path: this.trusted_tools.pandoc_path.clone(),
                            custom_export_program: this.trusted_tools.custom_export_program.clone(),
                            custom_export_args: this.trusted_tools.custom_export_args.clone(),
                        };
                        if tools.pandoc_path.trim().is_empty() {
                            tools.pandoc_path = this.settings.pandoc_path.clone();
                        }
                        cx.notify();
                        cx.spawn(async move |entity, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { detect_pandoc_version(&tools) })
                                .await;
                            let _ = entity.update(cx, |app, cx| {
                                app.dialogs.settings.pandoc_detecting = false;
                                match res {
                                    Ok(v) => app.dialogs.settings.pandoc_detected = Some(v),
                                    Err(e) => app.dialogs.settings.pandoc_error = Some(e),
                                }
                                cx.notify();
                            });
                        })
                        .detach();
                    }),
                )),
            pal,
        ))
        .child(settings_note(
            status_note,
            state.pandoc_error.is_some(),
            pal,
        ))
}

/// Section 11: Advanced JSON editor.
pub fn section_advanced(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let state = &app.dialogs.settings;
    let active = app.dialogs.active_input;
    let json_open = state.json_open;
    let json_text = state.json_text.clone();
    let json_error = state.json_error.clone();
    let json_warnings = state.json_warnings.clone();

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(section_heading("{}", app.t("Advanced"), pal))
        .child(settings_note(
            app.t("Edit the raw preferences as JSON. Only known settings are applied; invalid values are ignored with a warning."),
            false,
            pal,
        ))
        .child(div().flex().child(compact_button(
            "settings-json-toggle",
            if json_open {
                app.t("Hide settings JSON")
            } else {
                app.t("Edit settings JSON")
            },
            false,
            pal,
            cx.listener(|this, _, _, cx| {
                if this.dialogs.settings.json_open {
                    this.dialogs.settings.json_open = false;
                    if this.dialogs.active_input == Some(DialogInputField::SettingsJson) {
                        this.dialogs.active_input = None;
                    }
                } else {
                    this.dialogs.settings.json_text = serialize_settings(&this.settings);
                    this.dialogs.settings.json_error = None;
                    this.dialogs.settings.json_warnings.clear();
                    this.dialogs.settings.json_open = true;
                }
                cx.notify();
            }),
        )))
        .when(json_open, |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(text_input_box(
                        "settings-json-textarea",
                        &json_text,
                        "{}",
                        active == Some(DialogInputField::SettingsJson),
                        None,
                        true,
                        260.0,
                        pal,
                        cx.listener(|this, _, _, cx| {
                            focus_input(this, DialogInputField::SettingsJson);
                            cx.notify();
                        }),
                    ))
                    .when_some(json_error, |box_el, err| {
                        box_el.child(
                            div()
                                .text_size(px(11.0))
                                .text_color(pal.danger)
                                .child(err),
                        )
                    })
                    .when(!json_warnings.is_empty(), |box_el| {
                        box_el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .children(json_warnings.into_iter().map(|w| {
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(pal.danger)
                                        .child(w)
                                })),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(action_button(
                                "settings-json-reload",
                                app.t("Reload current"),
                                ButtonVariant::Quiet,
                                false,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    this.dialogs.settings.json_text =
                                        serialize_settings(&this.settings);
                                    this.dialogs.settings.json_error = None;
                                    this.dialogs.settings.json_warnings.clear();
                                    cx.notify();
                                }),
                            ))
                            .child(action_button(
                                "settings-json-copy",
                                app.t("Copy JSON"),
                                ButtonVariant::Quiet,
                                false,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        this.dialogs.settings.json_text.clone(),
                                    ));
                                    let msg = this.t("Settings JSON copied.");
                                    this.show_toast(msg, ToastTone::Success, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(action_button(
                                "settings-json-apply",
                                app.t("Apply JSON"),
                                ButtonVariant::Primary,
                                false,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    match parse_settings_json(
                                        &this.dialogs.settings.json_text,
                                        &this.settings,
                                    ) {
                                        Ok(parsed) => {
                                            this.settings = parsed.settings;
                                            this.trusted_tools =
                                                this.settings.to_trusted_tools_config();
                                            this.save_settings();
                                            this.dialogs.settings.json_text =
                                                serialize_settings(&this.settings);
                                            this.dialogs.settings.json_warnings = parsed.warnings;
                                            this.dialogs.settings.json_error = None;
                                            let msg = this.t("Settings applied.");
                                            this.show_toast(msg, ToastTone::Success, cx);
                                        }
                                        Err(err) => {
                                            this.dialogs.settings.json_error = Some(err);
                                            this.dialogs.settings.json_warnings.clear();
                                        }
                                    }
                                    cx.notify();
                                }),
                            )),
                    ),
            )
        })
}
