use std::collections::HashSet;
use std::path::Path;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::app_state::StudioApp;
use crate::dialogs::state::DialogInputField;
use crate::tab_state::ToastTone;
use crate::theme::{StudioPalette, FONT_MONO, RADIUS_SM};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickOpenItem {
    pub path: String,
    pub name: String,
    pub relative_path: Option<String>,
    pub recent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedQuickOpenItem {
    pub item: QuickOpenItem,
    pub score: i32,
}

/// Exact 1:1 port of `fuzzyScore` in `main:src/lib/quickOpen.ts`.
pub fn fuzzy_score(query: &str, target: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }

    if let Some(byte_pos) = target.find(query) {
        let char_pos = target[..byte_pos].chars().count() as i32;
        let query_len = query.chars().count() as i32;
        let target_len = target.chars().count() as i32;
        let start_bonus = if target.starts_with(query) {
            80
        } else {
            (50 - char_pos).max(0)
        };
        let tight_bonus = (60 - (target_len - query_len)).max(0);
        return Some(1_000 + start_bonus + tight_bonus);
    }

    let q_chars: Vec<char> = query.chars().collect();
    let t_chars: Vec<char> = target.chars().collect();
    let mut query_index = 0usize;
    let mut score = 0i32;
    let mut streak = 0i32;

    for (target_index, &ch) in t_chars.iter().enumerate() {
        if ch != q_chars[query_index] {
            streak = 0;
            continue;
        }
        let boundary = if target_index == 0 {
            false
        } else {
            let prev = t_chars[target_index - 1];
            matches!(prev, '\\' | '/' | '_' | '.' | '-') || prev.is_whitespace()
        };
        score += 10 + streak * 3 + if boundary { 24 } else { 0 };
        streak += 1;
        query_index += 1;
        if query_index == q_chars.len() {
            let penalty = (t_chars.len() as i32 - q_chars.len() as i32).max(0);
            return Some(score - penalty);
        }
    }

    None
}

/// Exact 1:1 port of `rankQuickOpen` in `main:src/lib/quickOpen.ts`.
pub fn rank_quick_open(
    items: &[QuickOpenItem],
    query: &str,
    limit: usize,
) -> Vec<RankedQuickOpenItem> {
    let normalized = query.trim().to_lowercase();
    let mut ranked = Vec::new();

    for item in items {
        let name = item.name.to_lowercase();
        let rel = item
            .relative_path
            .as_deref()
            .unwrap_or(&item.path)
            .to_lowercase();
        let name_score = fuzzy_score(&normalized, &name);
        let path_score = fuzzy_score(&normalized, &rel);
        if name_score.is_none() && path_score.is_none() {
            continue;
        }
        let score = name_score.unwrap_or(0) * 2
            + path_score.unwrap_or(0)
            + if item.recent { 18 } else { 0 };
        ranked.push(RankedQuickOpenItem {
            item: item.clone(),
            score,
        });
    }

    ranked.sort_by(|left, right| {
        right.score.cmp(&left.score).then_with(|| {
            let l = left
                .item
                .relative_path
                .as_deref()
                .unwrap_or(&left.item.name)
                .to_lowercase();
            let r = right
                .item
                .relative_path
                .as_deref()
                .unwrap_or(&right.item.name)
                .to_lowercase();
            l.cmp(&r)
        })
    });

    ranked.truncate(limit);
    ranked
}

/// Collects recent files + deduplicated workspace files matching `QuickOpen.tsx`.
pub fn collect_quick_open_items(app: &StudioApp) -> Vec<QuickOpenItem> {
    let mut items = Vec::new();
    let mut known = HashSet::new();

    for recent in &app.settings.recent {
        let key = recent.path.replace('\\', "/").to_lowercase();
        if known.insert(key) {
            items.push(QuickOpenItem {
                path: recent.path.clone(),
                name: recent.name.clone(),
                relative_path: None,
                recent: true,
            });
        }
    }

    for entry in &app.workspace_files {
        let key = entry.path.replace('\\', "/").to_lowercase();
        if known.insert(key) {
            items.push(QuickOpenItem {
                path: entry.path.clone(),
                name: entry.name.clone(),
                relative_path: Some(entry.relative_path.clone()),
                recent: false,
            });
        }
    }

    items
}

pub fn quick_open_results(app: &StudioApp) -> Vec<RankedQuickOpenItem> {
    let items = collect_quick_open_items(app);
    rank_quick_open(&items, &app.dialogs.quick_open.query, 60)
}

pub fn choose_quick_open_index(app: &mut StudioApp, index: usize, cx: &mut Context<StudioApp>) {
    let results = quick_open_results(app);
    let Some(entry) = results.get(index) else {
        return;
    };
    let path = entry.item.path.clone();
    app.dialogs.close_all();
    if let Err(err) = app.open_file_path(Path::new(&path)) {
        app.show_toast(err, ToastTone::Error, cx);
    }
    cx.notify();
}

