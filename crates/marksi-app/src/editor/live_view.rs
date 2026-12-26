use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, IntoElement};
use marksi_core::document::Selection;
use marksi_core::knowledge::extract_wikilinks;
use marksi_core::strict_markdown::extract_front_matter;
use marksi_core::table_model::parse_tables;

use crate::app_state::StudioApp;
use crate::editor::live_blocks::{
    render_display_math_block, render_fenced_block, render_front_matter_card,
    render_local_image_block,
};
use crate::editor::table_editor::render_visual_table;
use crate::theme::StudioPalette;

/// Renders Live Preview (interactive active-block editing + rich inactive blocks)
/// or Reading Mode (distraction-free book typography) with preserved scroll anchor.
pub fn render_live_or_reading(
    app: &mut StudioApp,
    tab_idx: usize,
    reading_only: bool,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = app.tabs[tab_idx.min(app.tabs.len() - 1)].clone();
    let source = tab.buffer.text();
    let (active_line, _) = tab.active_line_col();
    let zoom = app.settings.zoom_level;
    let base_px = (app.settings.editor_font_size as f32 * zoom).clamp(12.0, 28.0);
    let tables = parse_tables(&source);

    let mut blocks: Vec<AnyElement> = Vec::new();
    let mut skip_until_line = 0usize;

    // Collapsible YAML Front-Matter property card
    if let Some(fm) = extract_front_matter(&source) {
        let fm_lines = source[..fm.block_len].matches('\n').count();
        skip_until_line = fm_lines;
        if !fm.entries.is_empty() {
            blocks.push(render_front_matter_card(fm.entries, pal));
        }
    }

    let lines: Vec<&str> = source.split('\n').collect();
    let mut line_starts = Vec::with_capacity(lines.len());
    let mut cursor = 0usize;
    for l in &lines {
        line_starts.push(cursor);
        cursor += l.len() + 1;
    }

    let mut i = skip_until_line;
    while i < lines.len() {
        let line_no = i + 1;

        // 1. Visual Editable GFM Table (or clean Reading table)
        if let Some((t_idx, table)) = tables
            .iter()
            .enumerate()
            .find(|(_, t)| t.start_line == line_no)
        {
            blocks.push(render_visual_table(app, t_idx, table, pal, cx).into_any_element());
            i = table.end_line;
            continue;
        }

        let raw = lines[i];
        let trimmed = raw.trim();

        // 2. Fenced Code Block or Mermaid Diagram (with live preview card)
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let fence_char = if trimmed.starts_with("```") {
                "```"
            } else {
                "~~~"
            };
            let lang = trimmed[3..].trim().to_ascii_lowercase();
            let start_line = line_no;
            let mut end_i = i + 1;
            let mut code_lines = Vec::new();
            while end_i < lines.len() && !lines[end_i].trim().starts_with(fence_char) {
                code_lines.push(lines[end_i]);
                end_i += 1;
            }
            let code_body = code_lines.join("\n");
            let is_active_block =
                !reading_only && active_line >= start_line && active_line <= end_i + 1;
            blocks.push(render_fenced_block(
                app,
                &lang,
                code_body,
                start_line,
                is_active_block,
                base_px,
                pal,
                cx,
            ));
            i = (end_i + 1).min(lines.len());
            continue;
        }

        // 3. Display Math Block (`$$...$$`, single-line or multi-line)
        if trimmed.starts_with("$$") {
            let start_line = line_no;
            let (formula, end_i) = if trimmed.len() > 4 && trimmed.ends_with("$$") {
                (trimmed[2..trimmed.len() - 2].trim().to_string(), i)
            } else {
                let mut e = i + 1;
                let mut f_lines = Vec::new();
                while e < lines.len() && !lines[e].trim().starts_with("$$") {
                    f_lines.push(lines[e]);
                    e += 1;
                }
                (f_lines.join("\n"), e)
            };
            let is_active = !reading_only && active_line >= start_line && active_line <= end_i + 1;
            blocks.push(render_display_math_block(app, &formula, is_active, pal));
            i = (end_i + 1).min(lines.len());
            continue;
        }

        // 4. Local/Safe Image line `![alt](path)`
        if trimmed.starts_with("![") && trimmed.contains("](") {
            if let Some(el) = render_local_image_block(app, trimmed, line_no, pal, cx) {
                blocks.push(el);
                i += 1;
                continue;
            }
        }

        // 5. Headings H1–H6 (zero-jump active-line raw syntax reveal vs rich heading)
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ') {
            let is_active = !reading_only && line_no == active_line;
            let text = if is_active {
                raw.to_string()
            } else {
                trimmed[hashes + 1..].trim().to_string()
            };
            let h_size = match hashes {
                1 => base_px * 1.9,
                2 => base_px * 1.48,
                3 => base_px * 1.24,
                _ => base_px * 1.08,
            };
            let line_end = line_starts[i] + raw.len();
            let mut h = div()
                .id(("live-h", line_no))
                .mt(px(if hashes == 1 { 10.0 } else { 18.0 }))
                .mb(px(6.0))
                .text_size(px(h_size))
                .font_weight(FontWeight::BOLD)
                .text_color(if is_active { pal.accent } else { pal.fg })
                .cursor_text()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let idx = tab_idx.min(this.tabs.len() - 1);
                    let t = &mut this.tabs[idx];
                    t.buffer.set_selection(Selection::caret(line_end));
                    t.scroll_anchor_line = line_no;
                    cx.notify();
                }))
                .child(text);
            if hashes == 1 {
                h = h.pb(px(6.0)).border_b_1().border_color(pal.border);
            }
            blocks.push(h.into_any_element());
            i += 1;
            continue;
        }

        // 6. Interactive Task Checkbox (`- [ ] ` / `- [x] `)
        if let Some((checked, rest)) = parse_task_line(trimmed) {
            blocks.push(
                div()
                    .id(("live-task", line_no))
                    .py(px(3.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id(("task-box", line_no))
                            .w(px(16.0))
                            .h(px(16.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .border_1()
                            .border_color(if checked { pal.accent } else { pal.border })
                            .bg(if checked { pal.accent } else { pal.bg_elevated })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(pal.bg_elevated)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.settings.read_only_mode {
                                    let idx = tab_idx.min(this.tabs.len() - 1);
                                    this.tabs[idx].toggle_task_on_line(line_no);
                                    cx.notify();
                                }
                            }))
                            .child(if checked { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .text_size(px(base_px))
                            .text_color(if checked { pal.fg_muted } else { pal.fg })
                            .child(rest.to_string()),
                    )
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 7. Blockquote & GitHub Alerts (`> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`, `> [!CAUTION]`)
        if let Some(q) = trimmed.strip_prefix('>') {
            let inner = q.trim();
            let accent = if inner.starts_with("[!NOTE]") {
                pal.alert_note
            } else if inner.starts_with("[!TIP]") {
                pal.alert_tip
            } else if inner.starts_with("[!WARNING]") {
                pal.alert_warning
            } else if inner.starts_with("[!CAUTION]") {
                pal.alert_caution
            } else {
                pal.accent
            };
            blocks.push(
                div()
                    .my(px(4.0))
                    .pl(px(12.0))
                    .py(px(4.0))
                    .border_l_3()
                    .border_color(accent)
                    .bg(pal.bg_elevated)
                    .rounded_r(px(6.0))
                    .text_size(px(base_px * 0.96))
                    .text_color(pal.fg_muted)
                    .child(inner.to_string())
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 8. Horizontal Rule
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(
                div()
                    .my(px(14.0))
                    .w_full()
                    .h(px(1.0))
                    .bg(pal.border)
                    .into_any_element(),
            );
            i += 1;
            continue;
        }

        // 9. Empty line spacer
        if trimmed.is_empty() {
            blocks.push(div().h(px(10.0)).into_any_element());
            i += 1;
            continue;
        }

        // 10. Rich paragraph line with clickable `[[WikiLinks]]` pills & Find highlight
        let is_active = !reading_only && line_no == active_line;
        let line_start = line_starts[i];
        let line_end = line_start + raw.len();
        let has_hit = tab
            .find_matches
            .iter()
            .any(|r| r.start < line_end && r.end > line_start);
        let wikilinks = extract_wikilinks(raw);

        let mut para = div()
            .id(("live-p", line_no))
            .py(px(3.0))
            .px(px(4.0))
            .rounded(px(4.0))
            .bg(if has_hit {
                pal.find_hit
            } else if is_active {
                pal.accent_soft
            } else {
                pal.bg
            })
            .cursor_text()
            .on_click(cx.listener(move |this, _, _, cx| {
                let idx = tab_idx.min(this.tabs.len() - 1);
                let t = &mut this.tabs[idx];
                t.buffer.set_selection(Selection::caret(line_end));
                t.scroll_anchor_line = line_no;
                cx.notify();
            }))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .child(
                div()
                    .text_size(px(base_px))
                    .text_color(if app.settings.focus_mode && !is_active && !reading_only {
                        pal.fg_muted
                    } else {
                        pal.fg
                    })
                    .child(raw.to_string()),
            );

        for (w_idx, wl) in wikilinks.into_iter().enumerate() {
            let target = wl.target.clone();
            let heading = wl.heading.clone();
            let label = wl.alias.unwrap_or_else(|| wl.target.clone());
            para = para.child(
                div()
                    .id(("wikilink-pill", line_no * 100 + w_idx))
                    .px(px(7.0))
                    .py(px(1.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .bg(pal.accent_soft)
                    .text_xs()
                    .text_color(pal.accent)
                    .hover(|s| s.bg(pal.accent).text_color(pal.bg_elevated))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = this.open_wikilink(&target, heading.as_deref());
                        cx.notify();
                    }))
                    .child(format!("↗ {label}")),
            );
        }

        blocks.push(para.into_any_element());
        i += 1;
    }

    div()
        .id(("live-pane", tab_idx))
        .size_full()
        .bg(pal.bg)
        .flex()
        .justify_center()
        .px(px(28.0))
        .py(px(24.0))
        .child(
            div()
                .w_full()
                .max_w(px(820.0))
                .flex()
                .flex_col()
                .children(blocks),
        )
}

fn parse_task_line(trimmed: &str) -> Option<(bool, &str)> {
    if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
        return Some((false, rest));
    }
    if let Some(rest) = trimmed
        .strip_prefix("- [x] ")
        .or_else(|| trimmed.strip_prefix("- [X] "))
    {
        return Some((true, rest));
    }
    None
}
