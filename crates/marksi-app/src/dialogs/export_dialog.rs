use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::settings::ExportProfile;

use crate::app_state::StudioApp;
use crate::tab_state::ActiveModal;
use crate::theme::StudioPalette;

pub fn render_export_dialog(
    app: &StudioApp,
    selected_format: &str,
    status: Option<&str>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let formats: &[(&str, &str)] = &[
        ("html", "Standalone HTML5 (CSP + SVG)"),
        ("pdf", "Paginated Native PDF 1.7"),
        ("png", "High-DPI Long PNG Image"),
        ("docx", "Word (.docx via Pandoc)"),
        ("epub", "EPUB E-Book (via Pandoc)"),
        ("latex", "LaTeX (.tex via Pandoc)"),
    ];
    let active_fmt = selected_format.to_string();
    let export_fmt = selected_format.to_string();

    div()
        .id("export-modal")
        .w(px(500.0))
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
                        .child(app.t("Export")),
                )
                .child(
                    div()
                        .id("export-close")
                        .cursor_pointer()
                        .text_color(pal.fg_muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_modal = ActiveModal::None;
                            cx.notify();
                        }))
                        .child("×"),
                ),
        )
        // Format selector
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .children(formats.iter().enumerate().map(|(idx, &(fmt, label))| {
                    let is_sel = fmt == active_fmt;
                    div()
                        .id(("export-fmt", idx))
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .bg(if is_sel { pal.accent_soft } else { pal.bg })
                        .border_1()
                        .border_color(if is_sel { pal.accent } else { pal.border })
                        .text_xs()
                        .text_color(if is_sel { pal.accent } else { pal.fg })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.active_modal = ActiveModal::Export {
                                selected_format: fmt.to_string(),
                                status: None,
                            };
                            cx.notify();
                        }))
                        .child(label)
                })),
        )
        // Print profile preset pills
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_xs()
                .child(div().text_color(pal.fg_muted).child(app.t("Profile:")))
                .children(
                    [
                        (ExportProfile::Document, "Document"),
                        (ExportProfile::Print, "Print (A4 + Page #)"),
                        (ExportProfile::Minimal, "Minimal"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (prof, lbl))| {
                        let active = app.settings.export_options.profile == prof;
                        div()
                            .id(("exp-prof", idx))
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(px(5.0))
                            .cursor_pointer()
                            .bg(if active {
                                pal.accent_soft
                            } else {
                                pal.badge_bg
                            })
                            .text_color(if active { pal.accent } else { pal.fg_muted })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.settings.export_options =
                                    marksi_core::settings::ExportOptions::preset(prof);
                                this.save_settings();
                                cx.notify();
                            }))
                            .child(lbl)
                    }),
                ),
        )
        .when_some(status, |el, msg| {
            el.child(
                div()
                    .p(px(8.0))
                    .rounded(px(6.0))
                    .bg(pal.accent_soft)
                    .text_xs()
                    .text_color(pal.accent)
                    .child(msg.to_string()),
            )
        })
        // Export CTA
        .child(
            div().flex().justify_end().gap(px(8.0)).child(
                div()
                    .id("export-run-btn")
                    .px(px(14.0))
                    .py(px(6.0))
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .bg(pal.accent)
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pal.bg_elevated)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let ext = if export_fmt == "latex" {
                            "tex"
                        } else {
                            export_fmt.as_str()
                        };
                        let default_name =
                            format!("{}.{ext}", this.active_tab().title.trim_end_matches(".md"));
                        if let Some(dest) = rfd::FileDialog::new()
                            .set_file_name(&default_name)
                            .save_file()
                        {
                            let msg = match this.export_active(&export_fmt, &dest) {
                                Ok(ok) => ok,
                                Err(err) => err,
                            };
                            this.active_modal = ActiveModal::Export {
                                selected_format: export_fmt.clone(),
                                status: Some(msg),
                            };
                            cx.notify();
                        }
                    }))
                    .child(app.t("Export Now")),
            ),
        )
}
