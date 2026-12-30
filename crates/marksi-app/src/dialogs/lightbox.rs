use gpui::{
    div, img, prelude::*, px, ClickEvent, Context, FontWeight, IntoElement, MouseButton, ObjectFit,
};

use crate::app_state::StudioApp;
use crate::dialogs::state::LightboxState;
use crate::theme::{hex, rgba_alpha, StudioPalette, FONT_MONO, RADIUS_SM};

pub const LIGHTBOX_MIN_ZOOM: f32 = 0.5;
pub const LIGHTBOX_MAX_ZOOM: f32 = 4.0;
pub const LIGHTBOX_ZOOM_STEP: f32 = 0.25;

pub fn adjust_lightbox_zoom(lb: &mut LightboxState, delta: f32) {
    lb.zoom = (lb.zoom + delta).clamp(LIGHTBOX_MIN_ZOOM, LIGHTBOX_MAX_ZOOM);
}

/// 1:1 port of `.image-lightbox` in `main:src/components/PreviewPane.tsx` + `app.css`.
/// Full-window dark backdrop (`rgba(13, 16, 18, 0.88)`), top bar (alt + zoom out/pct/in/reset/close),
/// centered zoomable image stage. Keyboard `+`/`-`/`0`/`Esc` handled in `keyboard.rs`.
pub fn render_lightbox(
    app: &StudioApp,
    lb: &LightboxState,
    _pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let safe_path = app.resolve_safe_local_image(&lb.path.to_string_lossy());
    let zoom_pct = (lb.zoom * 100.0).round() as u32;
    let base_w = (760.0 * lb.zoom).clamp(240.0, 2800.0);
    let base_h = (520.0 * lb.zoom).clamp(180.0, 2000.0);
    let alt_text = if lb.alt.is_empty() {
        lb.path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        lb.alt.clone()
    };

    div()
        .id("image-lightbox")
        .absolute()
        .inset_0()
        .bg(rgba_alpha(13, 16, 18, 0.88))
        .flex()
        .flex_col()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.dialogs.close_all();
                cx.notify();
            }),
        )
        // Top toolbar (`.image-lightbox-toolbar`)
        .child(
            div()
                .id("lightbox-toolbar")
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .px(px(16.0))
                .py(px(12.0))
                .border_b_1()
                .border_color(rgba_alpha(255, 255, 255, 0.12))
                .text_color(hex("#f2f4f5"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(alt_text),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(4.0))
                        .child(lb_icon_btn(
                            "lb-zoom-out",
                            "−",
                            false,
                            cx.listener(|this, _, _, cx| {
                                if let Some(ref mut lb) = this.dialogs.lightbox {
                                    adjust_lightbox_zoom(lb, -LIGHTBOX_ZOOM_STEP);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(
                            div()
                                .min_w(px(46.0))
                                .font_family(FONT_MONO)
                                .text_size(px(11.0))
                                .text_color(hex("#cfd6da"))
                                .text_center()
                                .child(format!("{zoom_pct}%")),
                        )
                        .child(lb_icon_btn(
                            "lb-zoom-in",
                            "+",
                            false,
                            cx.listener(|this, _, _, cx| {
                                if let Some(ref mut lb) = this.dialogs.lightbox {
                                    adjust_lightbox_zoom(lb, LIGHTBOX_ZOOM_STEP);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(lb_icon_btn(
                            "lb-zoom-reset",
                            "↺",
                            false,
                            cx.listener(|this, _, _, cx| {
                                if let Some(ref mut lb) = this.dialogs.lightbox {
                                    lb.zoom = 1.0;
                                }
                                cx.notify();
                            }),
                        ))
                        .child(lb_icon_btn(
                            "lb-close",
                            "×",
                            true,
                            cx.listener(|this, _, _, cx| {
                                this.dialogs.close_all();
                                cx.notify();
                            }),
                        )),
                ),
        )
        // Centered stage (`.image-lightbox-stage`)
        .child(
            div()
                .id("lightbox-stage")
                .flex_1()
                .min_h_0()
                .p(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .when_some(safe_path, |el, canon| {
                    el.child(
                        div()
                            .id("lightbox-img-wrap")
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                img(canon)
                                    .max_w(px(base_w))
                                    .max_h(px(base_h))
                                    .rounded(px(4.0))
                                    .shadow_lg()
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                }),
        )
}

fn lb_icon_btn(
    id: &'static str,
    symbol: &'static str,
    extra_ml: bool,
    on_click: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let hover = rgba_alpha(255, 255, 255, 0.12);
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(30.0))
        .h(px(30.0))
        .when(extra_ml, |el| el.ml(px(6.0)))
        .rounded(px(RADIUS_SM))
        .cursor_pointer()
        .text_size(px(15.0))
        .text_color(hex("#e7ebed"))
        .hover(move |s| s.bg(hover))
        .on_click(on_click)
        .child(symbol)
}
