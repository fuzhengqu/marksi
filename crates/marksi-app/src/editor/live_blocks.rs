use gpui::{div, img, prelude::*, px, AnyElement, ClipboardItem, Context, FontWeight, ObjectFit};
use marksi_core::markdown::{parse_image_attrs, ImageMarkdownAttrs};

use crate::app_state::StudioApp;
use crate::tab_state::{ActiveModal, LightboxState};
use crate::theme::StudioPalette;

pub(crate) fn render_front_matter_card(
    entries: Vec<(String, String)>,
    pal: &StudioPalette,
) -> AnyElement {
    div()
        .mb(px(14.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.accent)
                .child("Front Matter"),
        )
        .children(entries.into_iter().map(|(k, v)| {
            div()
                .flex()
                .gap(px(8.0))
                .text_xs()
                .child(div().w(px(96.0)).text_color(pal.fg_muted).child(k))
                .child(div().text_color(pal.fg).child(v))
        }))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_fenced_block(
    app: &mut StudioApp,
    lang: &str,
    code_body: String,
    start_line: usize,
    is_active_block: bool,
    base_px: f32,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    if lang == "mermaid" {
        let diagram_el = match app.cached_mermaid_image(&code_body, pal.resolved) {
            Ok(render_img) => div()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(pal.bg_elevated)
                .border_1()
                .border_color(pal.border)
                .flex()
                .justify_center()
                .child(
                    img(render_img)
                        .max_h(px(360.0))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
            Err(err) => div()
                .p(px(10.0))
                .rounded(px(8.0))
                .bg(pal.bg_elevated)
                .border_1()
                .border_color(pal.danger)
                .text_xs()
                .text_color(pal.danger)
                .child(format!("Mermaid error: {err}"))
                .into_any_element(),
        };
        let mut container = div().my(px(10.0)).flex().flex_col().gap(px(6.0));
        if is_active_block {
            container = container.child(
                div()
                    .p(px(10.0))
                    .rounded(px(7.0))
                    .bg(pal.code_bg)
                    .border_1()
                    .border_color(pal.accent)
                    .text_xs()
                    .text_color(pal.code_fg)
                    .child(code_body),
            );
        }
        return container.child(diagram_el).into_any_element();
    }

    let copy_payload = code_body.clone();
    let badge = if lang.is_empty() { "text" } else { lang };
    div()
        .my(px(10.0))
        .rounded(px(8.0))
        .bg(pal.code_bg)
        .border_1()
        .border_color(if is_active_block {
            pal.accent
        } else {
            pal.border
        })
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.0))
                .py(px(5.0))
                .bg(pal.sidebar_bg)
                .border_b_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .child(div().text_color(pal.fg_muted).child(badge.to_string()))
                .child(
                    div()
                        .id(("copy-code", start_line))
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .bg(pal.badge_bg)
                        .text_color(pal.fg)
                        .hover(|s| s.bg(pal.accent_soft).text_color(pal.accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_payload.clone()));
                            this.status_toast = Some("Copied code block".to_string());
                            cx.notify();
                        }))
                        .child(app.t("Copy")),
                ),
        )
        .child(
            div()
                .p(px(12.0))
                .text_size(px(base_px * 0.86))
                .text_color(pal.code_fg)
                .child(code_body),
        )
        .into_any_element()
}

pub(crate) fn render_display_math_block(
    app: &mut StudioApp,
    formula: &str,
    is_active: bool,
    pal: &StudioPalette,
) -> AnyElement {
    let math_el = match app.cached_math_image(formula, true, pal.resolved) {
        Ok(rimg) => div()
            .py(px(10.0))
            .flex()
            .justify_center()
            .child(img(rimg).max_h(px(140.0)).object_fit(ObjectFit::Contain))
            .into_any_element(),
        Err(err) => div()
            .p(px(8.0))
            .text_xs()
            .text_color(pal.danger)
            .child(format!("LaTeX error: {err}"))
            .into_any_element(),
    };
    let mut card = div()
        .my(px(10.0))
        .p(px(10.0))
        .rounded(px(8.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(if is_active { pal.accent } else { pal.border })
        .flex()
        .flex_col()
        .gap(px(6.0));
    if is_active {
        card = card.child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(5.0))
                .bg(pal.code_bg)
                .text_xs()
                .text_color(pal.code_fg)
                .child(format!("$$ {formula} $$")),
        );
    }
    card.child(math_el).into_any_element()
}

pub(crate) fn render_local_image_block(
    app: &StudioApp,
    trimmed: &str,
    line_no: usize,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<AnyElement> {
    let (alt, src_raw, attrs) = parse_markdown_image_line(trimmed)?;
    let canon = app.resolve_safe_local_image(&src_raw)?;
    let w_px = attrs.width.unwrap_or(520).clamp(120, 880) as f32;
    let lb_path = canon.clone();
    let lb_name = alt.clone();
    Some(
        div()
            .id(("live-img", line_no))
            .my(px(10.0))
            .cursor_pointer()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.0))
            .on_click(cx.listener(move |this, _, _, cx| {
                let size = std::fs::metadata(&lb_path).map(|m| m.len()).unwrap_or(0);
                this.active_modal = ActiveModal::Lightbox(LightboxState {
                    path: lb_path.clone(),
                    relative_path: src_raw.clone(),
                    name: lb_name.clone(),
                    size,
                    width: None,
                    height: None,
                    zoom: 1.0,
                });
                cx.notify();
            }))
            .child(
                img(canon)
                    .max_w(px(w_px))
                    .max_h(px(420.0))
                    .rounded(px(8.0))
                    .object_fit(ObjectFit::Contain),
            )
            .when(!alt.is_empty(), |el| {
                el.child(div().text_xs().text_color(pal.fg_muted).child(alt))
            })
            .into_any_element(),
    )
}

fn parse_markdown_image_line(trimmed: &str) -> Option<(String, String, ImageMarkdownAttrs)> {
    let rest = trimmed.strip_prefix("![")?;
    let (alt, after_alt) = rest.split_once("](")?;
    let (src_part, tail) = after_alt.split_once(')')?;
    let attrs = parse_image_attrs(tail.trim());
    Some((alt.to_string(), src_part.trim().to_string(), attrs))
}
