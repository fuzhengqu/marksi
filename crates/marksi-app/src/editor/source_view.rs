use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, Hsla, IntoElement};
use marksi_core::markdown::{resolve_text_direction, TextDirection};

use crate::app_state::StudioApp;
use crate::editor::markdown_parse::{
    current_focus_block_lines, is_closing_fence, parse_atx_heading, parse_blockquote_line,
    parse_opening_fence, parse_ordered_list_prefix, parse_task_item, parse_unordered_item,
};
use crate::editor::syntax::render_highlighted_code_line;
use crate::theme::{
    StudioPalette, CONTENT_WIDTH_MAX, CONTENT_WIDTH_MIN, EDITOR_FONT_SIZE_MAX,
    EDITOR_FONT_SIZE_MIN, FONT_EDITOR, FONT_MONO,
};

/// Renders Source Mode 1:1 with `main:assets/readme/{zh,en}/source.webp` and
/// `main:src/editor/theme.ts`:
/// - Clean centered prose-width column (`content_width`, default 860px)
/// - NO IDE line-number gutter (`.editor-host .cm-gutters { display: none; }`)
/// - Muted (`--fg-faint`) heading markers `#`, `##` + bold sized heading text
/// - Accent (`--accent`) task & list syntax `- [x] **Title**: ...`
/// - Fenced code blocks in monospace with exact `tokens.css` syntax colors
/// - Focus mode dimming (`opacity: 0.28`) outside the active blank-line block
/// - Search match highlights (`--search-match` / `--search-match-selected`)
/// - Empty document placeholder `"Start writing. Markdown is all you need."`
pub fn render_source_view(
    app: &mut StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let source_rc = app.cached_source();
    let source: &str = &source_rc;
    let parse = crate::editor::view_cache::cached_view_parse(app);
    let tab = app.active_tab();
    let (active_line, _) = tab.active_line_col();
    let zoom = app.settings.zoom_level;
    let base_px = (app.settings.editor_font_size as f32)
        .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
        * zoom;
    let col_width =
        (app.settings.content_width as f32).clamp(CONTENT_WIDTH_MIN, CONTENT_WIDTH_MAX) * zoom;
    let line_height_px = base_px * 1.72;
    let focus_mode = app.settings.focus_mode;
    let strict_mode = app.settings.strict_mode;
    let is_rtl = resolve_text_direction(source, app.settings.text_direction) == TextDirection::Rtl;
    let find_matches = &tab.find_matches;
    let active_match_range = find_matches.get(tab.active_match).cloned();

    if source.is_empty() {
        let placeholder = app.t("Start writing. Markdown is all you need.");
        return div()
            .id("source-pane")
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
            );
    }

    let lines: Vec<&str> = source.split('\n').collect();
    let line_ranges = &parse.line_ranges;
    let (focus_start, focus_end) = current_focus_block_lines(&lines, active_line);

    let mut line_rows: Vec<AnyElement> = Vec::with_capacity(lines.len());
    let mut active_fence: Option<(char, usize, String)> = None;

    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let line_clean = raw_line.trim_end_matches('\r');
        let line_range = line_ranges.get(idx).cloned().unwrap_or(0..0);
        let line_end = line_range.end;

        let dimmed = focus_mode && (line_no < focus_start || line_no > focus_end);
        let has_find_hit = find_matches
            .iter()
            .any(|r| r.start < line_range.end && r.end > line_range.start);
        let is_active_hit = active_match_range
            .as_ref()
            .is_some_and(|r| r.start < line_range.end && r.end > line_range.start);

        let row_bg = if is_active_hit {
            pal.search_match_selected
        } else if has_find_hit {
            pal.search_match
        } else {
            pal.bg
        };

        // Check fence transitions
        let mut is_fence_delim = false;
        let mut fence_lang_for_line: Option<String> = None;
        if let Some((ch, min_len, ref lang)) = active_fence.clone() {
            if is_closing_fence(line_clean, ch, min_len) {
                is_fence_delim = true;
                active_fence = None;
            } else {
                fence_lang_for_line = Some(lang.clone());
            }
        } else if let Some((ch, count)) = parse_opening_fence(line_clean) {
            is_fence_delim = true;
            let trimmed = line_clean.trim_start_matches(' ');
            let info = trimmed[count..].trim();
            let lang = info.split_whitespace().next().unwrap_or("").to_string();
            active_fence = Some((ch, count, lang));
        }

        let content_el: AnyElement = if is_fence_delim {
            render_fence_delimiter_line(line_clean, base_px, pal)
        } else if let Some(lang) = fence_lang_for_line {
            render_highlighted_code_line(line_clean, &lang, base_px * 0.9, false, pal)
        } else if let Some((level, marker_len, _)) = parse_atx_heading(line_clean, strict_mode) {
            render_source_heading(line_clean, level, marker_len, base_px, pal)
        } else if parse_task_item(line_clean).is_some()
            || parse_unordered_item(line_clean).is_some()
            || parse_ordered_list_prefix(line_clean).is_some()
        {
            render_source_list_line(line_clean, base_px, pal)
        } else if parse_blockquote_line(line_clean).is_some() {
            div()
                .w_full()
                .min_h(px(line_height_px))
                .text_size(px(base_px))
                .italic()
                .text_color(pal.fg_muted)
                .child(line_clean.to_string())
                .into_any_element()
        } else if line_clean.is_empty() {
            div().h(px(line_height_px)).child(" ").into_any_element()
        } else {
            render_source_prose_line(line_clean, base_px, line_height_px, pal)
        };

        let mut row = div()
            .id(("src-line", line_no))
            .w_full()
            .min_h(px(line_height_px))
            .px(px(8.0))
            .bg(row_bg)
            .when(is_rtl, |d| d.flex().justify_end())
            .when(dimmed, |d| d.opacity(0.28))
            .cursor_text()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.activate_live_line(line_no, line_end);
                this.editor_ui.find_focus = crate::editor::state::FindFocusField::None;
                this.editor_focus.focus(window, cx);
                cx.notify();
            }))
            .child(content_el);

        if app.settings.read_only_mode {
            row = row.cursor_default();
        }
        line_rows.push(row.into_any_element());
    }

    div()
        .id("source-pane")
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
                        .children(line_rows),
                ),
        )
}

