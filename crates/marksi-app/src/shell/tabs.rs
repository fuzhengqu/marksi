use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton};

use crate::app_state::StudioApp;
use crate::tab_state::PaneId;
use crate::theme::StudioPalette;

pub fn render_tab_bar(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let active_idx = app.active_tab_idx;
    let secondary_idx = if app.split_enabled {
        app.secondary_tab_idx
    } else {
        None
    };

    div()
        .id("marksi-tab-bar")
        .w_full()
        .h(px(34.0))
        .px(px(8.0))
        .bg(pal.sidebar_bg)
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .gap(px(4.0))
        .overflow_hidden()
        .children(app.tabs.iter().enumerate().map(|(idx, tab)| {
            let is_primary = idx == active_idx;
            let is_secondary = secondary_idx == Some(idx);
            let is_dirty = tab.is_dirty();
            let title = tab.title.clone();
            let pinned = tab.pinned;

            div()
                .id(("tab-item", tab.id as usize))
                .h(px(26.0))
                .px(px(10.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(6.0))
                .bg(if is_primary {
                    pal.bg
                } else if is_secondary {
                    pal.accent_soft
                } else {
                    pal.sidebar_bg
                })
                .border_1()
                .border_color(if is_primary {
                    pal.border
                } else {
                    pal.sidebar_bg
                })
                .hover(|s| s.bg(pal.bg_elevated))
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |this, _, _, cx| {
                        this.close_tab(idx);
                        cx.notify();
                    }),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.split_enabled && this.active_pane == PaneId::Secondary {
                        this.secondary_tab_idx = Some(idx);
                    } else {
                        this.active_tab_idx = idx;
                    }
                    cx.notify();
                }))
                .when(pinned, |el| {
                    el.child(div().text_xs().text_color(pal.accent).child("•"))
                })
                .child(
                    div()
                        .text_xs()
                        .font_weight(if is_primary {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_primary { pal.fg } else { pal.fg_muted })
                        .max_w(px(150.0))
                        .truncate()
                        .child(title),
                )
                .when(is_dirty, |el| {
                    el.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(pal.accent))
                })
                .child(
                    div()
                        .id(("tab-close", tab.id as usize))
                        .px(px(3.0))
                        .rounded(px(4.0))
                        .text_xs()
                        .text_color(pal.fg_muted)
                        .hover(|s| s.bg(pal.badge_bg).text_color(pal.fg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.close_tab(idx);
                            cx.notify();
                        }))
                        .child("×"),
                )
        }))
        .child(
            div()
                .id("tab-new-btn")
                .px(px(8.0))
                .py(px(2.0))
                .rounded(px(5.0))
                .cursor_pointer()
                .text_xs()
                .text_color(pal.fg_muted)
                .hover(|s| s.bg(pal.badge_bg).text_color(pal.fg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.new_tab();
                    cx.notify();
                }))
                .child("+"),
        )
}
