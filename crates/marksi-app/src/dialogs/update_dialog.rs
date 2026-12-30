use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::update::{check_for_updates, display_version, UpdateStatus};

use crate::app_state::StudioApp;
use crate::dialogs::time_fmt::format_iso_date;
use crate::dialogs::widgets::{action_button, modal_close_corner, ButtonVariant};
use crate::tab_state::ToastTone;
use crate::theme::{StudioPalette, FONT_MONO, RADIUS_LG, RADIUS_MD, STATUSBAR_HEIGHT};

const UPDATE_CHECK_INTERVAL_MS: u64 = 24 * 60 * 60 * 1000;
const AUTO_UPDATE_DELAY_MS: u64 = 5_000;

fn should_check_updates_now(data_dir: &Path) -> bool {
    let stamp = fs::read_to_string(data_dir.join("last-update-check.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let now = now_ms();
    stamp == 0 || now.saturating_sub(stamp) >= UPDATE_CHECK_INTERVAL_MS
}

fn mark_update_checked(data_dir: &Path) {
    let _ = fs::create_dir_all(data_dir);
    let _ = fs::write(data_dir.join("last-update-check.txt"), now_ms().to_string());
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn spawn_auto_update_check(app: &StudioApp, cx: &mut Context<StudioApp>) {
    let data_dir = app.data_dir.clone();
    if !should_check_updates_now(&data_dir) {
        return;
    }
    cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(AUTO_UPDATE_DELAY_MS))
            .await;
        let result = cx
            .background_executor()
            .spawn(async move {
                mark_update_checked(&data_dir);
                check_for_updates(marksi_core::APP_VERSION)
            })
            .await;
        if let UpdateStatus::Available { release, .. } = result {
            let _ = this.update(cx, |app, cx| {
                if app.settings.check_updates_automatically {
                    app.dialogs.set_available_update(Some(release));
                    cx.notify();
                }
            });
        }
    })
    .detach();
}

fn spawn_update_check(cx: &mut Context<StudioApp>) {
    cx.spawn(async move |this, cx| {
        let result = cx
            .background_executor()
            .spawn(async move { check_for_updates(marksi_core::APP_VERSION) })
            .await;
        let _ = this.update(cx, |app, cx| {
            app.dialogs.update.result = Some(result);
            app.dialogs.update.checking = false;
            cx.notify();
        });
    })
    .detach();
}

