use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::smart_typing::{filter_emojis, CompletionTrigger};

use crate::app_state::StudioApp;
use crate::theme::{StudioPalette, FONT_UI};

/// Renders the original CodeMirror emoji autocomplete tooltip (`:alias:`)
/// matching `main:src/editor/smartTyping.ts` (`emojiCompletionSource`) and
/// `main:src/editor/theme.ts` (`.cm-tooltip` / `.cm-tooltip-autocomplete`).
/// Suppressed when `emoji_autocomplete` is off, in Read-only mode, in Reading
/// view, or in Large File Mode (>500,000 chars).
pub fn render_emoji_popup(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    if !app.settings.emoji_autocomplete || app.settings.read_only_mode {
        return None;
    }
    if app
        .active_tab()
        .is_large_file(app.settings.large_file_optimizations)
    {
        return None;
    }

    let trigger = app.active_completion_trigger()?;
    let CompletionTrigger::Emoji { range, query } = trigger else {
        return None;
    };
    let items = filter_emojis(&query);
    if items.is_empty() {
        return None;
    }
    let selected = app.completion_selected.min(items.len() - 1);

    Some(
        div()
            .id("emoji-autocomplete-tooltip")
            .w(px(230.0))
            .p(px(4.0))
            .rounded(px(8.0))
            .bg(pal.bg_elevated)
            .border_1()
            .border_color(pal.border)
            .shadow_lg()
            .font_family(FONT_UI)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(items.into_iter().enumerate().map(|(i, (alias, glyph))| {
                let is_sel = i == selected;
                let range_c = range.clone();
                let glyph_str = glyph.to_string();
                div()
                    .id(("emoji-item", i))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(5.0))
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
                        this.accept_completion(range_c.clone(), &glyph_str, 0);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(if is_sel {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(pal.fg)
                            .child(format!(":{alias}:")),
                    )
                    .child(div().text_size(px(13.0)).child(glyph))
            })),
    )
}
