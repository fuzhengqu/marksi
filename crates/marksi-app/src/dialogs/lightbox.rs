use gpui::{div, img, prelude::*, px, ClipboardItem, Context, FontWeight, IntoElement, ObjectFit};
use marksi_core::gallery::build_image_markdown;

use crate::app_state::StudioApp;
use crate::tab_state::{ActiveModal, LightboxState};
use crate::theme::StudioPalette;

pub fn render_lightbox(
    app: &StudioApp,
    lb: &LightboxState,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let safe_path = app.resolve_safe_local_image(&lb.path.to_string_lossy());
    let dims = match (lb.width, lb.height) {
        (Some(w), Some(h)) => format!("{w}×{h}"),
        _ => "Auto".to_string(),
    };
    let kb = (lb.size as f64 / 1024.0).max(0.1);
    let md_link = build_image_markdown(&lb.name, &lb.relative_path);
    let reveal_path = lb.path.clone();
    let zoom_pct = (lb.zoom * 100.0).round() as u32;
    let img_max = (420.0 * lb.zoom).clamp(180.0, 960.0);

    div()
        .id("lightbox-modal")
        .w(px(740.0))
        .p(px(14.0))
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
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.fg)
                                .child(lb.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.fg_muted)
                                .child(format!("{dims} · {kb:.1} KB · {zoom_pct}%")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(5.0))
                        .child(lb_btn(
                            "lb-zoom-out",
                            "−",
                            pal,
                            cx.listener(|this, _, _, cx| {
                                if let ActiveModal::Lightbox(ref mut s) = this.active_modal {
                                    s.zoom = (s.zoom - 0.25).max(0.5);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(lb_btn(
                            "lb-zoom-reset",
                            "1:1",
                            pal,
                            cx.listener(|this, _, _, cx| {
                                if let ActiveModal::Lightbox(ref mut s) = this.active_modal {
                                    s.zoom = 1.0;
                                }
                                cx.notify();
                            }),
                        ))
                        .child(lb_btn(
                            "lb-zoom-in",
                            "+",
                            pal,
                            cx.listener(|this, _, _, cx| {
                                if let ActiveModal::Lightbox(ref mut s) = this.active_modal {
                                    s.zoom = (s.zoom + 0.25).min(2.5);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(lb_btn(
                            "lb-copy-md",
                            &app.t("Copy Markdown"),
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(md_link.clone()));
                                this.status_toast = Some("Copied Markdown image link".to_string());
                                cx.notify();
                            }),
                        ))
                        .child(lb_btn(
                            "lb-reveal",
                            &app.t("Reveal"),
                            pal,
                            cx.listener(move |_, _, _, _| {
                                if let Some(parent) = reveal_path.parent() {
                                    let _ = open::that(parent);
                                }
                            }),
                        ))
                        .child(lb_btn(
                            "lb-close",
                            "×",
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.active_modal = ActiveModal::None;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(440.0))
                .rounded(px(8.0))
                .bg(pal.bg)
                .border_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .when_some(safe_path, |el, canon| {
                    el.child(
                        img(canon)
                            .max_w(px(img_max * 1.4))
                            .max_h(px(img_max))
                            .object_fit(ObjectFit::Contain),
                    )
                }),
        )
}

fn lb_btn(
    id: &'static str,
    label: &str,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(5.0))
        .cursor_pointer()
        .bg(pal.badge_bg)
        .text_xs()
        .text_color(pal.fg)
        .hover(|s| s.bg(pal.accent_soft).text_color(pal.accent))
        .on_click(on_click)
        .child(label.to_string())
}
