use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::history::{list_snapshots, read_snapshot};

use crate::app_state::StudioApp;
use crate::dialogs::encodings::encoding_display_name;
use crate::dialogs::history_detail::{clear_all_snapshots, render_history_detail};
use crate::dialogs::time_fmt::{format_snapshot_size, format_snapshot_time};
use crate::dialogs::widgets::{action_button, dialog_card, dialog_header, ButtonVariant};
use crate::theme::StudioPalette;

pub(crate) fn load_history_now(app: &mut StudioApp, preferred_id: Option<String>) {
    let Some(path) = app.active_tab().path.clone() else {
        app.dialogs.history.entries.clear();
        app.dialogs.history.selected_id = None;
        app.dialogs.history.snapshot = None;
        app.dialogs.history.loading = false;
        return;
    };
    let root = app.data_dir.join("history");
    let path_str = path.to_string_lossy().into_owned();
    app.dialogs.history.error = None;
    match list_snapshots(&root, &path_str) {
        Ok(entries) => {
            let next_sel = preferred_id
                .filter(|id| entries.iter().any(|e| &e.id == id))
                .or_else(|| entries.first().map(|e| e.id.clone()));
            let snapshot = next_sel
                .as_deref()
                .and_then(|id| read_snapshot(&root, &path_str, id).ok());
            app.dialogs.history.entries = entries;
            app.dialogs.history.selected_id = next_sel;
            app.dialogs.history.snapshot = snapshot;
        }
        Err(err) => {
            app.dialogs.history.entries.clear();
            app.dialogs.history.selected_id = None;
            app.dialogs.history.snapshot = None;
            app.dialogs.history.error = Some(err);
        }
    }
    app.dialogs.history.loading = false;
}

fn select_history_snapshot(app: &mut StudioApp, id: String) {
    app.dialogs.history.selected_id = Some(id.clone());
    app.dialogs.history.snapshot = None;
    if let Some(path) = app.active_tab().path.as_ref() {
        let root = app.data_dir.join("history");
        match read_snapshot(&root, &path.to_string_lossy(), &id) {
            Ok(snap) => {
                app.dialogs.history.snapshot = Some(snap);
                app.dialogs.history.error = None;
            }
            Err(err) => {
                app.dialogs.history.error = Some(err);
            }
        }
    }
}

