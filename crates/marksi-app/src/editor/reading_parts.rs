use gpui::{div, prelude::*, px, AnyElement, ClipboardItem, Context, FontWeight};
use marksi_core::markdown::OutlineItem;

use crate::app_state::StudioApp;
use crate::editor::inline_render::{render_inline_spans, InlineRenderOpts};
use crate::editor::markdown_parse::FootnoteIndex;
use crate::tab_state::{ToastTone, ViewMode};
use crate::theme::{StudioPalette, FONT_MONO, FONT_UI};

/// Linked Table of Contents card for `[TOC]` paragraphs in Reading View
/// (matches `main:src/styles/app.css` `.markdown-body .table-of-contents`).
pub(crate) fn render_toc_card(
    outline: &[OutlineItem],
    base_px: f32,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    div()
        .my(px(20.0))
        .px(px(18.0))
        .py(px(14.0))
        .rounded(px(9.0))
        .border_1()
        .border_color(pal.border)
        .bg(pal.sidebar_bg)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .mb(px(4.0))
                .text_size(px(base_px * 0.72))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.fg_muted)
                .child("CONTENTS"),
        )
        .children(outline.iter().enumerate().map(|(idx, item)| {
            let indent = (item.level.saturating_sub(1) as f32) * (base_px * 1.1);
            let target_line = item.line;
            div()
                .id(("toc-item", idx))
                .pl(px(indent))
                .py(px(2.0))
                .text_size(px(base_px * 0.94))
                .text_color(pal.fg)
                .cursor_pointer()
                .hover(|s| s.text_color(pal.accent).underline())
                .on_click(cx.listener(move |this, _, _, cx| {
                    crate::editor::scroll::jump_to_line_and_scroll(this, target_line);
                    cx.notify();
                }))
                .child(item.text.clone())
        }))
        .into_any_element()
}

/// Bottom `.footnotes` section in Reading View.
pub(crate) fn render_reading_footnotes(
    app: &mut StudioApp,
    footnotes: &FootnoteIndex,
    base_px: f32,
    link_refs: &std::collections::HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let mut rows = Vec::new();
    for (idx, def) in footnotes.definitions.iter().enumerate() {
        let joined = def.text_lines.join(" ");
        let opts = InlineRenderOpts {
            font_px: base_px * 0.9,
            base_color: pal.fg_muted,
            line_no: def.start_line,
            is_reading: true,
            allow_math: true,
            footnotes,
            link_refs,
        };
        let spans = render_inline_spans(app, &joined, &opts, pal, cx);
        rows.push(
            div()
                .my(px(4.0))
                .flex()
                .items_baseline()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(base_px * 0.9))
                        .text_color(pal.fg_muted)
                        .child(format!("{}.", idx + 1)),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_wrap()
                        .items_baseline()
                        .children(spans),
                ),
        );
    }

    div()
        .mt(px(36.0))
        .pt(px(18.0))
        .border_t_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .children(rows)
        .into_any_element()
}

/// Centered `.large-preview-gate` confirmation card for documents >= 500,000 chars
/// (matches `main:src/components/PreviewPane.tsx`).
pub(crate) fn render_large_preview_gate(
    app: &StudioApp,
    char_count: usize,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let count_str = format_number_commas(char_count);
    let title = app.t("Large document");
    let body = app.t_args(
        "This document has {count} characters. Rendering the full reading view can take a while.",
        &[("count", count_str.clone())],
    );
    let render_lbl = app.t("Render reading view");
    let back_lbl = app.t("Back to source");
    let footnote = app.t("Print and image export render the full document automatically.");

    div()
        .id("large-preview-gate")
        .size_full()
        .bg(pal.bg)
        .font_family(FONT_UI)
        .flex()
        .justify_center()
        .pt(px(92.0))
        .px(px(32.0))
        .child(
            div()
                .max_w(px(520.0))
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(999.0))
                        .border_1()
                        .border_color(pal.border)
                        .font_family(FONT_MONO)
                        .text_size(px(11.0))
                        .text_color(pal.fg_muted)
                        .child(count_str),
                )
                .child(
                    div()
                        .mt(px(16.0))
                        .mb(px(6.0))
                        .text_size(px(17.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(title),
                )
                .child(
                    div()
                        .max_w(px(430.0))
                        .text_size(px(12.0))
                        .text_color(pal.fg_muted)
                        .child(body),
                )
                .child(
                    div()
                        .mt(px(18.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("large-gate-render")
                                .px(px(14.0))
                                .py(px(8.0))
                                .rounded(px(8.0))
                                .bg(pal.accent)
                                .border_1()
                                .border_color(pal.accent)
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(pal.brand_mark_fg)
                                .cursor_pointer()
                                .hover(|s| s.bg(pal.accent_strong))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.editor_ui.confirmed_large_preview = true;
                                    cx.notify();
                                }))
                                .child(render_lbl),
                        )
                        .child(
                            div()
                                .id("large-gate-back")
                                .px(px(14.0))
                                .py(px(8.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(pal.border)
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(pal.fg_muted)
                                .cursor_pointer()
                                .hover(|s| s.bg(pal.bg_elevated).text_color(pal.fg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_view_mode(ViewMode::LivePreview);
                                    cx.notify();
                                }))
                                .child(back_lbl),
                        ),
                )
                .child(
                    div()
                        .mt(px(14.0))
                        .text_size(px(10.0))
                        .text_color(pal.fg_faint)
                        .child(footnote),
                ),
        )
        .into_any_element()
}

