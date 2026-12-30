use gpui::{div, img, prelude::*, px, AnyElement, ClipboardItem, Context, FontWeight, ObjectFit};

use crate::app_state::StudioApp;
use crate::editor::markdown_parse::{fence_language_label, is_mermaid_fence};
use crate::editor::syntax::render_highlighted_code_block;
use crate::theme::{hex, StudioPalette, FONT_MONO, FONT_UI};

/// Fenced code block or Mermaid diagram card matching the exact `main` screenshots:
/// - **Live Preview code card**: `--sidebar-bg` card, `1px solid --border`, `8px` radius,
///   inline pill header at top-left (`TS` pill + `Copy code` / `复制代码` pill side-by-side!),
///   syntax-highlighted code below in `tokens.css` colors.
/// - **Reading View code card**: dark `#20252a` card, `#242a30` header with uppercase language
///   on left and `Copy code` pill on right, dark `hljs` code below.
/// - **Live Preview Mermaid card**: `--bg-elevated` bordered card, top header `MERMAID` badge
///   on left + `Copy source` pill on right, rendered diagram below; clicking reveals source.
/// - **Reading View Mermaid card**: bordered diagram card on top (`--bg-elevated`), then
///   collapsible row below: `▸ Mermaid 源码` / `▸ Mermaid source` on left + `复制源码` /
///   `Copy source` pill on right; expanding shows the raw Mermaid source.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_fenced_block(
    app: &mut StudioApp,
    info: &str,
    code_body: String,
    start_line: usize,
    start_byte: usize,
    reading_only: bool,
    allow_mermaid: bool,
    base_px: f32,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    if is_mermaid_fence(info) && allow_mermaid {
        return render_mermaid_card(
            app,
            code_body,
            start_line,
            start_byte,
            reading_only,
            base_px,
            pal,
            cx,
        );
    }

    let badge = fence_language_label(info).to_uppercase();
    let copy_key = format!("code:{start_line}");
    let is_copied = app.editor_ui.copied_key.as_deref() == Some(copy_key.as_str());
    let copy_label = if is_copied {
        app.t("Copied")
    } else {
        app.t("Copy code")
    };
    let copy_payload = code_body.clone();
    let code_empty = code_body.trim().is_empty();

    if reading_only {
        let card_bg = hex("#20252a");
        let head_bg = hex("#242a30");
        let card_border = hex("#30373e");
        let head_fg = hex("#8b959f");
        let btn_border = if is_copied {
            hex("#78c6b5")
        } else {
            hex("#3b444c")
        };
        let btn_fg = if is_copied { hex("#78c6b5") } else { head_fg };
        let code_lines = render_highlighted_code_block(&code_body, info, 13.0, true, pal);

        return div()
            .id(("read-code", start_line))
            .my(px(20.0))
            .rounded(px(9.0))
            .bg(card_bg)
            .border_1()
            .border_color(card_border)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(13.0))
                    .py(px(7.0))
                    .bg(head_bg)
                    .border_b_1()
                    .border_color(card_border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(head_fg)
                            .child(badge),
                    )
                    .child(
                        div()
                            .id(("read-copy-code", start_line))
                            .px(px(9.0))
                            .py(px(2.0))
                            .rounded(px(999.0))
                            .border_1()
                            .border_color(btn_border)
                            .font_family(FONT_MONO)
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(btn_fg)
                            .when(code_empty, |b| b.opacity(0.45))
                            .when(!code_empty, |b| {
                                b.cursor_pointer()
                                    .hover(|s| s.bg(hex("#2b3137")).text_color(hex("#d7dde2")))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copy_payload.clone(),
                                        ));
                                        this.editor_ui.copied_key = Some(copy_key.clone());
                                        cx.notify();
                                    }))
                            })
                            .child(copy_label),
                    ),
            )
            .child(
                div()
                    .px(px(19.0))
                    .py(px(17.0))
                    .flex()
                    .flex_col()
                    .children(code_lines),
            )
            .into_any_element();
    }

    // Live Preview code card (matches `assets/readme/{zh,en}/live-preview.webp`):
    // `.cm-live-code` in `--sidebar-bg`, top-left inline pills `[TS]` + `[Copy code]`
    let code_lines = render_highlighted_code_block(&code_body, info, base_px * 0.9, false, pal);
    div()
        .id(("live-code", start_line))
        .my(px(8.0))
        .px(px(14.0))
        .pt(px(10.0))
        .pb(px(12.0))
        .rounded(px(8.0))
        .bg(pal.sidebar_bg)
        .border_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.0))
                .child(
                    div()
                        .id(("live-code-badge", start_line))
                        .px(px(9.0))
                        .py(px(2.5))
                        .rounded(px(999.0))
                        .border_1()
                        .border_color(pal.border)
                        .bg(pal.bg_elevated)
                        .font_family(FONT_MONO)
                        .text_size(px((base_px * 0.68).max(10.5)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_muted)
                        .cursor_text()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.activate_live_line(start_line, start_byte);
                            this.editor_focus.focus(window, cx);
                            cx.notify();
                        }))
                        .child(badge),
                )
                .child(
                    div()
                        .id(("live-copy-code", start_line))
                        .px(px(9.0))
                        .py(px(2.5))
                        .rounded(px(999.0))
                        .border_1()
                        .border_color(if is_copied { pal.accent } else { pal.border })
                        .font_family(FONT_MONO)
                        .text_size(px((base_px * 0.68).max(10.5)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_copied { pal.accent } else { pal.fg_muted })
                        .when(code_empty, |b| b.opacity(0.5))
                        .when(!code_empty, |b| {
                            b.cursor_pointer()
                                .hover(|s| {
                                    s.border_color(pal.border_strong)
                                        .bg(pal.bg_elevated)
                                        .text_color(pal.fg)
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        copy_payload.clone(),
                                    ));
                                    this.editor_ui.copied_key = Some(copy_key.clone());
                                    cx.notify();
                                }))
                        })
                        .child(copy_label),
                ),
        )
        .child(
            div()
                .id(("live-code-body", start_line))
                .w_full()
                .flex()
                .flex_col()
                .cursor_text()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_live_line(start_line, start_byte);
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
                .children(code_lines),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_mermaid_card(
    app: &mut StudioApp,
    code_body: String,
    start_line: usize,
    start_byte: usize,
    reading_only: bool,
    base_px: f32,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let copy_key = format!("mermaid:{start_line}");
    let is_copied = app.editor_ui.copied_key.as_deref() == Some(copy_key.as_str());
    let copy_label = if is_copied {
        app.t("Copied")
    } else {
        app.t("Copy source")
    };
    let source_toggle_label = app.t("Mermaid source");
    let copy_payload = code_body.clone();

    let (diagram_el, failed) = match app.cached_mermaid_image(&code_body, pal.resolved) {
        Ok(render_img) => (
            div()
                .w_full()
                .min_h(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img(render_img)
                        .max_h(px(360.0))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
            false,
        ),
        Err(err) => (
            div()
                .w_full()
                .py(px(6.0))
                .px(px(4.0))
                .font_family(FONT_MONO)
                .text_size(px(12.0))
                .text_color(pal.danger)
                .child(err)
                .into_any_element(),
            true,
        ),
    };

    if reading_only {
        let is_open = failed || app.editor_ui.expanded_mermaid_sources.contains(&start_line);
        let arrow = if is_open { "▾" } else { "▸" };
        let src_preview = code_body.clone();

        return div()
            .id(("read-mermaid", start_line))
            .my(px(20.0))
            .flex()
            .flex_col()
            .gap(px(7.0))
            .child(
                div()
                    .w_full()
                    .p(px(14.0))
                    .rounded(px(10.0))
                    .bg(pal.bg_elevated)
                    .border_1()
                    .border_color(if failed { pal.danger } else { pal.border })
                    .child(diagram_el),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id(("mermaid-toggle", start_line))
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .font_family(FONT_UI)
                            .text_size(px(11.5))
                            .text_color(pal.fg_faint)
                            .hover(|s| s.text_color(pal.fg_muted))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.editor_ui.toggle_mermaid_source(start_line);
                                cx.notify();
                            }))
                            .child(arrow)
                            .child(source_toggle_label),
                    )
                    .child(
                        div()
                            .id(("read-mermaid-copy", start_line))
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(999.0))
                            .border_1()
                            .border_color(if is_copied { pal.accent } else { pal.border })
                            .bg(pal.bg_elevated)
                            .font_family(FONT_MONO)
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if is_copied { pal.accent } else { pal.fg_muted })
                            .cursor_pointer()
                            .hover(|s| {
                                s.border_color(pal.border_strong)
                                    .bg(pal.bg)
                                    .text_color(pal.fg)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    copy_payload.clone(),
                                ));
                                this.editor_ui.copied_key = Some(copy_key.clone());
                                cx.notify();
                            }))
                            .child(copy_label),
                    ),
            )
            .when(is_open, |blk| {
                blk.child(
                    div()
                        .mt(px(4.0))
                        .p(px(14.0))
                        .rounded(px(8.0))
                        .bg(hex("#20252a"))
                        .border_1()
                        .border_color(hex("#30373e"))
                        .font_family(FONT_MONO)
                        .text_size(px(12.5))
                        .text_color(hex("#e6edf3"))
                        .child(src_preview),
                )
            })
            .into_any_element();
    }

    div()
        .id(("live-mermaid", start_line))
        .my(px(8.0))
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(8.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(if failed { pal.danger } else { pal.border })
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .id(("live-mermaid-badge", start_line))
                        .px(px(9.0))
                        .py(px(2.0))
                        .rounded(px(999.0))
                        .border_1()
                        .border_color(pal.border)
                        .bg(pal.bg_elevated)
                        .font_family(FONT_MONO)
                        .text_size(px((base_px * 0.68).max(10.5)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_muted)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.activate_live_line(start_line, start_byte);
                            this.editor_focus.focus(window, cx);
                            cx.notify();
                        }))
                        .child("MERMAID"),
                )
                .child(
                    div()
                        .id(("live-mermaid-copy", start_line))
                        .px(px(9.0))
                        .py(px(2.0))
                        .rounded(px(999.0))
                        .border_1()
                        .border_color(if is_copied { pal.accent } else { pal.border })
                        .font_family(FONT_MONO)
                        .text_size(px((base_px * 0.68).max(10.5)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_copied { pal.accent } else { pal.fg_muted })
                        .cursor_pointer()
                        .hover(|s| {
                            s.border_color(pal.border_strong)
                                .bg(pal.bg_elevated)
                                .text_color(pal.fg)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_payload.clone()));
                            this.editor_ui.copied_key = Some(copy_key.clone());
                            cx.notify();
                        }))
                        .child(copy_label),
                ),
        )
        .child(
            div()
                .id(("live-mermaid-body", start_line))
                .cursor_text()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_live_line(start_line, start_byte);
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
                .child(diagram_el),
        )
        .into_any_element()
}
