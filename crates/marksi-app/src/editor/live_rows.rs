use std::collections::HashMap;

use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight};

use crate::app_state::StudioApp;
use crate::editor::inline_render::{render_inline_spans, InlineRenderOpts};
use crate::editor::live_blocks::{alert_bg, alert_color};
use crate::editor::markdown_parse::{parse_alert_marker, FootnoteIndex};
use crate::theme::{StudioPalette, FONT_BRAND_SERIF};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_live_heading(
    app: &mut StudioApp,
    title: &str,
    level: usize,
    line_no: usize,
    line_end: usize,
    base_px: f32,
    is_rtl: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let scale = match level {
        1 => 1.9,
        2 => 1.55,
        3 => 1.3,
        4 => 1.15,
        5 => 1.05,
        _ => 1.0,
    };
    let h_px = base_px * scale;
    let color = if level == 6 { pal.fg_muted } else { pal.fg };
    let opts = InlineRenderOpts {
        font_px: h_px,
        base_color: color,
        line_no,
        is_reading: false,
        allow_math: true,
        footnotes,
        link_refs,
    };
    let spans = render_inline_spans(app, title, &opts, pal, cx);
    let mut heading = div()
        .id(("live-h", line_no))
        .w_full()
        .px(px(8.0))
        .pt(px(match level {
            1 => base_px * 0.5,
            2 => base_px * 0.44,
            3 => base_px * 0.34,
            _ => base_px * 0.24,
        }))
        .pb(px(match level {
            1 => base_px * 0.24,
            2 => base_px * 0.1,
            _ => 2.0,
        }))
        .mb(px(if level == 1 { 8.0 } else { 4.0 }))
        .font_weight(FontWeight::BOLD)
        .flex()
        .flex_wrap()
        .items_baseline()
        .when(is_rtl, |d| d.justify_end())
        .cursor_text()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.activate_live_line(line_no, line_end);
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .children(spans);

    if level == 1 {
        heading = heading
            .font_family(FONT_BRAND_SERIF)
            .border_b_1()
            .border_color(pal.border);
    }
    heading.into_any_element()
}