/// 1:1 port of `main:src/components/HistoryDialog.tsx` + `.history-dialog` CSS.
pub fn render_history_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let state = &app.dialogs.history;
    if !state.load_queued.get() {
        state.load_queued.set(true);
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |app, cx| {
                load_history_now(app, None);
                cx.notify();
            });
        })
        .detach();
    }

    let tab = app.active_tab();
    let has_path = tab.path.is_some();
    let subtitle = if has_path {
        tab.title.clone()
    } else {
        app.t("This document has no file yet.")
    };
    let language = app.language();
    let loading = state.loading;
    let busy = state.busy;
    let entries = state.entries.clone();
    let selected_id = state.selected_id.clone();
    let snapshot = state.snapshot.clone();
    let error = state.error.clone();
    let confirm_clear = state.confirm_clear;
    let has_entries = !entries.is_empty();
    let selected_entry = selected_id
        .as_deref()
        .and_then(|id| entries.iter().find(|e| e.id == id))
        .cloned();
    let hover_bg = pal.hover;

    dialog_card("history-dialog", 880.0, 640.0, pal)
        .h(px(640.0))
        .child(dialog_header(
            "↺",
            false,
            app.t("Local history"),
            subtitle,
            "history-close",
            busy,
            pal,
            cx.listener(|this, _, _, cx| {
                if !this.dialogs.history.busy {
                    this.dialogs.close_all();
                    cx.notify();
                }
            }),
        ))
        .when(loading, |el| {
            el.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .p(px(40.0))
                    .text_size(px(12.0))
                    .text_color(pal.fg_faint)
                    .child(app.t("Loading history…")),
            )
        })
        .when(!loading && !has_path, |el| {
            el.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .p(px(40.0))
                    .text_color(pal.fg_faint)
                    .child(div().text_size(px(22.0)).child("↺"))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .child(app.t("Open a saved document to view its local history.")),
                    ),
            )
        })
        .when(!loading && has_path && !has_entries, |el| {
            el.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .p(px(40.0))
                    .text_color(pal.fg_faint)
                    .child(div().text_size(px(22.0)).child("↺"))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .child(app.t("No saved versions yet.")),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .child(app.t("Save the document to create a local snapshot.")),
                    ),
            )
        })
        .when(!loading && has_path && has_entries, |el| {
            let empty_doc = app.t("Empty document");
            el.child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(
                        div()
                            .id("history-list")
                            .w(px(280.0))
                            .flex_none()
                            .overflow_y_scroll()
                            .track_scroll(&app.dialogs.history.list_scroll)
                            .p(px(8.0))
                            .border_r_1()
                            .border_color(pal.border)
                            .bg(pal.sidebar_bg)
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .children(entries.iter().enumerate().map(|(idx, entry)| {
                                let is_active = selected_id.as_deref() == Some(entry.id.as_str());
                                let entry_id = entry.id.clone();
                                let time_lbl = format_snapshot_time(entry.saved_at, language);
                                let preview = if entry.preview.is_empty() {
                                    empty_doc.clone()
                                } else {
                                    entry.preview.clone()
                                };
                                let meta = format!(
                                    "{} · {} · {}",
                                    format_snapshot_size(entry.size),
                                    encoding_display_name(&entry.encoding),
                                    entry.line_ending
                                );

                                div()
                                    .id(("history-item", idx))
                                    .w_full()
                                    .px(px(10.0))
                                    .py(px(9.0))
                                    .rounded(px(7.0))
                                    .cursor_pointer()
                                    .bg(if is_active {
                                        pal.accent_soft
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .hover(move |s| if is_active { s } else { s.bg(hover_bg) })
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        select_history_snapshot(this, entry_id.clone());
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if is_active {
                                                pal.accent
                                            } else {
                                                pal.fg_faint
                                            })
                                            .child(time_lbl),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .line_height(px(16.5))
                                            .text_color(if is_active {
                                                pal.fg
                                            } else {
                                                pal.fg_muted
                                            })
                                            .max_h(px(34.0))
                                            .overflow_hidden()
                                            .child(preview),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(9.5))
                                            .text_color(pal.fg_faint)
                                            .child(meta),
                                    )
                            })),
                    )
                    .child(render_history_detail(app, selected_entry, snapshot, pal, cx)),
            )
        })
        .when_some(error, |el, msg| {
            el.child(
                div()
                    .px(px(20.0))
                    .py(px(8.0))
                    .border_t_1()
                    .border_color(pal.border)
                    .text_size(px(11.0))
                    .text_color(pal.danger)
                    .child(msg),
            )
        })
        .when(confirm_clear, |el| {
            el.child(
                div()
                    .px(px(20.0))
                    .py(px(8.0))
                    .border_t_1()
                    .border_color(pal.border)
                    .text_size(px(11.0))
                    .text_color(pal.danger)
                    .child(app.t("All saved versions for this document will be removed.")),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.0))
                .px(px(18.0))
                .py(px(10.0))
                .border_t_1()
                .border_color(pal.border)
                .bg(pal.titlebar_bg)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(9.5))
                        .text_color(pal.fg_faint)
                        .child("🛡")
                        .child(app.t(
                            "Snapshots stay in this app's local data folder. They are never uploaded.",
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(8.0))
                        .when(has_entries, |row| {
                            row.child(action_button(
                                "history-clear",
                                if confirm_clear {
                                    app.t("Confirm clear")
                                } else {
                                    app.t("Clear all")
                                },
                                if confirm_clear {
                                    ButtonVariant::Danger
                                } else {
                                    ButtonVariant::Quiet
                                },
                                busy,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    clear_all_snapshots(this, cx);
                                }),
                            ))
                        })
                        .child(action_button(
                            "history-footer-close",
                            app.t("Close"),
                            ButtonVariant::Quiet,
                            busy,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                if !this.dialogs.history.busy {
                                    this.dialogs.close_all();
                                    cx.notify();
                                }
                            }),
                        )),
                ),
        )
}
