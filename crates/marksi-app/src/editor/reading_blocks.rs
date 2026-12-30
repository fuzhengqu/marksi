use std::collections::HashMap;

use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight};

use crate::app_state::StudioApp;
use crate::editor::inline_render::{render_inline_spans, InlineRenderOpts};
use crate::editor::live_blocks::{alert_bg, alert_color};
use crate::editor::markdown_parse::{parse_alert_marker, FootnoteIndex};
use crate::theme::{StudioPalette, FONT_BRAND_SERIF};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_reading_heading(
    app: &mut StudioApp,
    title: &str,
    level: usize,
    line_no: usize,
    is_first: bool,
    base_px: f32,
    is_rtl: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let scale = match level {
        1 => 2.2,
        2 => 1.55,
        3 => 1.29,
        4 => 1.12,
        5 => 1.01,
        _ => 0.96,
    };
    let h_px = base_px * scale;
    let color = if level == 6 { pal.fg_muted } else { pal.fg };
    let opts = InlineRenderOpts {
        font_px: h_px,
        base_color: color,
        line_no,
        is_reading: true,
        allow_math: true,
        footnotes,
        link_refs,
    };
    let spans = render_inline_spans(app, title, &opts, pal, cx);
    let top_margin = if is_first {
        0.0
    } else if level == 1 {
        base_px * 0.2
    } else {
        base_px * 1.4
    };
    let mut heading = div()
        .w_full()
        .mt(px(top_margin))
        .mb(px(base_px * 0.62))
        .font_weight(if level == 1 {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::BOLD
        })
        .flex()
        .flex_wrap()
        .items_baseline()
        .when(is_rtl, |d| d.justify_end())
        .children(spans);

    if level == 1 {
        heading = heading
            .font_family(FONT_BRAND_SERIF)
            .pb(px(base_px * 0.3))
            .border_b_1()
            .border_color(pal.border);
    }
    heading.into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_reading_blockquote(
    app: &mut StudioApp,
    lines: &[(usize, &str, &str)],
    start_line: usize,
    base_px: f32,
    is_rtl: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    if let Some(&(1, first_raw, _)) = lines.first() {
        if let Some((kind, _, marker_end)) = parse_alert_marker(first_raw) {
            let mut body_rows = Vec::new();
            let first_rest = first_raw.get(marker_end..).unwrap_or("").trim();
            if !first_rest.is_empty() {
                let opts = InlineRenderOpts {
                    font_px: base_px,
                    base_color: pal.fg,
                    line_no: start_line,
                    is_reading: true,
                    allow_math: true,
                    footnotes,
                    link_refs,
                };
                body_rows.push(
                    div()
                        .flex()
                        .flex_wrap()
                        .children(render_inline_spans(app, first_rest, &opts, pal, cx)),
                );
            }
            for (idx, &(_, _, inner)) in lines.iter().enumerate().skip(1) {
                if !inner.trim().is_empty() {
                    let opts = InlineRenderOpts {
                        font_px: base_px,
                        base_color: pal.fg,
                        line_no: start_line + idx,
                        is_reading: true,
                        allow_math: true,
                        footnotes,
                        link_refs,
                    };
                    body_rows.push(
                        div()
                            .flex()
                            .flex_wrap()
                            .children(render_inline_spans(app, inner, &opts, pal, cx)),
                    );
                }
            }
            return div()
                .my(px(18.0))
                .px(px(16.0))
                .py(px(12.0))
                .rounded_r(px(8.0))
                .border_l_4()
                .border_color(alert_color(kind, pal))
                .bg(alert_bg(kind, pal))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(base_px * 0.82))
                        .font_weight(FontWeight::BOLD)
                        .text_color(alert_color(kind, pal))
                        .child(kind.title().to_uppercase()),
                )
                .children(body_rows)
                .into_any_element();
        }
    }

    // Standard blockquote matching `assets/readme/{zh,en}/reading.webp`:
    // 3px solid `--accent` left border, `--accent-soft` fill, italic `--fg-muted` text
    let mut rows = Vec::new();
    for (idx, &(_, _, inner)) in lines.iter().enumerate() {
        let opts = InlineRenderOpts {
            font_px: base_px,
            base_color: pal.fg_muted,
            line_no: start_line + idx,
            is_reading: true,
            allow_math: true,
            footnotes,
            link_refs,
        };
        let spans = render_inline_spans(app, inner, &opts, pal, cx);
        rows.push(
            div()
                .italic()
                .flex()
                .flex_wrap()
                .when(is_rtl, |d| d.justify_end())
                .children(spans),
        );
    }

    let mut bq = div()
        .my(px(18.0))
        .px(px(18.0))
        .py(px(10.0))
        .bg(pal.accent_soft)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .children(rows);

    bq = if is_rtl {
        bq.border_r_3().border_color(pal.accent)
    } else {
        bq.border_l_3().border_color(pal.accent)
    };
    bq.into_any_element()
}
