use std::path::Path;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::security::TrustedToolsConfig;
use marksi_render::pandoc::{detect_pandoc_version, pandoc_export};

use crate::app_state::StudioApp;
use crate::dialogs::state::SelectDropdownId;
use crate::dialogs::widgets::{
    action_button, dialog_card, dialog_header, section_heading, select_control, settings_note,
    settings_row, ButtonVariant,
};
use crate::tab_state::ToastTone;
use crate::theme::StudioPalette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PandocFormat {
    #[default]
    Docx,
    Odt,
    Epub,
    Latex,
    Rtf,
}

#[derive(Debug, Clone, Copy)]
pub struct PandocFormatInfo {
    pub id: PandocFormat,
    pub code: &'static str,
    pub extension: &'static str,
    pub label: &'static str,
    pub filter_name: &'static str,
}

/// Exact 5 Pandoc output formats from `main:src/lib/pandoc.ts`.
pub const PANDOC_FORMATS: &[PandocFormatInfo] = &[
    PandocFormatInfo {
        id: PandocFormat::Docx,
        code: "docx",
        extension: "docx",
        label: "Word document (.docx)",
        filter_name: "Word document",
    },
    PandocFormatInfo {
        id: PandocFormat::Odt,
        code: "odt",
        extension: "odt",
        label: "OpenDocument text (.odt)",
        filter_name: "OpenDocument text",
    },
    PandocFormatInfo {
        id: PandocFormat::Epub,
        code: "epub",
        extension: "epub",
        label: "EPUB book (.epub)",
        filter_name: "EPUB book",
    },
    PandocFormatInfo {
        id: PandocFormat::Latex,
        code: "latex",
        extension: "tex",
        label: "LaTeX document (.tex)",
        filter_name: "LaTeX document",
    },
    PandocFormatInfo {
        id: PandocFormat::Rtf,
        code: "rtf",
        extension: "rtf",
        label: "Rich Text Format (.rtf)",
        filter_name: "Rich Text Format",
    },
];

impl PandocFormat {
    pub fn info(self) -> PandocFormatInfo {
        PANDOC_FORMATS
            .iter()
            .copied()
            .find(|f| f.id == self)
            .unwrap_or(PANDOC_FORMATS[0])
    }

    pub fn from_code(code: &str) -> Self {
        PANDOC_FORMATS
            .iter()
            .find(|f| f.code == code)
            .map(|f| f.id)
            .unwrap_or(Self::Docx)
    }
}

pub fn pandoc_export_name(document_name: &str, format: PandocFormat) -> String {
    let base = document_name
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(document_name)
        .trim();
    let stem = if base.is_empty() { "Untitled" } else { base };
    format!("{stem}.{}", format.info().extension)
}

fn effective_tools(app: &StudioApp) -> TrustedToolsConfig {
    let mut tools = app.trusted_tools.clone();
    if tools.pandoc_path.trim().is_empty() && !app.settings.pandoc_path.trim().is_empty() {
        tools.pandoc_path = app.settings.pandoc_path.clone();
    }
    tools
}

fn spawn_pandoc_probe(app: &StudioApp, cx: &mut Context<StudioApp>) {
    let tools = effective_tools(app);
    cx.spawn(async move |this, cx| {
        let result = cx
            .background_executor()
            .spawn(async move { detect_pandoc_version(&tools) })
            .await;
        let _ = this.update(cx, |app, cx| {
            app.dialogs.pandoc.detecting = false;
            match result {
                Ok(version) => {
                    app.dialogs.pandoc.detected = Some(version);
                    app.dialogs.pandoc.detect_error = None;
                }
                Err(err) => {
                    app.dialogs.pandoc.detected = None;
                    app.dialogs.pandoc.detect_error = Some(err);
                }
            }
            cx.notify();
        });
    })
    .detach();
}

