use std::path::PathBuf;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton};

use crate::app_state::StudioApp;
use crate::tab_state::SearchScope;
use crate::theme::{StudioPalette, FONT_MONO};

struct DocMatch {
    line_no: usize,
    text: String,
}

/// Renders the exact Search sidebar panel from `main:src/components/Sidebar.tsx`.
/// Includes heading + result count pill, `Document` / `Folder` scope segmented toggle,
/// search input with `Aa` case-sensitive button, and clickable result rows/cards.
pub fn render_search_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let has_workspace = app.workspace_root.is_some();
    let scope = if has_workspace {
        app.search_scope
    } else {
        SearchScope::Document
    };
    let is_ws = scope == SearchScope::Workspace;
    let query = app.sidebar_search_query.clone();
    let trimmed = query.trim();
    let has_query = !trimmed.is_empty();
    let case_sensitive = app.sidebar_search_case;
    let focused = app.sidebar_search_focused;

    let doc_results: Vec<DocMatch> = if !is_ws && has_query {
        let needle = if case_sensitive {
            trimmed.to_string()
        } else {
            trimmed.to_lowercase()
        };
        app.doc()
            .text()
            .split('\n')
            .enumerate()
            .filter_map(|(idx, line)| {
                let clean = line.trim_end_matches('\r');
                let hay = if case_sensitive {
                    clean.to_string()
                } else {
                    clean.to_lowercase()
                };
                if hay.contains(&needle) {
                    Some(DocMatch {
                        line_no: idx + 1,
                        text: clean.trim().to_string(),
                    })
                } else {
                    None
                }
            })
            .take(200)
            .collect()
    } else {
        Vec::new()
    };

    let ws_results = if is_ws && has_query {
        app.workspace_search_hits.clone()
    } else {
        Vec::new()
    };

    let result_count = if is_ws {
        ws_results.len()
    } else {
        doc_results.len()
    };

    let placeholder = if is_ws {
        app.t("Search this folder…")
    } else {
        app.t("Find in document…")
    };

    div()
        .id("search-panel")
        .size_full()
        .overflow_y_scroll()
        .px(px(8.0))
        .pt(px(7.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        // Panel heading + optional count badge
        .child(
            div()
                .min_h(px(26.0))
                .px(px(8.0))
                .pt(px(7.0))
                .pb(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_faint)
                        .child(app.t("Search").to_uppercase()),
                )
                .when(has_query, |el| {
                    el.child(
                        div()
                            .id("search-count")
                            .min_w(px(18.0))
                            .h(px(17.0))
                            .px(px(5.0))
                            .rounded_full()
                            .bg(pal.hover)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(pal.fg_muted)
                            .child(result_count.to_string()),
                    )
                }),
        )
        // Scope toggle: Document | Folder
        .child(
            div()
                .id("search-scope")
                .mx(px(4.0))
                .mt(px(2.0))
                .mb(px(8.0))
                .p(px(2.0))
                .bg(pal.bg_elevated)
                .border_1()
                .border_color(pal.border)
                .rounded(px(8.0))
                .flex()
                .gap(px(2.0))
                .child(scope_button(
                    "search-scope-doc",
                    app.t("Document"),
                    scope == SearchScope::Document,
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.search_scope = SearchScope::Document;
                        this.sidebar_search_focused = true;
                        cx.notify();
                    }),
                ))
                .child(scope_button(
                    "search-scope-ws",
                    app.t("Folder"),
                    scope == SearchScope::Workspace,
                    !has_workspace,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if this.workspace_root.is_some() {
                            this.search_scope = SearchScope::Workspace;
                            this.sidebar_search_focused = true;
                            this.run_workspace_search();
                            cx.notify();
                        }
                    }),
                )),
        )
        // Search box with editable input + Aa case toggle
        .child(
            div()
                .id("search-box")
                .mx(px(4.0))
                .mt(px(2.0))
                .mb(px(10.0))
                .h(px(32.0))
                .px(px(9.0))
                .bg(pal.bg_elevated)
                .border_1()
                .border_color(if focused { pal.accent } else { pal.border })
                .rounded(px(7.0))
                .flex()
                .items_center()
                .gap(px(7.0))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.sidebar_search_focused = true;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(pal.fg_faint)
                        .child("⌕"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(if query.is_empty() {
                            pal.fg_faint
                        } else {
                            pal.fg
                        })
                        .child(if query.is_empty() {
                            placeholder
                        } else if focused {
                            format!("{query}│")
                        } else {
                            query
                        }),
                )
                .child(
                    div()
                        .id("search-case-btn")
                        .flex_none()
                        .w(px(25.0))
                        .h(px(20.0))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(if case_sensitive {
                            pal.accent_soft
                        } else {
                            pal.bg_elevated
                        })
                        .text_color(if case_sensitive {
                            pal.accent
                        } else {
                            pal.fg_faint
                        })
                        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sidebar_search_case = !this.sidebar_search_case;
                            if this.search_scope == SearchScope::Workspace {
                                this.run_workspace_search();
                            }
                            cx.notify();
                        }))
                        .child("Aa"),
                ),
        )
        // Results or empty state
        .when(!has_query, |el| {
            let msg = if is_ws {
                app.t("Search every Markdown and text file in the open folder.")
            } else {
                app.t("Search the current document. Use Ctrl+Shift+F to search the whole folder.")
            };
            el.child(
                div()
                    .pt(px(22.0))
                    .pb(px(18.0))
                    .px(px(16.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(9.0))
                    .text_color(pal.fg_faint)
                    .child(div().text_size(px(20.0)).child("⌕"))
                    .child(
                        div()
                            .max_w(px(210.0))
                            .text_center()
                            .text_size(px(11.5))
                            .child(msg),
                    ),
            )
        })
        .when(has_query && !is_ws, |el| {
            if doc_results.is_empty() {
                el.child(
                    div()
                        .px(px(9.0))
                        .py(px(8.0))
                        .text_size(px(11.5))
                        .text_color(pal.fg_faint)
                        .child(app.t("No matches.")),
                )
            } else {
                el.child(
                    div()
                        .id("search-doc-results")
                        .p(px(2.0))
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .children(doc_results.into_iter().enumerate().map(|(idx, hit)| {
                            let target_line = hit.line_no;
                            div()
                                .id(("search-doc-hit", idx))
                                .w_full()
                                .px(px(8.0))
                                .py(px(7.0))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .flex()
                                .items_start()
                                .gap(px(9.0))
                                .hover(|s| s.bg(pal.hover))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    crate::editor::scroll::jump_to_line_and_scroll(
                                        this,
                                        target_line,
                                    );
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .w(px(26.0))
                                        .flex_none()
                                        .font_family(FONT_MONO)
                                        .text_size(px(9.5))
                                        .text_color(pal.fg_faint)
                                        .text_right()
                                        .child(target_line.to_string()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .font_family(FONT_MONO)
                                        .text_size(px(10.5))
                                        .text_color(pal.fg_muted)
                                        .child(if hit.text.is_empty() {
                                            " ".to_string()
                                        } else {
                                            hit.text
                                        }),
                                )
                        })),
                )
            }
        })
        .when(has_query && is_ws, |el| {
            if ws_results.is_empty() {
                el.child(
                    div()
                        .px(px(9.0))
                        .py(px(8.0))
                        .text_size(px(11.5))
                        .text_color(pal.fg_faint)
                        .child(app.t("No matches in this folder.")),
                )
            } else {
                el.child(
                    div()
                        .id("search-ws-results")
                        .p(px(2.0))
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .children(ws_results.into_iter().enumerate().map(|(idx, hit)| {
                            let path = PathBuf::from(&hit.path);
                            let target_line = hit.line;
                            div()
                                .id(("search-ws-hit", idx))
                                .w_full()
                                .px(px(8.0))
                                .py(px(7.0))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .flex()
                                .items_start()
                                .gap(px(9.0))
                                .hover(|s| s.bg(pal.hover))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this.open_file_at_line(&path, target_line);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .w(px(26.0))
                                        .flex_none()
                                        .font_family(FONT_MONO)
                                        .text_size(px(9.5))
                                        .text_color(pal.fg_faint)
                                        .text_right()
                                        .child(target_line.to_string()),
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
                                                .flex()
                                                .items_baseline()
                                                .gap(px(7.0))
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .text_size(px(11.5))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(pal.fg)
                                                        .child(hit.name),
                                                )
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .truncate()
                                                        .text_size(px(9.5))
                                                        .text_color(pal.fg_faint)
                                                        .child(hit.relative_path),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .w_full()
                                                .truncate()
                                                .font_family(FONT_MONO)
                                                .text_size(px(10.5))
                                                .text_color(pal.fg_muted)
                                                .child(if hit.preview.is_empty() {
                                                    " ".to_string()
                                                } else {
                                                    hit.preview
                                                }),
                                        ),
                                )
                        })),
                )
            }
        })
}

fn scope_button(
    id: &'static str,
    label: String,
    active: bool,
    disabled: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let mut el = div()
        .id(id)
        .flex_1()
        .h(px(25.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(10.5))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        });
    if disabled {
        el = el.text_color(pal.fg_muted).opacity(0.4);
    } else if active {
        el = el
            .cursor_pointer()
            .bg(pal.accent_soft)
            .text_color(pal.accent)
            .shadow_sm()
            .on_click(on_click);
    } else {
        el = el
            .cursor_pointer()
            .text_color(pal.fg_muted)
            .hover(|s| s.bg(pal.hover).text_color(pal.fg))
            .on_click(on_click);
    }
    el.child(label)
}
