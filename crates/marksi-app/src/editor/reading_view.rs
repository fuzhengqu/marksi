use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, IntoElement};
use marksi_core::markdown::{resolve_text_direction, TextDirection};
use marksi_core::strict_markdown::extract_front_matter;

use crate::app_state::StudioApp;
use crate::editor::code_cards::render_fenced_block;
use crate::editor::inline_render::{render_inline_spans, InlineRenderOpts};
use crate::editor::live_blocks::{render_display_math_block, render_image_block};
use crate::editor::markdown_parse::{
    is_closing_fence, is_horizontal_rule, is_toc_line, parse_atx_heading, parse_blockquote_line,
    parse_opening_fence, parse_ordered_list_prefix, parse_setext_underline, parse_standalone_image,
    parse_task_item, parse_unordered_item,
};
use crate::editor::reading_blocks::{render_reading_blockquote, render_reading_heading};
use crate::editor::reading_parts::{
    render_image_context_menu, render_large_preview_gate, render_reading_footnotes, render_toc_card,
};
use crate::editor::table_editor::render_table_block;
use crate::theme::{
    StudioPalette, CONTENT_WIDTH_MAX, CONTENT_WIDTH_MIN, EDITOR_FONT_SIZE_MAX,
    EDITOR_FONT_SIZE_MIN, FONT_EDITOR,
};

