use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::history::DocumentDraft;

use crate::app_state::StudioApp;
use crate::dialogs::time_fmt::format_snapshot_time;
use crate::dialogs::widgets::{action_button, ButtonVariant};
use crate::theme::{StudioPalette, FONT_EDITOR, RADIUS_LG};

fn draft_preview(draft: &DocumentDraft, empty_text: &str) -> String {
    let trimmed = draft.content.trim();
    if trimmed.is_empty() {
        return empty_text.to_string();
    }
    let mut chars = trimmed.chars();
    let head: String = chars.by_ref().take(420).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

/// 1:1 port of `main:src/components/DraftRecovery.tsx` + `.draft-dialog` CSS.
pub fn render_draft_recovery(
    app: &StudioApp,
    draft: &DocumentDraft,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let updated_label = format_snapshot_time(draft.updated_at, app.language());
    let empty_text = app.t("The recovered draft is empty.");
    let preview = draft_preview(draft, &empty_text);
    let draft_for_recover = draft.clone();

    div()
        .id("draft-recovery-dialog")
        .w(px(500.0))
        .p(px(26.0))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(pal.border)
        .bg(pal.bg_elevated)
        .shadow_lg()
        .flex()
        .flex_col()
        // Icon box (43×43, rounded 12)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(43.0))
                .h(px(43.0))
                .mb(px(13.0))
                .rounded(px(12.0))
                .bg(pal.accent_soft)
                .text_size(px(20.0))
                .text_color(pal.accent)
                .child("↺"),
        )
        .child(
            div()
                .text_size(px(18.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg)
                .child(app.t("Recover unsaved draft?")),
        )
        .child(
            div()
                .mt(px(7.0))
                .text_size(px(11.5))
                .line_height(px(18.0))
                .text_color(pal.fg_muted)
                .child(app.t(
                    "MarkSI found edits that were not written to a file before the last session ended.",
                )),
        )
        // Meta row
        .child(
            div()
                .mt(px(17.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(pal.fg)
                        .truncate()
                        .child(draft.name.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(10.0))
                        .text_color(pal.fg_faint)
                        .child(updated_label),
                ),
        )
        // Read-only preview
        .child(
            div()
                .id("draft-preview")
                .mt(px(9.0))
                .max_h(px(170.0))
                .overflow_y_scroll()
                .px(px(12.0))
                .py(px(11.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(pal.border)
                .bg(pal.sidebar_bg)
                .font_family(FONT_EDITOR)
                .text_size(px(11.0))
                .line_height(px(17.0))
                .text_color(pal.fg_muted)
                .child(preview),
        )
        // Privacy row
        .child(
            div()
                .mt(px(11.0))
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_size(px(9.5))
                .text_color(pal.fg_faint)
                .child("🛡")
                .child(app.t("Stored only on this device.")),
        )
        // Actions
        .child(
            div()
                .mt(px(19.0))
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(action_button(
                    "draft-discard",
                    app.t("Discard draft"),
                    ButtonVariant::Quiet,
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.discard_draft();
                        this.dialogs.draft_to_recover = None;
                        cx.notify();
                    }),
                ))
                .child(action_button(
                    "draft-recover",
                    app.t("Recover draft"),
                    ButtonVariant::Primary,
                    false,
                    pal,
                    cx.listener(move |this, _, _, cx| {
                        this.recover_draft(draft_for_recover.clone());
                        this.dialogs.draft_to_recover = None;
                        cx.notify();
                    }),
                )),
        )
}