/// 1:1 port of `main:src/components/UpdateDialog.tsx` + `.update-dialog` CSS.
pub fn render_update_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let state = &app.dialogs.update;
    if !state.check_queued.get() {
        state.check_queued.set(true);
        spawn_update_check(cx);
    }

    let checking = state.checking;
    let result = state.result.clone();
    let language = app.language();

    div()
        .id("update-dialog")
        .relative()
        .w(px(460.0))
        .max_h(px(640.0))
        .pt(px(26.0))
        .px(px(26.0))
        .pb(px(22.0))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(pal.border)
        .bg(pal.bg_elevated)
        .shadow_lg()
        .flex()
        .flex_col()
        .child(modal_close_corner(
            "update-close",
            pal,
            cx.listener(|this, _, _, cx| {
                this.dialogs.close_all();
                cx.notify();
            }),
        ))
        // Centered 46×46 mark (`.update-dialog-mark`)
        .child(
            div().flex().justify_center().mb(px(12.0)).child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(46.0))
                    .h(px(46.0))
                    .rounded(px(13.0))
                    .bg(pal.accent_soft)
                    .text_size(px(20.0))
                    .text_color(pal.accent)
                    .child("↻"),
            ),
        )
        .child(
            div()
                .flex()
                .justify_center()
                .text_size(px(19.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg)
                .child(app.t("Check for updates")),
        )
        // Checking state
        .when(checking, |el| {
            el.child(
                div()
                    .mt(px(14.0))
                    .text_size(px(13.0))
                    .line_height(px(20.0))
                    .text_color(pal.fg_muted)
                    .child(app.t("Checking for updates…")),
            )
        })
        // Result states
        .when(!checking, |el| match result {
            Some(UpdateStatus::Available { current, release }) => {
                let version = release.tag.trim_start_matches('v').to_string();
                let published = release
                    .published_at
                    .as_deref()
                    .and_then(|iso| format_iso_date(iso, language));
                let meta = match published {
                    Some(date) => format!(
                        "{} · {}",
                        app.t_args("You are using {current}.", &[("current", current)]),
                        app.t_args("Published {date}", &[("date", date)])
                    ),
                    None => app.t_args("You are using {current}.", &[("current", current)]),
                };
                let notes: String = release.notes.chars().take(4000).collect();
                let has_notes = !notes.trim().is_empty();
                let release_url = release.url.clone();

                el.child(
                    div()
                        .mt(px(14.0))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.accent)
                        .child(
                            app.t_args("MarkSI {version} is available.", &[("version", version)]),
                        ),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(11.0))
                        .text_color(pal.fg_faint)
                        .child(meta),
                )
                .when(has_notes, |box_el| {
                    box_el
                        .child(
                            div()
                                .mt(px(16.0))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.fg_muted)
                                .child(app.t("Release notes")),
                        )
                        .child(
                            div()
                                .id("update-notes")
                                .mt(px(6.0))
                                .max_h(px(190.0))
                                .overflow_y_scroll()
                                .track_scroll(&app.dialogs.update.notes_scroll)
                                .p(px(10.0))
                                .rounded(px(7.0))
                                .border_1()
                                .border_color(pal.border)
                                .bg(pal.bg)
                                .font_family(FONT_MONO)
                                .text_size(px(10.5))
                                .line_height(px(16.0))
                                .text_color(pal.fg_muted)
                                .child(notes),
                        )
                })
                .child(
                    div()
                        .mt(px(18.0))
                        .flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(action_button(
                            "update-open-release",
                            app.t("Open GitHub release"),
                            ButtonVariant::Primary,
                            false,
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                if let Err(err) = this.open_external_link(&release_url) {
                                    let msg = this
                                        .t_args("Could not open link: {error}", &[("error", err)]);
                                    this.show_toast(msg, ToastTone::Error, cx);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(action_button(
                            "update-later",
                            app.t("Later"),
                            ButtonVariant::Quiet,
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.dialogs.close_all();
                                cx.notify();
                            }),
                        )),
                )
            }
            Some(UpdateStatus::Current { current, .. }) => el
                .child(
                    div()
                        .mt(px(14.0))
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .text_size(px(13.0))
                        .text_color(pal.accent)
                        .child("✓")
                        .child(app.t("You are up to date.")),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(11.0))
                        .text_color(pal.fg_faint)
                        .child(app.t_args("Current version: {version}", &[("version", current)])),
                )
                .child(
                    div()
                        .mt(px(18.0))
                        .flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(action_button(
                            "update-check-again",
                            app.t("Check again"),
                            ButtonVariant::Quiet,
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.dialogs.update.checking = true;
                                this.dialogs.update.result = None;
                                this.dialogs.update.check_queued.set(true);
                                spawn_update_check(cx);
                                cx.notify();
                            }),
                        ))
                        .child(action_button(
                            "update-current-close",
                            app.t("Close"),
                            ButtonVariant::Quiet,
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.dialogs.close_all();
                                cx.notify();
                            }),
                        )),
                ),
            other => {
                let current = match other {
                    Some(UpdateStatus::Error { current, .. }) => current,
                    _ => display_version(marksi_core::APP_VERSION),
                };
                el.child(
                    div()
                        .mt(px(14.0))
                        .text_size(px(13.0))
                        .text_color(pal.danger)
                        .child(app.t("Could not check for updates. Try again later.")),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(11.0))
                        .text_color(pal.fg_faint)
                        .child(app.t_args("Current version: {version}", &[("version", current)])),
                )
                .child(
                    div()
                        .mt(px(18.0))
                        .flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(action_button(
                            "update-retry",
                            app.t("Retry"),
                            ButtonVariant::Quiet,
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.dialogs.update.checking = true;
                                this.dialogs.update.result = None;
                                this.dialogs.update.check_queued.set(true);
                                spawn_update_check(cx);
                                cx.notify();
                            }),
                        ))
                        .child(action_button(
                            "update-error-close",
                            app.t("Close"),
                            ButtonVariant::Quiet,
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.dialogs.close_all();
                                cx.notify();
                            }),
                        )),
                )
            }
        })
}

/// 1:1 port of `main:src/components/UpdateNotice.tsx` + `.update-notice` CSS.
/// Non-modal floating card at `right: 18px`, `bottom: statusbar-height + 14px`.
pub fn render_update_notice(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    if app.settings.check_updates_automatically && !app.dialogs.auto_update_queued.get() {
        app.dialogs.auto_update_queued.set(true);
        spawn_auto_update_check(app, cx);
    }
    let release = app.dialogs.available_update.as_ref()?;
    let version = release.tag.trim_start_matches('v').to_string();
    let tag_for_dismiss = release.tag.clone();
    let hover_bg = pal.hover;
    let hover_fg = pal.fg;

    Some(
        div()
            .id("update-notice")
            .absolute()
            .right(px(18.0))
            .bottom(px(STATUSBAR_HEIGHT + 14.0))
            .max_w(px(540.0))
            .pl(px(14.0))
            .pr(px(10.0))
            .py(px(10.0))
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(pal.border)
            .border_l_4()
            .bg(pal.bg_elevated)
            .shadow_lg()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(pal.fg)
                            .child(app.t("Update available")),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(pal.fg_muted)
                            .child(app.t_args(
                                "MarkSI {version} is ready to download.",
                                &[("version", version)],
                            )),
                    ),
            )
            .child(action_button(
                "update-notice-view",
                app.t("View update"),
                ButtonVariant::Primary,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.dialogs.available_update = None;
                    this.dialogs.open_update();
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .id("update-notice-close")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(24.0))
                    .h(px(24.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .text_size(px(14.0))
                    .text_color(pal.fg_faint)
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialogs.dismissed_update_tag = Some(tag_for_dismiss.clone());
                        this.dialogs.available_update = None;
                        cx.notify();
                    }))
                    .child("×"),
            ),
    )
}