/// Renders Reading View 1:1 with `main:src/components/PreviewPane.tsx` and
/// `assets/readme/{zh,en}/reading.webp`:
/// - Centered column `max-width: content_width + 72px`, padding `50px 36px 160px`, line-height `1.78`
/// - Front matter hidden (never rendered as body content)
/// - H1 uses Georgia serif `2.2em` + `1px solid --border` bottom rule; H2 `1.55em` bold
/// - Tables match exact bordered grid + `--sidebar-bg` header + `--table-stripe` even rows
/// - Mermaid blocks render bordered diagram card + collapsible `▸ Mermaid 源码` / `Copy source` row
/// - Blockquotes render `3px solid --accent` left bar + `--accent-soft` fill + italic muted text
/// - GitHub alerts render `4px solid --alert-color` + tinted background + uppercase title
/// - `[TOC]` renders linked Contents card
/// - Footnote definitions render in a bottom `.footnotes` section separated by `<hr>`
/// - Documents >= 500k chars show the `.large-preview-gate` confirmation card first
/// - Right-clicking a loaded image opens `.image-context-menu`
pub fn render_reading_view(
    app: &mut StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let source_rc = app.cached_source();
    let source: &str = &source_rc;
    let zoom = app.settings.zoom_level;
    let base_px = (app.settings.editor_font_size as f32)
        .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
        * zoom;
    let col_width =
        ((app.settings.content_width as f32).clamp(CONTENT_WIDTH_MIN, CONTENT_WIDTH_MAX) + 72.0)
            * zoom;
    let line_height_px = base_px * 1.78;

    let large_doc = app.is_large_file();
    if large_doc && !app.editor_ui.confirmed_large_preview {
        let char_count = app.active_tab().buffer.len_chars();
        return render_large_preview_gate(app, char_count, pal, cx);
    }

    let strict_mode = app.settings.strict_mode;
    let is_rtl = resolve_text_direction(source, app.settings.text_direction) == TextDirection::Rtl;
    let parse = crate::editor::view_cache::cached_view_parse(app);
    let lines: Vec<&str> = source.split('\n').collect();
    let line_ranges = &parse.line_ranges;
    let tables = &parse.tables;
    let footnotes = &parse.footnotes;
    let link_refs = &parse.link_refs;
    let outline = app.active_tab().outline_arc(strict_mode);

    let mut blocks: Vec<AnyElement> = Vec::new();
    let mut i = extract_front_matter(source)
        .map(|f| f.line_count)
        .unwrap_or(0);
    let mut image_counter = 0usize;
    let mut ordered_run: Option<(usize, usize, usize)> = None;

    while i < lines.len() {
        let line_no = i + 1;
        let raw = lines[i].trim_end_matches('\r');
        let trimmed = raw.trim();
        let line_start = line_ranges.get(i).map(|r| r.start).unwrap_or(0);

        if parse_ordered_list_prefix(raw).is_none() {
            ordered_run = None;
        }

        // Skip footnote definition lines in main body (rendered in bottom footnotes section)
        if footnotes.def_covered_lines.contains(&line_no) {
            i += 1;
            continue;
        }

        // 1. `[TOC]` table of contents block
        if is_toc_line(trimmed) {
            if !outline.is_empty() {
                blocks.push(render_toc_card(outline.as_slice(), base_px, pal, cx));
            }
            i += 1;
            continue;
        }

        // 2. Table
        if let Some((t_idx, table)) = tables
            .iter()
            .enumerate()
            .find(|(_, t)| t.start_line == line_no)
        {
            let tbl_el = render_table_block(
                app, t_idx, table, base_px, true, footnotes, link_refs, pal, cx,
            );
            blocks.push(tbl_el.into_any_element());
            i = table.end_line;
            continue;
        }

        // 3. Fenced Code or Mermaid Diagram
        if let Some((fence_ch, fence_len)) = parse_opening_fence(raw) {
            let trimmed_start = raw.trim_start_matches(' ');
            let info = trimmed_start[fence_len..].trim();
            let mut end_i = i + 1;
            let mut body_lines = Vec::new();
            while end_i < lines.len()
                && !is_closing_fence(lines[end_i].trim_end_matches('\r'), fence_ch, fence_len)
            {
                body_lines.push(lines[end_i].trim_end_matches('\r'));
                end_i += 1;
            }
            blocks.push(render_fenced_block(
                app,
                info,
                body_lines.join("\n"),
                line_no,
                line_start,
                true,
                true,
                base_px,
                pal,
                cx,
            ));
            i = (end_i + 1).min(lines.len());
            continue;
        }

        // 4. Display Math `$$...$$`
        if trimmed.starts_with("$$") {
            let (formula_opt, end_i) = if trimmed.len() > 4 && trimmed.ends_with("$$") {
                (Some(trimmed[2..trimmed.len() - 2].trim().to_string()), i)
            } else {
                let mut e = i + 1;
                let mut flines = Vec::new();
                while e < lines.len() && !lines[e].trim().starts_with("$$") {
                    flines.push(lines[e].trim_end_matches('\r'));
                    e += 1;
                }
                if e < lines.len() {
                    (Some(flines.join("\n")), e)
                } else {
                    (None, i)
                }
            };
            if let Some(formula) = formula_opt {
                if !formula.trim().is_empty() {
                    blocks.push(render_display_math_block(
                        app, &formula, line_no, line_start, true, pal, cx,
                    ));
                    i = (end_i + 1).min(lines.len());
                    continue;
                }
            }
        }

        // 5. Standalone Image
        if trimmed.starts_with("![") && trimmed.contains("](") {
            if let Some((alt, src_raw, attrs)) = parse_standalone_image(trimmed) {
                let cur_idx = image_counter;
                image_counter += 1;
                blocks.push(render_image_block(
                    app, alt, src_raw, attrs, cur_idx, line_no, line_start, true, pal, cx,
                ));
                i += 1;
                continue;
            }
        }

        // 6. Setext Heading
        if !trimmed.is_empty() && i + 1 < lines.len() {
            if let Some(level) = parse_setext_underline(lines[i + 1]) {
                if !trimmed.starts_with('>') && !trimmed.starts_with('#') {
                    blocks.push(render_reading_heading(
                        app,
                        trimmed,
                        level,
                        line_no,
                        blocks.is_empty(),
                        base_px,
                        is_rtl,
                        footnotes,
                        link_refs,
                        pal,
                        cx,
                    ));
                    i += 2;
                    continue;
                }
            }
        }

        // 7. ATX Heading
        if let Some((level, _, title)) = parse_atx_heading(raw, strict_mode) {
            blocks.push(render_reading_heading(
                app,
                title,
                level,
                line_no,
                blocks.is_empty(),
                base_px,
                is_rtl,
                footnotes,
                link_refs,
                pal,
                cx,
            ));
            i += 1;
            continue;
        }

        // 8. Horizontal Rule
        if is_horizontal_rule(trimmed) {
            blocks.push(
                div()
                    .my(px(base_px * 2.0))
                    .w_full()
                    .h(px(1.0))
                    .bg(pal.border)
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 9. Blockquote / GitHub Alert (grouped across consecutive `>` lines)
        if parse_blockquote_line(raw).is_some() {
            let start_i = i;
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let l = lines[i].trim_end_matches('\r');
                if let Some((d, inner)) = parse_blockquote_line(l) {
                    quote_lines.push((d, l, inner));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(render_reading_blockquote(
                app,
                &quote_lines,
                start_i + 1,
                base_px,
                is_rtl,
                footnotes,
                link_refs,
                pal,
                cx,
            ));
            continue;
        }

        // 10. Task List Item (read-only checkbox matching `.markdown-body .task-checkbox`)
        if let Some((indent, checked, body)) = parse_task_item(raw) {
            let opts = InlineRenderOpts {
                font_px: base_px,
                base_color: pal.fg,
                line_no,
                is_reading: true,
                allow_math: true,
                footnotes,
                link_refs,
            };
            let spans = render_inline_spans(app, body, &opts, pal, cx);
            blocks.push(
                div()
                    .my(px(3.0))
                    .pl(px(6.0 + (indent as f32) * 10.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(14.0))
                            .h(px(14.0))
                            .rounded(px(3.0))
                            .border_1()
                            .border_color(if checked {
                                pal.accent
                            } else {
                                pal.border_strong
                            })
                            .bg(if checked { pal.accent } else { pal.bg })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(pal.bg)
                            .child(if checked { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .children(spans),
                    )
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 11. Unordered List Item
        if let Some((indent, body)) = parse_unordered_item(raw) {
            let opts = InlineRenderOpts {
                font_px: base_px,
                base_color: pal.fg,
                line_no,
                is_reading: true,
                allow_math: true,
                footnotes,
                link_refs,
            };
            let spans = render_inline_spans(app, body, &opts, pal, cx);
            blocks.push(
                div()
                    .my(px(3.0))
                    .pl(px(18.0 + (indent as f32) * 10.0))
                    .flex()
                    .items_baseline()
                    .gap(px(8.0))
                    .child(div().text_size(px(base_px)).text_color(pal.fg).child("•"))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .children(spans),
                    )
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 12. Ordered List Item
        if let Some((indent, num, delim, body)) = parse_ordered_list_prefix(raw) {
            let display_num = match ordered_run {
                Some((prev_ind, start, step)) if prev_ind == indent => {
                    ordered_run = Some((indent, start, step + 1));
                    start + step + 1
                }
                _ => {
                    ordered_run = Some((indent, num.max(1), 0));
                    num.max(1)
                }
            };
            let opts = InlineRenderOpts {
                font_px: base_px,
                base_color: pal.fg,
                line_no,
                is_reading: true,
                allow_math: true,
                footnotes,
                link_refs,
            };
            let spans = render_inline_spans(app, body, &opts, pal, cx);
            blocks.push(
                div()
                    .my(px(3.0))
                    .pl(px(18.0 + (indent as f32) * 10.0))
                    .flex()
                    .items_baseline()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(base_px))
                            .text_color(pal.fg_muted)
                            .child(format!("{display_num}{delim}")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .children(spans),
                    )
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 13. Empty line spacer
        if trimmed.is_empty() {
            blocks.push(div().h(px(base_px * 0.65)).into_any_element());
            i += 1;
            continue;
        }

        // 14. Standard paragraph
        let opts = InlineRenderOpts {
            font_px: base_px,
            base_color: pal.fg,
            line_no,
            is_reading: true,
            allow_math: true,
            footnotes,
            link_refs,
        };
        let spans = render_inline_spans(app, raw, &opts, pal, cx);
        blocks.push(
            div()
                .my(px(4.0))
                .min_h(px(line_height_px))
                .flex()
                .flex_wrap()
                .items_center()
                .when(is_rtl, |d| d.justify_end())
                .children(spans)
                .into_any_element(),
        );
        i += 1;
    }

    // Bottom footnotes section (`.markdown-body .footnotes`)
    if !footnotes.definitions.is_empty() {
        blocks.push(render_reading_footnotes(
            app, footnotes, base_px, link_refs, pal, cx,
        ));
    }

    let ctx_menu = render_image_context_menu(app, pal, cx);

    div()
        .id("reading-pane")
        .relative()
        .size_full()
        .bg(pal.bg)
        .font_family(FONT_EDITOR)
        .on_click(cx.listener(|this, _, _, cx| {
            if this.editor_ui.image_context_menu.is_some() {
                this.editor_ui.dismiss_image_context_menu();
                cx.notify();
            }
        }))
        .child(
            div()
                .id("reading-scroll")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&app.editor_ui.reading_scroll)
                .child(
                    div()
                        .w_full()
                        .flex()
                        .justify_center()
                        .pt(px(50.0 * zoom))
                        .pb(px(160.0 * zoom))
                        .px(px(36.0 * zoom))
                        .child(
                            div()
                                .w_full()
                                .max_w(px(col_width))
                                .flex()
                                .flex_col()
                                .children(blocks),
                        ),
                ),
        )
        .when_some(ctx_menu, |root, menu| root.child(menu))
        .into_any_element()
}
