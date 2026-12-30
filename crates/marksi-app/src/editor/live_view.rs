use gpui::{div, prelude::*, px, AnyElement, Context};
use marksi_core::markdown::{resolve_text_direction, TextDirection};
use marksi_core::strict_markdown::extract_front_matter;

use crate::app_state::StudioApp;
use crate::editor::code_cards::render_fenced_block;
use crate::editor::highlight::{find_hit_flags, wrap_live_block, LiveHighlight};
use crate::editor::live_blocks::{
    render_display_math_block, render_front_matter_card, render_image_block,
    render_live_footnote_def_card,
};
use crate::editor::live_rows::{
    render_live_heading, render_live_list_row, render_live_paragraph_row,
    render_live_quote_or_alert, render_live_task_row,
};
use crate::editor::markdown_parse::{
    current_focus_block_lines, is_closing_fence, is_horizontal_rule, is_mermaid_fence, is_toc_line,
    parse_atx_heading, parse_blockquote_line, parse_opening_fence, parse_ordered_list_prefix,
    parse_setext_underline, parse_standalone_image, parse_task_item, parse_unordered_item,
    LIVE_MERMAID_MAX_DIAGRAMS, LIVE_PREVIEW_MAX_CHARS, LIVE_TABLE_MAX_COUNT,
};
use crate::editor::source_view::render_source_view;
use crate::editor::table_editor::render_table_block;
use crate::theme::{
    StudioPalette, CONTENT_WIDTH_MAX, CONTENT_WIDTH_MIN, EDITOR_FONT_SIZE_MAX,
    EDITOR_FONT_SIZE_MIN, FONT_EDITOR,
};

