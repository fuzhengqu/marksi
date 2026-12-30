use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::history::{clear_snapshots, delete_snapshot, HistoryContent, HistoryEntry};

use crate::app_state::StudioApp;
use crate::dialogs::encodings::encoding_display_name;
use crate::dialogs::history_dialog::load_history_now;
use crate::dialogs::time_fmt::{format_snapshot_size, format_snapshot_time};
use crate::dialogs::widgets::{action_button, ButtonVariant};
use crate::tab_state::{ToastTone, ViewMode};
use crate::theme::{StudioPalette, FONT_MONO};

/// Right pane of HistoryDialog: timestamp metadata, scrollable content preview, delete & restore.
pub fn render_history_detail(
    app: &StudioApp,
    selected_entry: Option<HistoryEntry>,
    snapshot: Option<HistoryContent>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let language = app.language();
    let read_only = app.settings.read_only_mode;
    let busy = app.dialogs.history.busy;
    let hover_bg = pal.hover;

    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .px(px(20.0))
        .py(px(16.0))
        .flex()
        .flex_col()
        .when_some(selected_entry.clone(), |detail, entry| {
            let time_lbl = format_snapshot_time(entry.saved_at, language);
            let meta = format!(
                "{} · {} · {}",
                format_snapshot_size(entry.size),
                encoding_display_name(&entry.encoding),
                entry.line_ending
            );
            let body_text = snapshot
                .as_ref()
                .map(|s| s.content.clone())
                .unwrap_or_else(|| entry.preview.clone());
            let can_restore = !busy && snapshot.is_some() && !read_only;

            detail
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap(px(8.0))
                        .mb(px(10.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.fg)
                                .child(time_lbl),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(pal.fg_faint)
                                .child(meta),
                        ),
                )
                .child(
                    div()
                        .id("history-content")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&app.dialogs.history.content_scroll)
                        .p(px(14.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(pal.border)
                        .bg(pal.sidebar_bg)
                        .font_family(FONT_MONO)
                        .text_size(px(12.0))
                        .line_height(px(19.5))
                        .text_color(pal.fg)
                        .child(body_text),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .mt(px(12.0))
                        .child(
                            div()
                                .id("history-delete")
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .min_h(px(34.0))
                                .px(px(12.0))
                                .rounded(px(8.0))
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(pal.danger)
                                .when(busy, |b| b.opacity(0.45))
                                .when(!busy, |b| {
                                    b.cursor_pointer().hover(move |s| s.bg(hover_bg)).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            delete_selected_snapshot(this, cx);
                                        }),
                                    )
                                })
                                .child(app.t("Delete snapshot")),
                        )
                        .child(action_button(
                            "history-restore",
                            app.t("Restore this version"),
                            ButtonVariant::Primary,
                            !can_restore,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                restore_selected_snapshot(this, cx);
                            }),
                        )),
                )
        })
        .when(selected_entry.is_none(), |detail| {
            detail.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(20.0))
                    .text_size(px(12.0))
                    .text_color(pal.fg_faint)
                    .child(app.t("Choose a saved version to preview it.")),
            )
        })
}

pub fn delete_selected_snapshot(app: &mut StudioApp, cx: &mut Context<StudioApp>) {
    let Some(path) = app.active_tab().path.clone() else {
        return;
    };
    let Some(id) = app.dialogs.history.selected_id.clone() else {
        return;
    };
    app.dialogs.history.busy = true;
    app.dialogs.history.error = None;
    let root = app.data_dir.join("history");
    match delete_snapshot(&root, &path.to_string_lossy(), &id) {
        Ok(()) => {
            load_history_now(app, None);
            let msg = app.t("Snapshot deleted.");
            app.show_toast(msg, ToastTone::Success, cx);
        }
        Err(err) => {
            app.dialogs.history.error = Some(err);
        }
    }
    app.dialogs.history.busy = false;
    cx.notify();
}

pub fn clear_all_snapshots(app: &mut StudioApp, cx: &mut Context<StudioApp>) {
    let Some(path) = app.active_tab().path.clone() else {
        return;
    };
    if !app.dialogs.history.confirm_clear {
        app.dialogs.history.confirm_clear = true;
        cx.notify();
        return;
    }
    app.dialogs.history.busy = true;
    app.dialogs.history.error = None;
    let root = app.data_dir.join("history");
    match clear_snapshots(&root, &path.to_string_lossy()) {
        Ok(_) => {
            app.dialogs.history.entries.clear();
            app.dialogs.history.selected_id = None;
            app.dialogs.history.snapshot = None;
            app.dialogs.history.confirm_clear = false;
            let msg = app.t("Local history cleared.");
            app.show_toast(msg, ToastTone::Success, cx);
        }
        Err(err) => {
            app.dialogs.history.error = Some(err);
        }
    }
    app.dialogs.history.busy = false;
    cx.notify();
}

pub fn restore_selected_snapshot(app: &mut StudioApp, cx: &mut Context<StudioApp>) {
    if app.settings.read_only_mode {
        return;
    }
    let Some(snap) = app.dialogs.history.snapshot.clone() else {
        return;
    };
    app.active_tab_mut().buffer.set_text(&snap.content);
    app.set_view_mode(ViewMode::LivePreview);
    app.dialogs.close_all();
    let msg = app.t("Restored a saved version. Save to keep it.");
    app.show_toast(msg, ToastTone::Success, cx);
    cx.notify();
}