fn render_fence_delimiter_line(line: &str, base_px: f32, pal: &StudioPalette) -> AnyElement {
    let trimmed = line.trim_start_matches(' ');
    let lead = &line[..line.len() - trimmed.len()];
    let fence_ch = trimmed.chars().next().unwrap_or('`');
    let fence_count = trimmed.chars().take_while(|&c| c == fence_ch).count();
    let ticks = &trimmed[..fence_count];
    let info = &trimmed[fence_count..];

    div()
        .w_full()
        .min_h(px(base_px * 1.65))
        .flex()
        .items_center()
        .font_family(FONT_MONO)
        .text_size(px(base_px * 0.9))
        .when(!lead.is_empty(), |d| d.child(lead.to_string()))
        .child(div().text_color(pal.fg_faint).child(ticks.to_string()))
        .when(!info.is_empty(), |d| {
            d.child(div().text_color(pal.fg).child(info.to_string()))
        })
        .into_any_element()
}

fn render_source_heading(
    line: &str,
    level: usize,
    marker_len: usize,
    base_px: f32,
    pal: &StudioPalette,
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
    let split = marker_len.min(line.len());
    let marker = line[..split].to_string();
    let body = line[split..].to_string();
    let body_color = if level == 6 { pal.fg_muted } else { pal.fg };

    div()
        .w_full()
        .pt(px(if level == 1 { 4.0 } else { 8.0 }))
        .pb(px(4.0))
        .flex()
        .flex_wrap()
        .items_baseline()
        .text_size(px(h_px))
        .font_weight(FontWeight::BOLD)
        .child(div().text_color(pal.fg_faint).child(marker))
        .child(div().text_color(body_color).child(body))
        .into_any_element()
}