/// Renders the Live Preview editing surface 1:1 with `main:src/editor/livePreview.ts`
/// and `assets/readme/{zh,en}/live-preview.webp`.
pub fn render_live_view(
    app: &mut StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let source_rc = app.cached_source();
    let source: &str = &source_rc;
    if app.is_large_file() {
        return render_source_view(app, pal, cx).into_any_element();
    }

    let zoom = app.settings.zoom_level;
    let base_px = (app.settings.editor_font_size as f32)
        .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
        * zoom;
    let col_width =
        (app.settings.content_width as f32).clamp(CONTENT_WIDTH_MIN, CONTENT_WIDTH_MAX) * zoom;
    let line_height_px = base_px * 1.72;

    if source.is_empty() {
        let placeholder = app.t("Start writing. Markdown is all you need.");
        return div()
            .id("live-pane")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&app.editor_ui.editor_scroll)
            .bg(pal.bg)
            .font_family(FONT_EDITOR)
            .child(
                div()
                    .w_full()
                    .flex()
                    .justify_center()
                    .pt(px(48.0 * zoom))
                    .pb(px(180.0 * zoom))
                    .px(px(24.0 * zoom))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(col_width))
                            .px(px(8.0))
                            .text_size(px(base_px))
                            .text_color(pal.fg_faint)
                            .child(placeholder),
                    ),
            )
            .into_any_element();
    }

    let (active_line, _) = app.active_tab().active_line_col();
    let strict_mode = app.settings.strict_mode;
    let focus_mode = app.settings.focus_mode;
    let is_rtl = resolve_text_direction(source, app.settings.text_direction) == TextDirection::Rtl;
    let allow_rich = app.active_tab().buffer.len_chars() <= LIVE_PREVIEW_MAX_CHARS;
    let find_matches = app.active_tab().find_matches.clone();
    let active_match = app.active_tab().active_match;
    let active_table = app.active_tab().active_table;

    let parse = crate::editor::view_cache::cached_view_parse(app);
    let lines: Vec<&str> = source.split('\n').collect();
    let line_ranges = &parse.line_ranges;
    let (focus_start, focus_end) = current_focus_block_lines(&lines, active_line);
    let tables: &[marksi_core::table_model::TableModel] =
        if allow_rich { &parse.tables } else { &[] };
    let footnotes = &parse.footnotes;
    let link_refs = &parse.link_refs;
    let hl = LiveHighlight::new(&find_matches, active_match, line_ranges, source.len(), pal);

    let mut blocks: Vec<AnyElement> = Vec::new();
    let mut i = 0usize;
    let mut mermaid_count = 0usize;
    let mut table_rendered = 0usize;
    let mut image_counter = 0usize;
    let mut ordered_run: Option<(usize, usize, usize)> = None;

    if let Some(fm) = extract_front_matter(source) {
        if active_line > fm.line_count {
            let card = render_front_matter_card(app, fm.entries, pal, cx);
            blocks.push(hl.wrap(card, false, 1, fm.line_count));
            i = fm.line_count;
        }
    }

    while i < lines.len() {
        let line_no = i + 1;
        let raw = lines[i].trim_end_matches('\r');
        let trimmed = raw.trim();
        let line_range = line_ranges.get(i).cloned().unwrap_or(0..0);
        let line_start = line_range.start;
        let line_end = line_range.end;
        let dimmed = focus_mode && (line_no < focus_start || line_no > focus_end);
        let (line_hit, line_active) =
            find_hit_flags(&find_matches, active_match, line_start, line_end);

        if parse_ordered_list_prefix(raw).is_none() {
            ordered_run = None;
        }

        // 1. GFM Table
        if table_rendered < LIVE_TABLE_MAX_COUNT {
            if let Some((t_idx, table)) = tables
                .iter()
                .enumerate()
                .find(|(_, t)| t.start_line == line_no)
            {
                let table_active = active_line >= table.start_line
                    && active_line <= table.end_line
                    && active_table != Some(t_idx);
                if !table_active {
                    table_rendered += 1;
                    let tbl = render_table_block(
                        app, t_idx, table, base_px, false, footnotes, link_refs, pal, cx,
                    );
                    blocks.push(hl.wrap(
                        tbl.into_any_element(),
                        dimmed,
                        table.start_line,
                        table.end_line,
                    ));
                    i = table.end_line;
                    continue;
                }
            }
        }

        // 2. Fenced Code Block or Mermaid Diagram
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
            let block_end_line = (end_i + 1).min(lines.len());
            if !(active_line >= line_no && active_line <= block_end_line) {
                let allow_mmd = allow_rich && mermaid_count < LIVE_MERMAID_MAX_DIAGRAMS;
                if is_mermaid_fence(info) && allow_mmd {
                    mermaid_count += 1;
                }
                let card = render_fenced_block(
                    app,
                    info,
                    body_lines.join("\n"),
                    line_no,
                    line_start,
                    false,
                    allow_mmd,
                    base_px,
                    pal,
                    cx,
                );
                blocks.push(hl.wrap(card, dimmed, line_no, block_end_line));
                i = (end_i + 1).min(lines.len());
                continue;
            }
        }

        // 3. Display Math Block `$$...$$`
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
                if !(active_line >= line_no && active_line <= end_i + 1)
                    && allow_rich
                    && !formula.trim().is_empty()
                {
                    let el = render_display_math_block(
                        app, &formula, line_no, line_start, false, pal, cx,
                    );
                    blocks.push(hl.wrap(el, dimmed, line_no, end_i + 1));
                    i = (end_i + 1).min(lines.len());
                    continue;
                }
            }
        }

        // 4. Footnote Definition Card
        if let Some(def) = footnotes
            .definitions
            .iter()
            .find(|d| d.start_line == line_no)
        {
            if !(active_line >= def.start_line && active_line <= def.end_line) {
                let card = render_live_footnote_def_card(def, line_start, base_px, pal, cx);
                blocks.push(hl.wrap(card, dimmed, def.start_line, def.end_line));
                i = def.end_line;
                continue;
            }
        }

        // 5. Standalone Image
        if trimmed.starts_with("![") && trimmed.contains("](") {
            if let Some((alt, src_raw, attrs)) = parse_standalone_image(trimmed) {
                let cur_idx = image_counter;
                image_counter += 1;
                if line_no != active_line {
                    let el = render_image_block(
                        app, alt, src_raw, attrs, cur_idx, line_no, line_start, false, pal, cx,
                    );
                    blocks.push(wrap_live_block(el, dimmed, line_hit, line_active, pal));
                    i += 1;
                    continue;
                }
            }
        }

        // 6. Setext Heading
        if !trimmed.is_empty() && i + 1 < lines.len() {
            if let Some(level) = parse_setext_underline(lines[i + 1]) {
                if active_line != line_no
                    && active_line != line_no + 1
                    && !trimmed.starts_with('>')
                    && !trimmed.starts_with('#')
                {
                    let el = render_live_heading(
                        app, trimmed, level, line_no, line_end, base_px, is_rtl, footnotes,
                        link_refs, pal, cx,
                    );
                    blocks.push(hl.wrap(el, dimmed, line_no, line_no + 1));
                    i += 2;
                    continue;
                }
            }
        }

        // 7. ATX Heading
        if let Some((level, _, title)) = parse_atx_heading(raw, strict_mode) {
            if line_no != active_line {
                let el = render_live_heading(
                    app, title, level, line_no, line_end, base_px, is_rtl, footnotes, link_refs,
                    pal, cx,
                );
                blocks.push(wrap_live_block(el, dimmed, line_hit, line_active, pal));
                i += 1;
                continue;
            }
        }

        // 8. Horizontal Rule
        if is_horizontal_rule(trimmed) && line_no != active_line {
            let rule = div()
                .id(("live-hr", line_no))
                .w_full()
                .h(px(base_px * 1.4))
                .flex()
                .items_center()
                .cursor_text()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_live_line(line_no, line_start);
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
                .child(div().w_full().h(px(1.0)).bg(pal.border))
                .into_any_element();
            blocks.push(wrap_live_block(rule, dimmed, line_hit, line_active, pal));
            i += 1;
            continue;
        }

        // 9. Task List Item
        if let Some((indent, checked, body)) = parse_task_item(raw) {
            if line_no != active_line {
                let row = render_live_task_row(
                    app,
                    indent,
                    checked,
                    body,
                    line_no,
                    line_end,
                    base_px,
                    line_height_px,
                    allow_rich,
                    footnotes,
                    link_refs,
                    pal,
                    cx,
                );
                blocks.push(wrap_live_block(row, dimmed, line_hit, line_active, pal));
                i += 1;
                continue;
            }
        }

        // 10. Unordered List Item
        if let Some((indent, body)) = parse_unordered_item(raw) {
            if line_no != active_line {
                let row = render_live_list_row(
                    app,
                    indent,
                    "•".to_string(),
                    false,
                    body,
                    line_no,
                    line_end,
                    base_px,
                    line_height_px,
                    allow_rich,
                    footnotes,
                    link_refs,
                    pal,
                    cx,
                );
                blocks.push(wrap_live_block(row, dimmed, line_hit, line_active, pal));
                i += 1;
                continue;
            }
        }

        // 11. Ordered List Item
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
            if line_no != active_line {
                let row = render_live_list_row(
                    app,
                    indent,
                    format!("{display_num}{delim}"),
                    true,
                    body,
                    line_no,
                    line_end,
                    base_px,
                    line_height_px,
                    allow_rich,
                    footnotes,
                    link_refs,
                    pal,
                    cx,
                );
                blocks.push(wrap_live_block(row, dimmed, line_hit, line_active, pal));
                i += 1;
                continue;
            }
        }

        // 12. Blockquote & GitHub Alerts
        if let Some((depth, inner)) = parse_blockquote_line(raw) {
            if line_no != active_line {
                let el = render_live_quote_or_alert(
                    app,
                    raw,
                    depth,
                    inner,
                    line_no,
                    line_start,
                    line_end,
                    base_px,
                    line_height_px,
                    allow_rich,
                    footnotes,
                    link_refs,
                    pal,
                    cx,
                );
                blocks.push(wrap_live_block(el, dimmed, line_hit, line_active, pal));
                i += 1;
                continue;
            }
        }

        // 13. Empty line spacer
        if trimmed.is_empty() {
            blocks.push(div().h(px(line_height_px * 0.65)).into_any_element());
            i += 1;
            continue;
        }

        // 14. Active line (raw source) or inactive prose paragraph
        let is_active = line_no == active_line;
        let has_hit = find_matches
            .iter()
            .any(|r| r.start < line_range.end && r.end > line_range.start);
        let is_active_hit = find_matches
            .get(active_match)
            .is_some_and(|r| r.start < line_range.end && r.end > line_range.start);
        let row = render_live_paragraph_row(
            app,
            raw,
            line_no,
            line_end,
            is_active,
            is_toc_line(trimmed),
            has_hit,
            is_active_hit,
            base_px,
            line_height_px,
            is_rtl,
            allow_rich,
            footnotes,
            link_refs,
            pal,
            cx,
        );

        blocks.push(wrap_live_block(row, dimmed, line_hit, line_active, pal));
        i += 1;
    }

    div()
        .id("live-pane")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&app.editor_ui.editor_scroll)
        .bg(pal.bg)
        .font_family(FONT_EDITOR)
        .child(
            div()
                .w_full()
                .flex()
                .justify_center()
                .pt(px(48.0 * zoom))
                .pb(px(180.0 * zoom))
                .px(px(24.0 * zoom))
                .child(
                    div()
                        .w_full()
                        .max_w(px(col_width))
                        .flex()
                        .flex_col()
                        .children(blocks),
                ),
        )
        .into_any_element()
}