/// Task item (`- [ ] ...` / `- [x] ...`) matching `assets/readme/{zh,en}/live-preview.webp`:
/// bullet `•` + 13×13 accent checkbox + accent text (clicking toggles `[ ]`/`[x]`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_live_task_row(
    app: &mut StudioApp,
    indent: usize,
    checked: bool,
    body: &str,
    line_no: usize,
    line_end: usize,
    base_px: f32,
    line_height_px: f32,
    allow_math: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let opts = InlineRenderOpts {
        font_px: base_px,
        base_color: pal.accent,
        line_no,
        is_reading: false,
        allow_math,
        footnotes,
        link_refs,
    };
    let body_spans = render_inline_spans(app, body, &opts, pal, cx);
    div()
        .id(("live-task", line_no))
        .w_full()
        .min_h(px(line_height_px))
        .pl(px(8.0 + (indent as f32) * 8.0))
        .pr(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .w(px(8.0))
                .text_size(px(base_px))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.accent)
                .child("•"),
        )
        .child(
            div()
                .id(("task-box", line_no))
                .w(px(13.0))
                .h(px(13.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if checked {
                    pal.accent
                } else {
                    pal.border_strong
                })
                .bg(if checked { pal.accent } else { pal.bg_elevated })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(9.5))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.brand_mark_fg)
                .cursor_pointer()
                .hover(|s| s.border_color(pal.accent))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.settings.read_only_mode {
                        this.active_tab_mut().toggle_task_on_line(line_no);
                        cx.notify();
                    }
                }))
                .child(if checked { "✓" } else { "" }),
        )
        .child(
            div()
                .id(("live-task-body", line_no))
                .flex_1()
                .flex()
                .flex_wrap()
                .items_baseline()
                .cursor_text()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_live_line(line_no, line_end);
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
                .children(body_spans),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_live_list_row(
    app: &mut StudioApp,
    indent: usize,
    marker: String,
    ordered: bool,
    body: &str,
    line_no: usize,
    line_end: usize,
    base_px: f32,
    line_height_px: f32,
    allow_math: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let opts = InlineRenderOpts {
        font_px: base_px,
        base_color: pal.fg,
        line_no,
        is_reading: false,
        allow_math,
        footnotes,
        link_refs,
    };
    let body_spans = render_inline_spans(app, body, &opts, pal, cx);
    let marker_el = if ordered {
        div()
            .min_w(px(22.0))
            .text_size(px(base_px))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(pal.accent)
            .child(marker)
    } else {
        div()
            .text_size(px(base_px))
            .font_weight(FontWeight::BOLD)
            .text_color(pal.accent)
            .child(marker)
    };
    div()
        .id((if ordered { "live-ol" } else { "live-ul" }, line_no))
        .w_full()
        .min_h(px(line_height_px))
        .pl(px(8.0 + (indent as f32) * 8.0))
        .pr(px(8.0))
        .flex()
        .items_baseline()
        .gap(px(if ordered { 6.0 } else { 8.0 }))
        .cursor_text()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.activate_live_line(line_no, line_end);
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .child(marker_el)
        .child(
            div()
                .flex_1()
                .flex()
                .flex_wrap()
                .items_baseline()
                .children(body_spans),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_live_quote_or_alert(
    app: &mut StudioApp,
    raw: &str,
    depth: usize,
    inner: &str,
    line_no: usize,
    line_start: usize,
    line_end: usize,
    base_px: f32,
    line_height_px: f32,
    allow_math: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let alert = if depth == 1 {
        parse_alert_marker(raw)
    } else {
        None
    };
    if let Some((kind, _, marker_end)) = alert {
        let rest = raw.get(marker_end..).unwrap_or("").trim();
        let opts = InlineRenderOpts {
            font_px: base_px,
            base_color: pal.fg,
            line_no,
            is_reading: false,
            allow_math,
            footnotes,
            link_refs,
        };
        let spans = render_inline_spans(app, rest, &opts, pal, cx);
        return div()
            .id(("live-alert", line_no))
            .w_full()
            .min_h(px(line_height_px))
            .pl(px(14.0))
            .pr(px(12.0))
            .py(px(4.0))
            .border_l_3()
            .border_color(alert_color(kind, pal))
            .bg(alert_bg(kind, pal))
            .flex()
            .flex_wrap()
            .items_baseline()
            .gap(px(6.0))
            .cursor_text()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.activate_live_line(line_no, line_start);
                this.editor_focus.focus(window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .text_size(px(base_px * 0.78))
                    .font_weight(FontWeight::BOLD)
                    .text_color(alert_color(kind, pal))
                    .child(kind.title().to_uppercase()),
            )
            .children(spans)
            .into_any_element();
    }

    let opts = InlineRenderOpts {
        font_px: base_px,
        base_color: pal.fg_muted,
        line_no,
        is_reading: false,
        allow_math,
        footnotes,
        link_refs,
    };
    let spans = render_inline_spans(app, inner, &opts, pal, cx);
    div()
        .id(("live-quote", line_no))
        .w_full()
        .min_h(px(line_height_px))
        .pl(px(14.0 * depth as f32))
        .pr(px(12.0))
        .py(px(3.0))
        .border_l_3()
        .border_color(pal.accent)
        .bg(pal.accent_soft)
        .italic()
        .flex()
        .flex_wrap()
        .items_baseline()
        .cursor_text()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.activate_live_line(line_no, line_end);
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .children(spans)
        .into_any_element()
}

/// Active line (raw source) or inactive prose paragraph in Live Preview.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_live_paragraph_row(
    app: &mut StudioApp,
    raw: &str,
    line_no: usize,
    line_end: usize,
    is_active: bool,
    is_toc: bool,
    has_hit: bool,
    is_active_hit: bool,
    base_px: f32,
    line_height_px: f32,
    is_rtl: bool,
    allow_rich: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let row_bg = if is_active_hit {
        pal.search_match_selected
    } else if has_hit {
        pal.search_match
    } else {
        pal.bg
    };

    let content_el: AnyElement = if is_active || is_toc {
        div()
            .w_full()
            .text_size(px(base_px))
            .text_color(pal.fg)
            .child(raw.to_string())
            .into_any_element()
    } else {
        let opts = InlineRenderOpts {
            font_px: base_px,
            base_color: pal.fg,
            line_no,
            is_reading: false,
            allow_math: allow_rich,
            footnotes,
            link_refs,
        };
        let spans = render_inline_spans(app, raw, &opts, pal, cx);
        div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .when(is_rtl, |d| d.justify_end())
            .children(spans)
            .into_any_element()
    };

    div()
        .id(("live-p", line_no))
        .w_full()
        .min_h(px(line_height_px))
        .px(px(8.0))
        .bg(row_bg)
        .cursor_text()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.activate_live_line(line_no, line_end);
            this.editor_ui.find_focus = crate::editor::state::FindFocusField::None;
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .child(content_el)
        .into_any_element()
}
