use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::update::display_version;

use crate::app_state::StudioApp;
use crate::dialogs::widgets::{compact_button, modal_close_corner};
use crate::tab_state::ToastTone;
use crate::theme::{StudioPalette, FONT_BRAND_SERIF, FONT_MONO, RADIUS_LG, RADIUS_SM};

const THIRD_PARTY_NOTICES: &str = include_str!("../../../../THIRD_PARTY_NOTICES.md");
const GITHUB_PROJECT_URL: &str = "https://github.com/fuzhengqu/marksi";
const GITHUB_ISSUES_URL: &str = "https://github.com/fuzhengqu/marksi/issues";

/// 1:1 port of `AboutDialog` inside `main:src/components/MenuOverlay.tsx` + `.about-dialog` CSS.
/// Performs zero network requests when opened.
pub fn render_about_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let version = display_version(marksi_core::APP_VERSION);
    let notices_open = app.dialogs.about.notices_open;
    let hover_fg = pal.fg;

    let notice_chunks: Vec<String> = if notices_open {
        THIRD_PARTY_NOTICES
            .lines()
            .collect::<Vec<_>>()
            .chunks(60)
            .map(|c| c.join("\n"))
            .collect()
    } else {
        Vec::new()
    };

    div()
        .id("about-dialog")
        .relative()
        .w(px(390.0))
        .max_h(px(640.0))
        .pt(px(28.0))
        .px(px(28.0))
        .pb(px(24.0))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(pal.border)
        .bg(pal.bg_elevated)
        .shadow_lg()
        .flex()
        .flex_col()
        .items_center()
        // Top-right close button only
        .child(modal_close_corner(
            "about-close",
            pal,
            cx.listener(|this, _, _, cx| {
                this.dialogs.close_all();
                cx.notify();
            }),
        ))
        // 54×54 Georgia serif 'M' mark (`.about-mark`)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(54.0))
                .h(px(54.0))
                .mb(px(15.0))
                .rounded(px(15.0))
                .bg(pal.accent)
                .font_family(FONT_BRAND_SERIF)
                .text_size(px(29.0))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.brand_mark_fg)
                .child("M"),
        )
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg)
                .child("MarkSI"),
        )
        .child(
            div()
                .mt(px(3.0))
                .text_size(px(11.0))
                .text_color(pal.fg_faint)
                .child(app.t_args("Version {version}", &[("version", version)])),
        )
        .child(
            div()
                .mt(px(16.0))
                .max_w(px(300.0))
                .text_size(px(12.0))
                .line_height(px(19.0))
                .text_color(pal.fg_muted)
                .text_center()
                .child(app.t(
                    "A focused, local-first Markdown studio for Windows and Linux. Your words stay in plain text and on your machine.",
                )),
        )
        // Meta badges (`.about-meta`)
        .child(
            div()
                .mt(px(16.0))
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(6.0))
                .child(meta_pill(app.t("MIT license"), pal))
                .child(meta_pill(app.t("No account"), pal))
                .child(meta_pill(app.t("No telemetry"), pal)),
        )
        // GitHub project & issue links (`.about-links`)
        .child(
            div()
                .mt(px(12.0))
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(6.0))
                .child(compact_button(
                    "about-github-project",
                    app.t("GitHub project"),
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        open_about_url(this, GITHUB_PROJECT_URL, cx);
                    }),
                ))
                .child(compact_button(
                    "about-report-issue",
                    app.t("Report an issue"),
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        open_about_url(this, GITHUB_ISSUES_URL, cx);
                    }),
                )),
        )
        // Collapsible Third-party notices (`.about-notices`)
        .child(
            div()
                .mt(px(16.0))
                .pt(px(12.0))
                .w_full()
                .border_t_1()
                .border_color(pal.border)
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("about-notices-toggle")
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(11.0))
                        .text_color(pal.fg_muted)
                        .hover(move |s| s.text_color(hover_fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dialogs.about.notices_open = !this.dialogs.about.notices_open;
                            cx.notify();
                        }))
                        .child(if notices_open { "▾" } else { "▸" })
                        .child(app.t("Third-party notices")),
                )
                .when(notices_open, |el| {
                    el.child(
                        div()
                            .id("about-notices-content")
                            .mt(px(10.0))
                            .max_h(px(260.0))
                            .overflow_y_scroll()
                            .track_scroll(&app.dialogs.about.notices_scroll)
                            .p(px(10.0))
                            .rounded(px(RADIUS_SM))
                            .border_1()
                            .border_color(pal.border)
                            .bg(pal.bg)
                            .font_family(FONT_MONO)
                            .text_size(px(9.5))
                            .line_height(px(14.0))
                            .text_color(pal.fg_muted)
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .children(notice_chunks.into_iter().map(|chunk| div().child(chunk))),
                    )
                }),
        )
}

fn meta_pill(label: String, pal: &StudioPalette) -> impl IntoElement {
    div()
        .px(px(7.0))
        .py(px(3.0))
        .rounded_full()
        .border_1()
        .border_color(pal.border)
        .text_size(px(9.5))
        .text_color(pal.fg_faint)
        .child(label)
}

fn open_about_url(app: &mut StudioApp, url: &str, cx: &mut Context<StudioApp>) {
    if let Err(err) = app.open_external_link(url) {
        let msg = app.t_args("Could not open link: {error}", &[("error", err)]);
        app.show_toast(msg, ToastTone::Error, cx);
    }
    cx.notify();
}