/// Source view list & task items (`- [x] **源码**: ...` rendered in accent
/// matching `assets/readme/{zh,en}/source.webp` where `tags.list` is `--accent`).
fn render_source_list_line(line: &str, base_px: f32, pal: &StudioPalette) -> AnyElement {
    let spans = tokenize_source_inline(line, pal.accent, pal);
    div()
        .w_full()
        .min_h(px(base_px * 1.72))
        .flex()
        .flex_wrap()
        .items_baseline()
        .text_size(px(base_px))
        .children(spans)
        .into_any_element()
}

fn render_source_prose_line(
    line: &str,
    base_px: f32,
    line_height_px: f32,
    pal: &StudioPalette,
) -> AnyElement {
    let spans = tokenize_source_inline(line, pal.fg, pal);
    div()
        .w_full()
        .min_h(px(line_height_px))
        .flex()
        .flex_wrap()
        .items_baseline()
        .text_size(px(base_px))
        .children(spans)
        .into_any_element()
}

/// Highlights Markdown source punctuation while keeping every raw character
/// intact (bold `**...**`, inline code `` `...` ``, muted `[...](url)` URLs,
/// muted `**` markers, strikethrough `~~...~~`).
fn tokenize_source_inline(line: &str, default_color: Hsla, pal: &StudioPalette) -> Vec<AnyElement> {
    let mut out = Vec::new();
    let mut plain = String::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;

    let flush = |buf: &mut String, out: &mut Vec<AnyElement>| {
        if !buf.is_empty() {
            out.push(
                div()
                    .text_color(default_color)
                    .child(std::mem::take(buf))
                    .into_any_element(),
            );
        }
    };

    while i < bytes.len() {
        // Bold `**...**`
        if line[i..].starts_with("**") {
            if let Some(rel_end) = line[i + 2..].find("**") {
                if rel_end > 0 {
                    flush(&mut plain, &mut out);
                    out.push(
                        div()
                            .text_color(pal.fg_faint)
                            .child("**")
                            .into_any_element(),
                    );
                    out.push(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(default_color)
                            .child(line[i + 2..i + 2 + rel_end].to_string())
                            .into_any_element(),
                    );
                    out.push(
                        div()
                            .text_color(pal.fg_faint)
                            .child("**")
                            .into_any_element(),
                    );
                    i += 4 + rel_end;
                    continue;
                }
            }
        }
        // Inline code `` `...` ``
        if bytes[i] == b'`' {
            if let Some(rel_end) = line[i + 1..].find('`') {
                if rel_end > 0 {
                    flush(&mut plain, &mut out);
                    out.push(
                        div()
                            .font_family(FONT_MONO)
                            .text_color(pal.syntax_code)
                            .child(line[i..=i + 1 + rel_end].to_string())
                            .into_any_element(),
                    );
                    i += 2 + rel_end;
                    continue;
                }
            }
        }
        // Strikethrough `~~...~~`
        if line[i..].starts_with("~~") {
            if let Some(rel_end) = line[i + 2..].find("~~") {
                if rel_end > 0 {
                    flush(&mut plain, &mut out);
                    out.push(
                        div()
                            .line_through()
                            .text_color(pal.fg_muted)
                            .child(line[i..i + 4 + rel_end].to_string())
                            .into_any_element(),
                    );
                    i += 4 + rel_end;
                    continue;
                }
            }
        }
        // Task marker `[x]` / `[ ]` rendered in muted punctuation
        if (line[i..].starts_with("[ ]")
            || line[i..].starts_with("[x]")
            || line[i..].starts_with("[X]"))
            && i >= 2
            && line[..i].trim_end().ends_with(['-', '*', '+'])
        {
            flush(&mut plain, &mut out);
            out.push(
                div()
                    .text_color(pal.fg_muted)
                    .child(line[i..i + 3].to_string())
                    .into_any_element(),
            );
            i += 3;
            continue;
        }
        let ch = line[i..].chars().next().unwrap();
        plain.push(ch);
        i += ch.len_utf8();
    }

    flush(&mut plain, &mut out);
    out
}
