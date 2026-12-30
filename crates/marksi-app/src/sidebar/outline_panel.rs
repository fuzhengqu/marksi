use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::app_state::StudioApp;
use crate::theme::{StudioPalette, FONT_MONO};

/// Renders the exact Outline sidebar panel from `main:src/components/Sidebar.tsx`.
/// Shows the `OUTLINE` heading + pill count badge, empty state copy, and indented
/// heading items with `H1`–`H6` accent monospace markers.
pub fn render_outline_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let items = app.doc().outline_arc(app.settings.strict_mode);
    let count_str = items.len().to_string();

    div()
        .id("outline-panel")
        .size_full()
        .overflow_y_scroll()
        .px(px(8.0))
        .pt(px(7.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        // Panel heading + count pill
        .child(
            div()
                .min_h(px(26.0))
                .px(px(8.0))
                .pt(px(7.0))
                .pb(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_faint)
                        .child(app.t("Outline").to_uppercase()),
                )
                .child(
                    div()
                        .id("outline-count")
                        .min_w(px(18.0))
                        .h(px(17.0))
                        .px(px(5.0))
                        .rounded_full()
                        .bg(pal.hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_muted)
                        .child(count_str),
                ),
        )
        .when(items.is_empty(), |el| {
            el.child(
                div()
                    .py(px(38.0))
                    .px(px(22.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(9.0))
                    .text_color(pal.fg_faint)
                    .child(div().text_size(px(20.0)).child("H"))
                    .child(
                        div()
                            .max_w(px(210.0))
                            .text_center()
                            .text_size(px(11.5))
                            .child(app.t("Headings appear here as you write.")),
                    ),
            )
        })
        .when(!items.is_empty(), |el| {
            el.child(
                div()
                    .id("outline-list")
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .children(items.iter().enumerate().map(|(idx, item)| {
                        let indent = 10.0 + (item.level.saturating_sub(1) as f32) * 14.0;
                        let target_line = item.line;
                        let label = if item.text.trim().is_empty() {
                            app.t("Untitled heading")
                        } else {
                            item.text.clone()
                        };
                        div()
                            .id(("outline-item", idx))
                            .w_full()
                            .min_h(px(28.0))
                            .pl(px(indent))
                            .pr(px(8.0))
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .text_size(px(12.0))
                            .text_color(pal.fg_muted)
                            .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                crate::editor::scroll::jump_to_line_and_scroll(this, target_line);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(14.0))
                                    .flex_none()
                                    .font_family(FONT_MONO)
                                    .text_size(px(8.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(pal.accent)
                                    .child(format!("H{}", item.level)),
                            )
                            .child(div().flex_1().min_w_0().truncate().child(label))
                    })),
            )
        })
}
