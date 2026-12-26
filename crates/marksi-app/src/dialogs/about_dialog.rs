use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::update::{check_for_updates, UpdateStatus};

use crate::app_state::StudioApp;
use crate::tab_state::ActiveModal;
use crate::theme::StudioPalette;

pub fn render_about_dialog(
    app: &StudioApp,
    update_status: Option<&str>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let version = marksi_core::APP_VERSION;

    div()
        .id("about-modal")
        .w(px(440.0))
        .p(px(18.0))
        .rounded(px(12.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(pal.border)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(pal.fg)
                        .child(format!("MarkSI v{version}")),
                )
                .child(
                    div()
                        .id("about-close")
                        .cursor_pointer()
                        .text_color(pal.fg_muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_modal = ActiveModal::None;
                            cx.notify();
                        }))
                        .child("×"),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(pal.fg_muted)
                .child("Pure Rust + GPUI native Markdown studio · MIT License · Local-first & zero WebView attack surface."),
        )
        .when_some(update_status, |el, msg| {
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
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(
                    div()
                        .id("about-check-update")
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(pal.accent_soft)
                        .text_xs()
                        .text_color(pal.accent)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let status = match check_for_updates(marksi_core::APP_VERSION) {
                                UpdateStatus::Available { release, .. } => {
                                    format!("Update available: {}", release.tag)
                                }
                                UpdateStatus::Current { .. } => {
                                    "You are on the latest version.".to_string()
                                }
                                UpdateStatus::Error { message, .. } => message,
                            };
                            this.active_modal = ActiveModal::About {
                                update_status: Some(status),
                            };
                            cx.notify();
                        }))
                        .child(app.t("Check for Updates")),
                ),
        )
}
