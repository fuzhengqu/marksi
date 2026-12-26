use std::path::PathBuf;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::knowledge::TagTreeNode;

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

pub fn render_knowledge_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let (linked, unlinked) = app.backlinks_for_active();
    let flat_tags = flatten_tags(&app.knowledge.tag_tree, 0);
    let active_tag = app.active_tag_filter.clone();

    div()
        .id("knowledge-panel")
        .size_full()
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .overflow_hidden()
        // Section 1: Linked Backlinks
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(section_header(&app.t("Linked Mentions"), linked.len(), pal))
                .when(linked.is_empty(), |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(pal.fg_muted)
                            .child(app.t("No [[WikiLink]] backlinks to this note yet.")),
                    )
                })
                .children(linked.into_iter().enumerate().map(|(i, m)| {
                    let path = PathBuf::from(&m.source_path);
                    let line = m.line;
                    div()
                        .id(("backlink-linked", i))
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
                                        .text_color(pal.accent)
                                        .truncate()
                                        .child(m.source_title),
                                )
                                .child(div().text_color(pal.fg_muted).child(format!("L{line}"))),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.fg_muted)
                                .truncate()
                                .child(m.snippet),
                        )
                })),
        )
        // Section 2: Unlinked Mentions with 1-click "Link" conversion
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(section_header(
                    &app.t("Unlinked Mentions"),
                    unlinked.len(),
                    pal,
                ))
                .children(unlinked.into_iter().take(15).enumerate().map(|(i, m)| {
                    let mention_clone = m.clone();
                    div()
                        .id(("backlink-unlinked", i))
                        .p(px(6.0))
                        .rounded(px(6.0))
                        .bg(pal.bg_elevated)
                        .border_1()
                        .border_color(pal.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex_1()
                                .overflow_hidden()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(pal.fg)
                                        .truncate()
                                        .child(m.source_title),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(pal.fg_muted)
                                        .truncate()
                                        .child(m.snippet),
                                ),
                        )
                        .child(
                            div()
                                .id(("link-mention-btn", i))
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .bg(pal.accent_soft)
                                .text_xs()
                                .text_color(pal.accent)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this.link_unlinked_mention(&mention_clone);
                                    cx.notify();
                                }))
                                .child(app.t("Link")),
                        )
                })),
        )
        // Section 3: Hierarchical `#tag/subtag` Tree
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .overflow_hidden()
                .child(section_header(&app.t("Tags"), flat_tags.len(), pal))
                .when(flat_tags.is_empty(), |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(pal.fg_muted)
                            .child(app.t("Add #tags or #project/subtag to organize notes.")),
                    )
                })
                .children(flat_tags.into_iter().enumerate().map(
                    |(i, (depth, segment, full_tag, count, first_note))| {
                        let is_selected = active_tag.as_deref() == Some(full_tag.as_str());
                        div()
                            .id(("tag-node", i))
                            .pl(px(6.0 + depth as f32 * 12.0))
                            .pr(px(6.0))
                            .py(px(3.0))
                            .rounded(px(5.0))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_between()
                            .bg(if is_selected {
                                pal.accent_soft
                            } else {
                                pal.sidebar_bg
                            })
                            .hover(|s| s.bg(pal.badge_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.active_tag_filter = Some(full_tag.clone());
                                if let Some(note_path) = &first_note {
                                    let _ = this.open_file_path(&PathBuf::from(note_path));
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if is_selected { pal.accent } else { pal.fg })
                                    .child(format!("#{segment}")),
                            )
                            .child(
                                div()
                                    .px(px(5.0))
                                    .rounded(px(8.0))
                                    .bg(pal.badge_bg)
                                    .text_xs()
                                    .text_color(pal.fg_muted)
                                    .child(format!("{count}")),
                            )
                    },
                )),
        )
}

fn section_header(title: &str, count: usize, pal: &StudioPalette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_xs()
                .text_color(pal.fg_muted)
                .child(format!("{count}")),
        )
}

fn flatten_tags(
    map: &std::collections::BTreeMap<String, TagTreeNode>,
    depth: usize,
) -> Vec<(usize, String, String, usize, Option<String>)> {
    let mut out = Vec::new();
    for node in map.values() {
        out.push((
            depth,
            node.segment.clone(),
            node.full_tag.clone(),
            node.notes.len(),
            node.notes.first().cloned(),
        ));
        out.extend(flatten_tags(&node.children, depth + 1));
    }
    out
}