/// 1:1 port of `main:src/components/PandocDialog.tsx` + `.pandoc-dialog` CSS.
pub fn render_pandoc_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let state = &app.dialogs.pandoc;
    if !state.probe_queued.get() {
        state.probe_queued.set(true);
        spawn_pandoc_probe(app, cx);
    }

    let has_content = !app.active_tab().text().trim().is_empty();
    let format = state.format;
    let info = format.info();
    let detecting = state.detecting;
    let detected = state.detected.clone();
    let detect_error = state.detect_error.clone();
    let busy = state.busy;
    let is_ready = detected.is_some();
    let format_open = app.dialogs.open_select == Some(SelectDropdownId::PandocFormat);

    let status_desc = if detecting {
        app.t("Checking Pandoc…")
    } else if let Some(ref version) = detected {
        app.t_args("Detected: {version}", &[("version", version.clone())])
    } else {
        app.t("Pandoc was not found. Set its path in Preferences.")
    };

    let status_badge = if is_ready {
        app.t("Ready")
    } else if detecting {
        "…".to_string()
    } else {
        app.t("Unavailable")
    };

    let format_options: Vec<(String, String)> = PANDOC_FORMATS
        .iter()
        .map(|entry| (entry.code.to_string(), app.t(entry.label)))
        .collect();

    dialog_card("pandoc-dialog", 560.0, 680.0, pal)
        .child(dialog_header(
            "📘",
            false,
            app.t("Export with Pandoc"),
            app.t("Convert the current Markdown with an external Pandoc."),
            "pandoc-close",
            busy,
            pal,
            cx.listener(|this, _, _, cx| {
                if !this.dialogs.pandoc.busy {
                    this.dialogs.close_all();
                    cx.notify();
                }
            }),
        ))
        .child(
            div()
                .flex_1()
                .px(px(22.0))
                .pb(px(8.0))
                .flex()
                .flex_col()
                // Section 1: Pandoc
                .child(
                    div()
                        .pt(px(16.0))
                        .pb(px(14.0))
                        .border_b_1()
                        .border_color(pal.border)
                        .flex()
                        .flex_col()
                        .child(section_heading("📘", app.t("Pandoc"), pal))
                        .child(settings_row(
                            app.t("Status"),
                            status_desc,
                            div()
                                .flex_none()
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded_full()
                                .border_1()
                                .border_color(if is_ready { pal.accent } else { pal.border })
                                .bg(if is_ready {
                                    pal.accent_soft
                                } else {
                                    gpui::transparent_black()
                                })
                                .text_size(px(9.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if is_ready { pal.accent } else { pal.fg_faint })
                                .child(status_badge.to_uppercase()),
                            pal,
                        ))
                        .when_some(detect_error, |el, err| {
                            let clipped: String = err.chars().take(300).collect();
                            el.child(settings_note(
                                app.t_args("Pandoc error: {error}", &[("error", clipped)]),
                                true,
                                pal,
                            ))
                        }),
                )
                // Section 2: Output
                .child(
                    div()
                        .pt(px(16.0))
                        .pb(px(14.0))
                        .flex()
                        .flex_col()
                        .child(section_heading("📤", app.t("Output"), pal))
                        .child(settings_row(
                            app.t("Format"),
                            app.t("Written by Pandoc, then saved atomically."),
                            select_control(
                                "pandoc-format-select",
                                app.t(info.label),
                                format_options,
                                info.code,
                                format_open,
                                busy,
                                200.0,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    this.dialogs.open_select = if this.dialogs.open_select
                                        == Some(SelectDropdownId::PandocFormat)
                                    {
                                        None
                                    } else {
                                        Some(SelectDropdownId::PandocFormat)
                                    };
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().downgrade();
                                    move |code, _, cx| {
                                        let _ = entity.update(cx, |this, cx| {
                                            this.dialogs.pandoc.format =
                                                PandocFormat::from_code(&code);
                                            this.dialogs.open_select = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            ),
                            pal,
                        ))
                        .child(settings_note(
                            app.t("Pandoc is not bundled. It runs as an external program and may fetch remote images referenced by the document. Save the document first if it uses relative local images."),
                            false,
                            pal,
                        )),
                )
                .when(!has_content, |el| {
                    el.child(settings_note(
                        app.t("Add some content before exporting."),
                        true,
                        pal,
                    ))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .px(px(22.0))
                .py(px(12.0))
                .border_t_1()
                .border_color(pal.border)
                .bg(pal.titlebar_bg)
                .child(action_button(
                    "pandoc-cancel",
                    app.t("Cancel"),
                    ButtonVariant::Quiet,
                    busy,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if !this.dialogs.pandoc.busy {
                            this.dialogs.close_all();
                            cx.notify();
                        }
                    }),
                ))
                .child(action_button(
                    "pandoc-export-btn",
                    if busy {
                        app.t("Exporting…")
                    } else {
                        app.t("Export")
                    },
                    ButtonVariant::Primary,
                    busy || !is_ready || !has_content,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        run_pandoc_export(this, cx);
                    }),
                )),
        )
}

fn run_pandoc_export(app: &mut StudioApp, cx: &mut Context<StudioApp>) {
    let tab = app.active_tab();
    let content = tab.text();
    if content.trim().is_empty() {
        app.dialogs.close_all();
        cx.notify();
        return;
    }
    let format = app.dialogs.pandoc.format;
    let info = format.info();
    let default_name = pandoc_export_name(&tab.title, format);
    let mut dialog = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter(app.t(info.filter_name), &[info.extension]);
    if let Some(parent) = tab.path.as_deref().and_then(Path::parent) {
        dialog = dialog.set_directory(parent);
    }
    let Some(dest) = dialog.save_file() else {
        return;
    };

    let tools = effective_tools(app);
    let doc_path = tab.path.clone();
    let code = info.code;
    app.dialogs.pandoc.busy = true;
    cx.notify();

    cx.spawn(async move |this, cx| {
        let dest_clone = dest.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                pandoc_export(&tools, &content, doc_path.as_deref(), &dest_clone, code)
            })
            .await;
        let _ = this.update(cx, |app, cx| {
            app.dialogs.pandoc.busy = false;
            match result {
                Ok(_) => {
                    let name = dest
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| dest.to_string_lossy().into_owned());
                    app.dialogs.close_all();
                    let msg = app.t_args("Exported {name}", &[("name", name)]);
                    app.show_toast(msg, ToastTone::Success, cx);
                }
                Err(err) => {
                    app.show_toast(err, ToastTone::Error, cx);
                }
            }
            cx.notify();
        });
    })
    .detach();
}
