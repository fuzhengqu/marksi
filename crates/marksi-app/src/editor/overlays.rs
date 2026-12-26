use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::smart_typing::{
    filter_emojis, filter_slash_commands, CompletionTrigger, FormatCommand,
};

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

/// Renders the Floating Selection Bubble Toolbar above non-empty selections
/// (outside code fences/literal contexts).
pub fn render_selection_bubble(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let tab = app.active_tab();
    let sel = tab.buffer.main_selection();
    if sel.is_empty() || app.settings.read_only_mode {
        return None;
    }

    let buttons: &[(&'static str, &'static str, FormatCommand)] = &[
        ("bubble-b", "B", FormatCommand::Bold),
        ("bubble-i", "I", FormatCommand::Italic),
        ("bubble-s", "S", FormatCommand::Strikethrough),
        ("bubble-code", "</>", FormatCommand::InlineCode),
        ("bubble-hl", "==", FormatCommand::Highlight),
        ("bubble-math", "$$", FormatCommand::InlineMath),
        ("bubble-link", "🔗", FormatCommand::Link),
        ("bubble-wiki", "[[]]", FormatCommand::WikiLink),
    ];

    Some(
        div()
            .id("floating-bubble-toolbar")
            .px(px(6.0))
            .py(px(4.0))
            .rounded(px(8.0))
            .bg(pal.bg_elevated)
            .border_1()
            .border_color(pal.border)
            .shadow_md()
            .flex()
            .items_center()
            .gap(px(3.0))
            .children(buttons.iter().map(|&(id, label, cmd)| {
                div()
                    .id(id)
                    .px(px(7.0))
                    .py(px(3.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pal.fg)
                    .hover(|s| s.bg(pal.accent_soft).text_color(pal.accent))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.format_active(cmd);
                        cx.notify();
                    }))
                    .child(label)
            })),
    )
}

type CompletionItem = (String, String, std::ops::Range<usize>, String, usize);

/// Renders `/` Slash Command Menu, `[[` WikiLink autocomplete, `#` Tag
/// autocomplete, or `:` Emoji autocomplete whenever a completion trigger is active.
pub fn render_completion_popup(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let trigger = app.active_completion_trigger()?;
    let is_zh = !matches!(app.language(), marksi_core::i18n::Language::En);

    let (title, items): (String, Vec<CompletionItem>) = match trigger {
        CompletionTrigger::Slash { range, query } => {
            let list = filter_slash_commands(&query)
                .into_iter()
                .take(10)
                .map(|cmd| {
                    let label = if is_zh { cmd.label_zh } else { cmd.label_en };
                    (
                        label.to_string(),
                        format!("/{}", cmd.id),
                        range.clone(),
                        cmd.insert.to_string(),
                        cmd.caret_back_bytes,
                    )
                })
                .collect();
            (app.t("Slash Commands"), list)
        }
        CompletionTrigger::WikiLink { range, query } => {
            let q = query.to_lowercase();
            let list = app
                .knowledge
                .notes
                .iter()
                .filter(|n| {
                    q.is_empty()
                        || n.stem.to_lowercase().contains(&q)
                        || n.title.to_lowercase().contains(&q)
                })
                .take(8)
                .map(|n| {
                    (
                        n.title.clone(),
                        n.relative_path.clone(),
                        range.clone(),
                        format!("[[{}]]", n.stem),
                        0,
                    )
                })
                .collect();
            ("[[WikiLinks]]".to_string(), list)
        }
        CompletionTrigger::Tag { range, query } => {
            let q = query.to_lowercase();
            let mut seen = Vec::new();
            collect_tags(&app.knowledge.tag_tree, &q, &mut seen);
            let list = seen
                .into_iter()
                .take(8)
                .map(|tag| {
                    (
                        format!("#{tag}"),
                        "tag".to_string(),
                        range.clone(),
                        format!("#{tag} "),
                        0,
                    )
                })
                .collect();
            (app.t("Tags"), list)
        }
        CompletionTrigger::Emoji { range, query } => {
            let list = filter_emojis(&query)
                .into_iter()
                .map(|(alias, glyph)| {
                    (
                        format!("{glyph} :{alias}:"),
                        alias.to_string(),
                        range.clone(),
                        glyph.to_string(),
                        0,
                    )
                })
                .collect();
            ("Emoji".to_string(), list)
        }
    };

    if items.is_empty() {
        return None;
    }

    let selected = app.completion_selected.min(items.len() - 1);

    Some(
        div()
            .id("completion-popup")
            .w(px(280.0))
            .p(px(6.0))
            .rounded(px(9.0))
            .bg(pal.bg_elevated)
            .border_1()
            .border_color(pal.accent)
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .px(px(8.0))
                    .py(px(3.0))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pal.accent)
                    .child(title),
            )
            .children(items.into_iter().enumerate().map(
                |(i, (label, hint, range, insert, back))| {
                    let is_sel = i == selected;
                    div()
                        .id(("completion-item", i))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .bg(if is_sel {
                            pal.accent_soft
                        } else {
                            pal.bg_elevated
                        })
                        .hover(|s| s.bg(pal.accent_soft))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.accept_completion(range.clone(), &insert, back);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(if is_sel { pal.accent } else { pal.fg })
                                .child(label),
                        )
                        .child(div().text_xs().text_color(pal.fg_muted).child(hint))
                },
            )),
    )
}

fn collect_tags(
    map: &std::collections::BTreeMap<String, marksi_core::knowledge::TagTreeNode>,
    query: &str,
    out: &mut Vec<String>,
) {
    for node in map.values() {
        if query.is_empty() || node.full_tag.to_lowercase().contains(query) {
            out.push(node.full_tag.clone());
        }
        collect_tags(&node.children, query, out);
    }
}