/// 1:1 port of `main:src/components/QuickOpen.tsx` + `.quick-open` CSS.
pub fn render_quick_open(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let all_items = collect_quick_open_items(app);
    let has_any_files = !all_items.is_empty();
    let results = rank_quick_open(&all_items, &app.dialogs.quick_open.query, 60);
    let active_idx = app
        .dialogs
        .quick_open
        .active_index
        .min(results.len().saturating_sub(1));
    let query = app.dialogs.quick_open.query.clone();
    let focused = app.dialogs.active_input == Some(DialogInputField::QuickOpenSearch);
    let count_str = results.len().to_string();
    let hover_bg = pal.hover;

    div()
        .id("quick-open-dialog")
        .w(px(660.0))
        .max_h(px(620.0))
        .overflow_hidden()
        .rounded(px(13.0))
        .border_1()
        .border_color(pal.border)
        .bg(pal.bg_elevated)
        .shadow_lg()
        .flex()
        .flex_col()
        // Search bar (`.quick-open-search`)
        .child(
            div()
                .id("quick-open-search-row")
                .flex()
                .items_center()
                .gap(px(10.0))
                .min_h(px(52.0))
                .px(px(16.0))
                .border_b_1()
                .border_color(pal.border)
                .cursor_text()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dialogs.active_input = Some(DialogInputField::QuickOpenSearch);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(15.0))
                        .text_color(pal.fg_faint)
                        .child("⌕"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(14.0))
                        .text_color(if query.is_empty() && !focused {
                            pal.fg_faint
                        } else {
                            pal.fg
                        })
                        .truncate()
                        .child(if query.is_empty() {
                            if focused {
                                format!("▏{}", app.t("Search files by name or path…"))
                            } else {
                                app.t("Search files by name or path…")
                            }
                        } else if focused {
                            format!("{query}▏")
                        } else {
                            query
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .min_w(px(22.0))
                        .h(px(19.0))
                        .px(px(6.0))
                        .rounded_full()
                        .bg(pal.hover)
                        .text_size(px(10.0))
                        .text_color(pal.fg_muted)
                        .child(count_str),
                ),
        )
        // Results list (`.quick-open-results`)
        .child(
            div()
                .id("quick-open-results")
                .flex_1()
                .min_h(px(90.0))
                .max_h(px(460.0))
                .overflow_y_scroll()
                .track_scroll(&app.dialogs.quick_open.scroll)
                .p(px(6.0))
                .flex()
                .flex_col()
                .when(results.is_empty(), |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(9.0))
                            .px(px(20.0))
                            .py(px(46.0))
                            .text_color(pal.fg_faint)
                            .child(div().text_size(px(20.0)).child("📄"))
                            .child(div().text_size(px(11.5)).child(if !has_any_files {
                                app.t("Open a folder to search your workspace.")
                            } else {
                                app.t("No matching files.")
                            })),
                    )
                })
                .children(results.into_iter().enumerate().map(|(idx, ranked)| {
                    let is_active = idx == active_idx;
                    let item = ranked.item;
                    let rel_or_path = item
                        .relative_path
                        .clone()
                        .unwrap_or_else(|| item.path.clone());
                    let recent_label = app.t("recent").to_uppercase();

                    div()
                        .id(("quick-open-item", idx))
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .w_full()
                        .min_h(px(47.0))
                        .px(px(9.0))
                        .py(px(6.0))
                        .rounded(px(8.0))
                        .cursor_pointer()
                        .bg(if is_active {
                            pal.hover
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            choose_quick_open_index(this, idx, cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(RADIUS_SM))
                                .bg(if is_active {
                                    pal.accent_soft
                                } else {
                                    pal.sidebar_bg
                                })
                                .text_size(px(13.0))
                                .text_color(if is_active { pal.accent } else { pal.fg_faint })
                                .child("📄"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(pal.fg)
                                        .truncate()
                                        .child(item.name),
                                )
                                .child(
                                    div()
                                        .font_family(FONT_MONO)
                                        .text_size(px(9.5))
                                        .text_color(pal.fg_faint)
                                        .truncate()
                                        .child(rel_or_path),
                                ),
                        )
                        .when(item.recent, |row| {
                            row.child(
                                div()
                                    .flex_none()
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded_full()
                                    .bg(pal.accent_soft)
                                    .text_size(px(8.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(pal.accent)
                                    .child(recent_label),
                            )
                        })
                })),
        )
        // Footer (`.quick-open-footer`)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(15.0))
                .min_h(px(36.0))
                .px(px(14.0))
                .border_t_1()
                .border_color(pal.border)
                .text_size(px(9.5))
                .text_color(pal.fg_faint)
                .child(format!("↑ ↓ {}", app.t("navigate")))
                .child(format!("Enter {}", app.t("open")))
                .child(format!("↵ Esc {}", app.t("close"))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_direct_and_fuzzy_matches_like_main() {
        let items = vec![
            QuickOpenItem {
                path: "/ws/notes/architecture.md".into(),
                name: "architecture.md".into(),
                relative_path: Some("notes/architecture.md".into()),
                recent: false,
            },
            QuickOpenItem {
                path: "/ws/README.md".into(),
                name: "README.md".into(),
                relative_path: Some("README.md".into()),
                recent: true,
            },
        ];
        let empty = rank_quick_open(&items, "", 60);
        assert_eq!(empty[0].item.name, "README.md");

        let hit = rank_quick_open(&items, "arch", 60);
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].item.name, "architecture.md");

        let subseq = rank_quick_open(&items, "narch", 60);
        assert_eq!(subseq.len(), 1);
    }
}
