use std::time::Duration;

use gpui::{div, prelude::*, px, Context, IntoElement};

use crate::app_state::StudioApp;
use crate::tab_state::ToastTone;
use crate::theme::{StudioPalette, STATUSBAR_HEIGHT};

pub const TOAST_DURATION_MS: u64 = 4200;

/// Schedules auto-dismissal of toast `id` after 4200 ms (matching `Toast.tsx`).
pub fn schedule_toast_dismiss(id: u64, cx: &mut Context<StudioApp>) {
    cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(TOAST_DURATION_MS))
            .await;
        let _ = this.update(cx, |app, cx| {
            if app.dialogs.dismiss_toast_if(id) {
                cx.notify();
            }
        });
    })
    .detach();
}

/// 1:1 port of `main:src/components/Toast.tsx` + `.toast` CSS.
/// Centered horizontally at `bottom: statusbar-height + 15px` (45px).
pub fn render_toast(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let toast = app.dialogs.toast.as_ref()?;
    let id = toast.id;

    if !app.dialogs.toast_timer_queued.get() {
        app.dialogs.toast_timer_queued.set(true);
        schedule_toast_dismiss(id, cx);
    }

    let (icon, icon_color) = match toast.tone {
        ToastTone::Error => ("⚠", pal.danger),
        ToastTone::Success => ("✓", pal.accent),
        ToastTone::Info => ("ℹ", pal.accent),
    };
    let hover_bg = pal.hover;
    let hover_fg = pal.fg;

    Some(
        div()
            .id("toast-layer")
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(STATUSBAR_HEIGHT + 15.0))
            .flex()
            .justify_center()
            .child(
                div()
                    .id(("toast-pill", id as usize))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .max_w(px(480.0))
                    .pl(px(12.0))
                    .pr(px(9.0))
                    .py(px(9.0))
                    .rounded(px(9.0))
                    .border_1()
                    .border_color(pal.border)
                    .bg(pal.bg_elevated)
                    .shadow_lg()
                    .text_size(px(11.5))
                    .text_color(pal.fg)
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(13.0))
                            .text_color(icon_color)
                            .child(icon),
                    )
                    .child(div().flex_1().min_w_0().child(toast.message.clone()))
                    .child(
                        div()
                            .id("toast-close")
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w(px(21.0))
                            .h(px(21.0))
                            .ml(px(3.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .text_size(px(13.0))
                            .text_color(pal.fg_faint)
                            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dialogs.dismiss_toast();
                                cx.notify();
                            }))
                            .child("×"),
                    ),
            ),
    )
}
