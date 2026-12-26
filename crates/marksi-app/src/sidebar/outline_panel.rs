use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

pub fn render_outline_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = app.active_tab();
    let items = tab.outline(app.settings.strict_mode);
    let current_line = tab.scroll_anchor_line;

    // Determine active heading synced to current cursor/scroll anchor.
    let active_idx = items.iter().rposition(|item| item.line <= current_line);

    div()
        .id("outline-panel")
        .size_full()
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pb(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(app.t("Outline")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(pal.fg_muted)
                        .child(format!("{}", items.len())),
                ),
        )
        .when(items.is_empty(), |el| {
            el.child(
                div()
                    .p(px(10.0))
                    .text_xs()
                    .text_color(pal.fg_muted)
                    .child(app.t("Add headings (#, ##) to generate a live outline.")),
            )
        })
        .children(items.into_iter().enumerate().map(|(idx, item)| {
            let is_active = active_idx == Some(idx);
            let indent = ((item.level.saturating_sub(1)) as f32) * 12.0;
            let target_line = item.line;
            div()
                .id(("outline-item", idx))
                .pl(px(8.0 + indent))
                .pr(px(8.0))
                .py(px(4.0))
                .rounded(px(5.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .bg(if is_active {
                    pal.accent_soft
                } else {
                    pal.sidebar_bg
                })
                .hover(|s| s.bg(pal.badge_bg))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.active_tab_mut().jump_to_line(target_line);
                    cx.notify();
                }))
                .child(
                    div()
                        .text_xs()
                        .font_weight(if item.level == 1 || is_active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_active { pal.accent } else { pal.fg })
                        .truncate()
                        .child(item.text),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(pal.fg_muted)
                        .child(format!("{}w", item.word_count)),
                )
        }))
}
