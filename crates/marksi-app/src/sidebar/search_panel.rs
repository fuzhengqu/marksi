use std::path::PathBuf;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

pub fn render_search_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = app.active_tab();
    let doc_hits = tab.find_matches.len();
    let doc_idx = if doc_hits > 0 {
        tab.active_match + 1
    } else {
        0
    };
    let ws_hits = app.workspace_search_hits.clone();

    div()
        .id("search-panel")
        .size_full()
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        // In-Document Find & Replace summary card
        .child(
            div()
                .p(px(8.0))
                .rounded(px(7.0))
                .bg(pal.bg_elevated)
                .border_1()
                .border_color(pal.border)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.fg)
                                .child(app.t("Find in Document")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.accent)
                                .child(format!("{doc_idx}/{doc_hits}")),
                        ),
                )
                .child(
                    div()
                        .px(px(7.0))
                        .py(px(4.0))
                        .rounded(px(5.0))
                        .bg(pal.bg)
                        .border_1()
                        .border_color(pal.border)
                        .text_xs()
                        .text_color(if tab.find_query.is_empty() {
                            pal.fg_muted
                        } else {
                            pal.fg
                        })
                        .child(if tab.find_query.is_empty() {
                            app.t("Use Ctrl+F to search current note")
                        } else {
                            tab.find_query.clone()
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(small_btn(
                            "find-case-toggle",
                            "Aa",
                            tab.find_case,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                let t = this.active_tab_mut();
                                t.find_case = !t.find_case;
                                t.recompute_find_matches();
                                cx.notify();
                            }),
                        ))
                        .child(small_btn(
                            "find-regex-toggle",
                            ".*",
                            tab.find_regex,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                let t = this.active_tab_mut();
                                t.find_regex = !t.find_regex;
                                t.recompute_find_matches();
                                cx.notify();
                            }),
                        ))
                        .child(small_btn(
                            "find-prev-btn",
                            "↑",
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.active_tab_mut().jump_find_match(false);
                                cx.notify();
                            }),
                        ))
                        .child(small_btn(
                            "find-next-btn",
                            "↓",
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.active_tab_mut().jump_find_match(true);
                                cx.notify();
                            }),
                        )),
                ),
        )
        // Workspace Full-Text Search
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(app.t("Workspace Search")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(small_btn(
                            "ws-case-toggle",
                            "Aa",
                            app.workspace_search_case,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.workspace_search_case = !this.workspace_search_case;
                                this.run_workspace_search();
                                cx.notify();
                            }),
                        ))
                        .child(small_btn(
                            "ws-search-run",
                            "⌕",
                            false,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.run_workspace_search();
                                cx.notify();
                            }),
                        ))
                        .child(div().text_xs().text_color(pal.fg_muted).child(format!(
                            "{} ({} hits)",
                            if app.workspace_search_query.is_empty() {
                                "*"
                            } else {
                                app.workspace_search_query.as_str()
                            },
                            ws_hits.len()
                        ))),
                ),
        )
        .when(tab.replace_open, |el| {
            el.child(
                div()
                    .px(px(7.0))
                    .py(px(4.0))
                    .rounded(px(5.0))
                    .bg(pal.bg)
                    .border_1()
                    .border_color(pal.border)
                    .text_xs()
                    .text_color(pal.fg_muted)
                    .child(format!("Replace → {}", tab.replace_query)),
            )
        })
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .overflow_hidden()
                .when(ws_hits.is_empty(), |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(pal.fg_muted)
                            .child(app.t("No workspace search results yet.")),
                    )
                })
                .children(ws_hits.into_iter().take(60).enumerate().map(|(i, hit)| {
                    let path = PathBuf::from(&hit.path);
                    let line = hit.line;
                    div()
                        .id(("ws-hit", i))
                        .p(px(6.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(pal.bg_elevated)
                        .border_1()
                        .border_color(pal.border)
                        .hover(|s| s.border_color(pal.accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.open_file_path(&path).is_ok() {
                                this.active_tab_mut().jump_to_line(line);
                            }
                            cx.notify();
                        }))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .text_xs()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(pal.fg)
                                        .truncate()
                                        .child(hit.relative_path),
                                )
                                .child(
                                    div()
                                        .text_color(pal.accent)
                                        .child(format!("L{line}:{}", hit.column)),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.fg_muted)
                                .truncate()
                                .child(hit.preview),
                        )
                })),
        )
}

fn small_btn(
    id: &'static str,
    label: &'static str,
    active: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .text_xs()
        .bg(if active {
            pal.accent_soft
        } else {
            pal.badge_bg
        })
        .text_color(if active { pal.accent } else { pal.fg_muted })
        .on_click(on_click)
        .child(label)
}