/// Right-click `.image-context-menu` for loaded local images in Reading View
/// (matches `main:src/components/PreviewPane.tsx`).
pub(crate) fn render_image_context_menu(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<AnyElement> {
    let menu = app.editor_ui.image_context_menu.clone()?;
    let read_only = app.settings.read_only_mode;
    let view_lbl = app.t("View image");
    let fit_contain_lbl = app.t("Fit: contain");
    let fit_cover_lbl = app.t("Fit: cover");
    let orig_size_lbl = app.t("Original size");
    let copy_path_lbl = app.t("Copy image path");
    let open_lbl = app.t("Open image");
    let reveal_lbl = app.t("Reveal in folder");

    let path_for_view = menu.path.clone();
    let alt_for_view = menu.alt.clone();
    let path_for_copy = menu.path.to_string_lossy().into_owned();
    let path_for_open = menu.path.clone();
    let path_for_reveal = menu.path.clone();
    let img_idx = menu.image_index;
    let img_w = menu.width;
    let img_h = menu.height;

    let mut items: Vec<AnyElement> = vec![ctx_item(
        "img-ctx-view",
        view_lbl,
        pal,
        cx.listener(move |this, _, _, cx| {
            this.editor_ui.dismiss_image_context_menu();
            this.open_image_lightbox(path_for_view.clone(), alt_for_view.clone());
            cx.notify();
        }),
    )];

    if !read_only {
        items.push(ctx_sep(pal));
        items.push(ctx_item(
            "img-ctx-contain",
            fit_contain_lbl,
            pal,
            cx.listener(move |this, _, _, cx| {
                this.editor_ui.dismiss_image_context_menu();
                let src = this.active_tab().buffer.text();
                if let Some((range, repl)) = crate::editor::image_attrs::set_image_fit_in_markdown(
                    &src, img_idx, "contain", img_w, img_h,
                ) {
                    this.active_tab_mut()
                        .buffer
                        .replace_byte_range(range, &repl);
                }
                cx.notify();
            }),
        ));
        items.push(ctx_item(
            "img-ctx-cover",
            fit_cover_lbl,
            pal,
            cx.listener(move |this, _, _, cx| {
                this.editor_ui.dismiss_image_context_menu();
                let src = this.active_tab().buffer.text();
                if let Some((range, repl)) = crate::editor::image_attrs::set_image_fit_in_markdown(
                    &src, img_idx, "cover", img_w, img_h,
                ) {
                    this.active_tab_mut()
                        .buffer
                        .replace_byte_range(range, &repl);
                }
                cx.notify();
            }),
        ));
        items.push(ctx_item(
            "img-ctx-reset",
            orig_size_lbl,
            pal,
            cx.listener(move |this, _, _, cx| {
                this.editor_ui.dismiss_image_context_menu();
                let src = this.active_tab().buffer.text();
                if let Some((range, repl)) =
                    crate::editor::image_attrs::clear_image_size_in_markdown(&src, img_idx)
                {
                    this.active_tab_mut()
                        .buffer
                        .replace_byte_range(range, &repl);
                }
                cx.notify();
            }),
        ));
    }

    items.push(ctx_sep(pal));
    items.push(ctx_item(
        "img-ctx-copy-path",
        copy_path_lbl,
        pal,
        cx.listener(move |this, _, _, cx| {
            this.editor_ui.dismiss_image_context_menu();
            cx.write_to_clipboard(ClipboardItem::new_string(path_for_copy.clone()));
            let msg = this.t("Copied image path.");
            this.show_toast(msg, ToastTone::Success, cx);
            cx.notify();
        }),
    ));

    items.push(ctx_sep(pal));
    items.push(ctx_item(
        "img-ctx-open",
        open_lbl,
        pal,
        cx.listener(move |this, _, _, cx| {
            this.editor_ui.dismiss_image_context_menu();
            if let Err(err) = open::that(&path_for_open) {
                let msg = this.t_args(
                    "Could not open image: {error}",
                    &[("error", err.to_string())],
                );
                this.show_toast(msg, ToastTone::Error, cx);
            }
            cx.notify();
        }),
    ));
    items.push(ctx_item(
        "img-ctx-reveal",
        reveal_lbl,
        pal,
        cx.listener(move |this, _, _, cx| {
            this.editor_ui.dismiss_image_context_menu();
            let dir = path_for_reveal.parent().unwrap_or(&path_for_reveal);
            if let Err(err) = open::that(dir) {
                let msg = this.t_args(
                    "Could not reveal image: {error}",
                    &[("error", err.to_string())],
                );
                this.show_toast(msg, ToastTone::Error, cx);
            }
            cx.notify();
        }),
    ));

    Some(
        div()
            .id("image-context-menu")
            .absolute()
            .left(menu.position.x)
            .top(menu.position.y)
            .w(px(228.0))
            .p(px(5.0))
            .rounded(px(10.0))
            .bg(pal.bg_elevated)
            .border_1()
            .border_color(pal.border)
            .shadow_lg()
            .font_family(FONT_UI)
            .flex()
            .flex_col()
            .children(items)
            .into_any_element(),
    )
}

fn ctx_item(
    id: &'static str,
    label: String,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .min_h(px(30.0))
        .px(px(10.0))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .text_size(px(12.0))
        .text_color(pal.fg)
        .cursor_pointer()
        .hover(|s| s.bg(pal.hover))
        .on_click(on_click)
        .child(label)
        .into_any_element()
}

fn ctx_sep(pal: &StudioPalette) -> AnyElement {
    div()
        .my(px(5.0))
        .mx(px(8.0))
        .h(px(1.0))
        .bg(pal.border)
        .into_any_element()
}

fn format_number_commas(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
