use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::history::read_snapshot;

use crate::app_state::StudioApp;
use crate::tab_state::ActiveModal;
use crate::theme::StudioPalette;

pub fn render_history_dialog(
    app: &StudioApp,
    selected_idx: usize,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let entries = app.history_entries.clone();
    let sel = selected_idx.min(entries.len().saturating_sub(1));

    div()
        .id("history-modal")
        .w(px(520.0))
        .max_h(px(440.0))
        .p(px(16.0))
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
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(app.t("Local History")),
                )
                .child(
                    div()
                        .id("history-close")
                        .cursor_pointer()
                        .text_color(pal.fg_muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_modal = ActiveModal::None;
                            cx.notify();
                        }))
                        .child("×"),
                ),
        )
        .when(entries.is_empty(), |el| {
            el.child(
                div()
                    .p(px(14.0))
                    .rounded(px(8.0))
                    .bg(pal.bg)
                    .text_xs()
                    .text_color(pal.fg_muted)
                    .child(app.t("Save this note to start recording local snapshots.")),
            )
        })
        .children(entries.into_iter().take(16).enumerate().map(|(i, snap)| {
            let is_sel = i == sel;
            let snap_id = snap.id.clone();
            div()
                .id(("hist-row", i))
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(7.0))
                .bg(if is_sel { pal.accent_soft } else { pal.bg })
                .border_1()
                .border_color(if is_sel { pal.accent } else { pal.border })
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.fg)
                                .child(format!("Snapshot #{} ({} B)", i + 1, snap.size)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.fg_muted)
                                .child(snap.id.clone()),
                        ),
                )
                .child(
                    div()
                        .id(("hist-restore", i))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .bg(pal.accent)
                        .text_xs()
                        .text_color(pal.bg_elevated)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(path) = this.active_tab().path.clone() {
                                if let Ok(snap) = read_snapshot(
                                    &this.data_dir.join("history"),
                                    &path.to_string_lossy(),
                                    &snap_id,
                                ) {
                                    this.active_tab_mut().buffer.set_text(&snap.content);
                                    this.active_modal = ActiveModal::None;
                                    this.status_toast = Some("Restored snapshot".to_string());
                                }
                            }
                            cx.notify();
                        }))
                        .child(app.t("Restore")),
                )
        }))
}
