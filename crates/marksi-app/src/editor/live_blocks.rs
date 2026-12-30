use gpui::{div, img, prelude::*, px, AnyElement, Context, FontWeight, Hsla, ObjectFit};
use marksi_core::markdown::ImageMarkdownAttrs;

use crate::app_state::StudioApp;
use crate::editor::markdown_parse::{
    classify_image_source, AlertKind, FootnoteDefBlock, ImageSourceKind,
};
use crate::editor::state::{EditorUiState, ImageContextMenuState};
use crate::remote_images::RemoteImageResolution;
use crate::theme::{StudioPalette, FONT_MONO, FONT_UI};

/// Leading YAML front-matter summary card in Live Preview
/// (matches `main:src/styles/app.css` `.cm-live-frontmatter`).
pub(crate) fn render_front_matter_card(
    app: &StudioApp,
    entries: Vec<(String, String)>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let title = app.t("Front matter");
    div()
        .id("live-frontmatter-card")
        .mt(px(4.0))
        .mb(px(12.0))
        .rounded(px(8.0))
        .bg(pal.sidebar_bg)
        .border_1()
        .border_color(pal.border)
        .overflow_hidden()
        .cursor_text()
        .on_click(cx.listener(|this, _, window, cx| {
            this.activate_live_line(1, 0);
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(11.0))
                .py(px(7.0))
                .border_b_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_muted)
                        .child(title.to_uppercase()),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(1.5))
                        .rounded(px(999.0))
                        .border_1()
                        .border_color(pal.border)
                        .bg(pal.bg_elevated)
                        .font_family(FONT_MONO)
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_muted)
                        .child("YAML"),
                ),
        )
        .when(!entries.is_empty(), |card| {
            card.child(
                div()
                    .px(px(12.0))
                    .py(px(9.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(entries.into_iter().take(6).map(|(k, v)| {
                        div()
                            .flex()
                            .gap(px(14.0))
                            .text_size(px(14.0))
                            .child(
                                div()
                                    .min_w(px(72.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(pal.fg_muted)
                                    .child(k),
                            )
                            .child(div().flex_1().text_color(pal.fg).child(v))
                    })),
            )
        })
        .into_any_element()
}

/// Centered display math block (`$$...$$`) without extraneous card chrome
/// (matches `.cm-live-math-block` and `.markdown-body .katex-display`).
pub(crate) fn render_display_math_block(
    app: &mut StudioApp,
    formula: &str,
    start_line: usize,
    start_byte: usize,
    reading_only: bool,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let math_el = match app.cached_math_image(formula, true, pal.resolved) {
        Ok(rimg) => div()
            .w_full()
            .py(px(8.0))
            .flex()
            .justify_center()
            .child(img(rimg).max_h(px(150.0)).object_fit(ObjectFit::Contain))
            .into_any_element(),
        Err(_) => div()
            .w_full()
            .py(px(6.0))
            .flex()
            .justify_center()
            .font_family(FONT_MONO)
            .text_size(px(14.0))
            .text_color(pal.danger)
            .child(formula.to_string())
            .into_any_element(),
    };

    div()
        .id(("math-block", start_line))
        .my(px(if reading_only { 18.0 } else { 8.0 }))
        .when(!reading_only, |d| {
            d.cursor_text()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_live_line(start_line, start_byte);
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
        })
        .child(math_el)
        .into_any_element()
}

/// Renders a standalone Markdown image (or inert placeholder for remote/unsafe/missing)
/// matching `main:src/editor/livePreview.ts` and `main:src/components/PreviewPane.tsx`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_image_block(
    app: &mut StudioApp,
    alt: String,
    src_raw: String,
    attrs: ImageMarkdownAttrs,
    image_index: usize,
    line_no: usize,
    line_start: usize,
    reading_only: bool,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let label = if alt.is_empty() {
        app.t("Image")
    } else {
        alt.clone()
    };
    macro_rules! placeholder {
        ($badge:expr, $is_error:expr) => {
            render_image_placeholder(
                $badge,
                &label,
                &src_raw,
                $is_error,
                line_no,
                line_start,
                reading_only,
                pal,
                cx,
            )
        };
    }
    let kind = classify_image_source(&src_raw);
    if kind == ImageSourceKind::Unsafe {
        return placeholder!("IMG", true);
    }
    if kind == ImageSourceKind::Remote && !app.settings.load_remote_images {
        return placeholder!("REMOTE", false);
    }
    // Remote images (opt-in) and relative paths covered by `image_root_url`
    // resolve through the cache; `resolve_remote_image` schedules one hardened
    // background download and re-renders when it lands.
    let remote_fallback = kind == ImageSourceKind::Remote
        || (app.resolve_safe_local_image(&src_raw).is_none()
            && app.settings.load_remote_images
            && !app.settings.image_root_url.trim().is_empty());
    let canon: std::path::PathBuf = if remote_fallback {
        match app.resolve_remote_image(&src_raw, cx) {
            RemoteImageResolution::Cached(path) => path,
            RemoteImageResolution::Pending => return placeholder!("REMOTE", false),
            RemoteImageResolution::Unavailable => return placeholder!("REMOTE", true),
        }
    } else {
        match app.resolve_safe_local_image(&src_raw) {
            Some(path) => path,
            None => return placeholder!("IMG", true),
        }
    };

    let fit = match attrs.fit.as_deref() {
        Some("cover") => ObjectFit::Cover,
        _ => ObjectFit::Contain,
    };
    let mut image_el = img(canon.clone()).rounded(px(8.0)).object_fit(fit);
    if let Some(w) = attrs.width {
        image_el = image_el.w(px(w.clamp(24, 1600) as f32));
    } else {
        image_el = image_el.max_w_full();
    }
    if let Some(h) = attrs.height {
        image_el = image_el.h(px(h.clamp(24, 1600) as f32));
    } else {
        image_el = image_el.max_h(px(460.0));
    }

    if reading_only {
        let lb_path = canon.clone();
        let lb_alt = label.clone();
        let menu_path = canon.clone();
        let menu_display = src_raw.clone();
        let menu_alt = label.clone();
        let cur_w = attrs.width.unwrap_or(480);
        let cur_h = attrs.height.unwrap_or(320);
        let cur_fit = attrs.fit.clone();

        return div()
            .id(("read-img", line_no))
            .my(px(8.0))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_image_lightbox(lb_path.clone(), lb_alt.clone());
                cx.notify();
            }))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, window, cx| {
                    let bounds = window.bounds();
                    let win_w: f32 = bounds.size.width.into();
                    let win_h: f32 = bounds.size.height.into();
                    let pos = EditorUiState::clamp_menu_origin(ev.position, win_w, win_h);
                    this.editor_ui
                        .open_image_context_menu(ImageContextMenuState {
                            position: pos,
                            path: menu_path.clone(),
                            display_path: menu_display.clone(),
                            alt: menu_alt.clone(),
                            image_index,
                            width: cur_w,
                            height: cur_h,
                            fit: cur_fit.clone(),
                        });
                    cx.notify();
                }),
            )
            .child(image_el)
            .into_any_element();
    }

    div()
        .id(("live-img", line_no))
        .my(px(4.0))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.activate_live_line(line_no, line_start);
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .child(image_el)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_image_placeholder(
    badge: &'static str,
    alt: &str,
    detail: &str,
    is_error: bool,
    line_no: usize,
    line_start: usize,
    reading_only: bool,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    div()
        .id(("img-ph", line_no))
        .my(px(6.0))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(pal.sidebar_bg)
        .border_1()
        .border_color(if is_error {
            pal.danger
        } else {
            pal.border_strong
        })
        .flex()
        .items_center()
        .gap(px(7.0))
        .when(!reading_only, |d| {
            d.cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_live_line(line_no, line_start);
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
        })
        .child(
            div()
                .px(px(4.0))
                .py(px(1.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(pal.accent)
                .font_family(FONT_MONO)
                .text_size(px(8.5))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.accent)
                .child(badge),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .font_family(FONT_UI)
                        .text_size(px(12.0))
                        .text_color(pal.fg_muted)
                        .child(alt.to_string()),
                )
                .when(!detail.is_empty(), |col| {
                    col.child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(10.0))
                            .text_color(pal.fg_faint)
                            .child(detail.to_string()),
                    )
                }),
        )
        .into_any_element()
}

