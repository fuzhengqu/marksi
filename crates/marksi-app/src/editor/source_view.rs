use gpui::{div, prelude::*, px, Context, IntoElement};
use marksi_core::document::Selection;

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

/// Renders Source Mode: crisp monospace Rope lines with line numbers,
/// heading/fence fold gutter, Focus Mode dimming, visible Find highlights,
/// and direct click-to-place-caret.
pub fn render_source_view(
    app: &StudioApp,
    tab_idx: usize,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = &app.tabs[tab_idx.min(app.tabs.len() - 1)];
    let source = tab.buffer.text();
    let (active_line, _) = tab.active_line_col();
    let focus_mode = app.settings.focus_mode;
    let show_line_numbers = app.settings.show_line_numbers_in_code;
    let zoom = app.settings.zoom_level;
    let font_px = (app.settings.editor_font_size as f32 * zoom).clamp(11.0, 28.0);
    let find_matches = &tab.find_matches;
    let active_match_range = find_matches.get(tab.active_match).cloned();

    let mut line_rows = Vec::new();
    let mut byte_cursor = 0usize;
    let mut in_fence = false;
    let mut fold_skip_until_level: Option<usize> = None;

    for (idx, raw_line) in source.split('\n').enumerate() {
        let line_no = idx + 1;
        let line_start = byte_cursor;
        let line_end = byte_cursor + raw_line.len();
        byte_cursor = (line_end + 1).min(source.len());

        let trimmed = raw_line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }
        let heading_level = if !in_fence {
            let h = trimmed.bytes().take_while(|&b| b == b'#').count();
            if (1..=6).contains(&h) && trimmed.as_bytes().get(h) == Some(&b' ') {
                Some(h)
            } else {
                None
            }
        } else {
            None
        };

        if let Some(skip_lvl) = fold_skip_until_level {
            if let Some(hl) = heading_level {
                if hl <= skip_lvl {
                    fold_skip_until_level = None;
                } else {
                    continue;
                }
            } else {
                continue;
            }
        }

        let is_folded = tab.folded_lines.contains(&line_no);
        if is_folded {
            if let Some(hl) = heading_level {
                fold_skip_until_level = Some(hl);
            }
        }

        let is_active = line_no == active_line;
        let has_find_hit = find_matches
            .iter()
            .any(|r| r.start < line_end && r.end > line_start);
        let is_active_hit = active_match_range
            .as_ref()
            .is_some_and(|r| r.start < line_end && r.end > line_start);

        let text_color = if focus_mode && !is_active {
            pal.fg_muted
        } else if heading_level.is_some() {
            pal.accent
        } else if in_fence || trimmed.starts_with("```") {
            pal.code_fg
        } else {
            pal.fg
        };

        let row_bg = if is_active_hit {
            pal.find_active
        } else if has_find_hit {
            pal.find_hit
        } else if is_active && !tab.buffer.main_selection().is_empty() {
            pal.selection
        } else if is_active {
            pal.accent_soft
        } else {
            pal.bg
        };

        let foldable = heading_level.is_some();
        let display_text = if raw_line.is_empty() {
            " ".to_string()
        } else if is_folded {
            format!("{raw_line}  ⋯")
        } else {
            raw_line.to_string()
        };

        line_rows.push(
            div()
                .id(("src-line", tab_idx * 100_000 + line_no))
                .w_full()
                .min_h(px(font_px * 1.65))
                .px(px(12.0))
                .bg(row_bg)
                .flex()
                .items_start()
                .gap(px(8.0))
                .cursor_text()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let idx = tab_idx.min(this.tabs.len() - 1);
                    let t = &mut this.tabs[idx];
                    t.buffer.set_selection(Selection::caret(line_end));
                    t.scroll_anchor_line = line_no;
                    cx.notify();
                }))
                .when(show_line_numbers, |row| {
                    row.child(
                        div()
                            .w(px(38.0))
                            .text_xs()
                            .text_color(if is_active { pal.accent } else { pal.fg_muted })
                            .child(format!("{line_no:>4}")),
                    )
                })
                .child(
                    div()
                        .id(("fold-btn", tab_idx * 100_000 + line_no))
                        .w(px(14.0))
                        .text_xs()
                        .text_color(pal.fg_muted)
                        .cursor_pointer()
                        .when(foldable, |f| {
                            f.on_click(cx.listener(move |this, _, _, cx| {
                                let idx = tab_idx.min(this.tabs.len() - 1);
                                let t = &mut this.tabs[idx];
                                if !t.folded_lines.remove(&line_no) {
                                    t.folded_lines.insert(line_no);
                                }
                                cx.notify();
                            }))
                            .child(if is_folded {
                                "▸"
                            } else {
                                "▾"
                            })
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(font_px * 0.92))
                        .text_color(text_color)
                        .child(display_text),
                ),
        );
    }

    div()
        .id(("source-pane", tab_idx))
        .size_full()
        .py(px(16.0))
        .bg(pal.bg)
        .flex()
        .flex_col()
        .children(line_rows)
}