pub(crate) fn alert_color(kind: AlertKind, pal: &StudioPalette) -> Hsla {
    match kind {
        AlertKind::Note => pal.alert_note,
        AlertKind::Tip => pal.alert_tip,
        AlertKind::Important => pal.alert_important,
        AlertKind::Warning => pal.alert_warning,
        AlertKind::Caution => pal.alert_caution,
    }
}

pub(crate) fn alert_bg(kind: AlertKind, pal: &StudioPalette) -> Hsla {
    let base = alert_color(kind, pal);
    gpui::hsla(
        base.h,
        base.s,
        base.l,
        if pal.is_dark { 0.14 } else { 0.08 },
    )
}

/// Live Preview inactive footnote definition card (`.cm-live-footnote-definition`).
pub(crate) fn render_live_footnote_def_card(
    def: &FootnoteDefBlock,
    start_byte: usize,
    base_px: f32,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let line_no = def.start_line;
    let body = def.text_lines.join(" ");
    div()
        .id(("live-fn-def", line_no))
        .my(px(4.0))
        .px(px(12.0))
        .py(px(6.0))
        .rounded_r(px(8.0))
        .border_t_1()
        .border_r_1()
        .border_b_1()
        .border_l_3()
        .border_color(pal.border)
        .bg(pal.bg_elevated)
        .flex()
        .items_baseline()
        .gap(px(8.0))
        .cursor_text()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.activate_live_line(line_no, start_byte);
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .child(
            div()
                .px(px(6.0))
                .py(px(1.0))
                .rounded(px(999.0))
                .bg(pal.accent_soft)
                .font_family(FONT_MONO)
                .text_size(px(base_px * 0.7))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.accent)
                .child(def.label.clone()),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(base_px * 0.92))
                .text_color(pal.fg_muted)
                .child(body),
        )
        .into_any_element()
}
