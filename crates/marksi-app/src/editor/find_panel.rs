use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::i18n::search_phrase;

use crate::app_state::StudioApp;
use crate::editor::state::FindFocusField;
use crate::theme::{StudioPalette, FONT_UI};

/// Renders the compact sticky CodeMirror-style Find & Replace panel at the top
/// of the editor pane (`Ctrl+F` / `Ctrl+H`), matching `main:src/styles/app.css`
/// `.editor-host .cm-panel.cm-search` and `main:src/i18n` `searchPhrases`.
pub fn render_find_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let tab = app.active_tab();
    if !tab.find_open {
        return None;
    }

    let lang = app.language();
    let find_ph = search_phrase(lang, "Find");
    let replace_ph = search_phrase(lang, "Replace");
    let next_lbl = search_phrase(lang, "next");
    let prev_lbl = search_phrase(lang, "previous");
    let case_lbl = search_phrase(lang, "match case");
    let regex_lbl = search_phrase(lang, "regexp");
    let word_lbl = search_phrase(lang, "by word");
    let replace_lbl = search_phrase(lang, "replace");
    let replace_all_lbl = search_phrase(lang, "replace all");

    let query = tab.find_query.clone();
    let replace_query = tab.replace_query.clone();
    let replace_open = tab.replace_open;
    let match_case = tab.find_case;
    let use_regex = tab.find_regex;
    let by_word = tab.find_whole_word;
    let focus_field = app.editor_ui.find_focus;
    let total = tab.find_matches.len();
    let active_idx = if total == 0 { 0 } else { tab.active_match + 1 };

    let search_box = div()
        .id("cm-search-input")
        .min_w(px(180.0))
        .h(px(25.0))
        .px(px(8.0))
        .rounded(px(5.0))
        .border_1()
        .border_color(if focus_field == FindFocusField::Search {
            pal.accent
        } else {
            pal.border
        })
        .bg(pal.bg)
        .flex()
        .items_center()
        .cursor_text()
        .text_size(px(11.5))
        .text_color(if query.is_empty() {
            pal.fg_faint
        } else {
            pal.fg
        })
        .on_click(cx.listener(|this, _, window, cx| {
            this.editor_ui.find_focus = FindFocusField::Search;
            this.editor_focus.focus(window, cx);
            cx.notify();
        }))
        .child(if query.is_empty() { find_ph } else { query });

    let match_badge = if !tab.find_query.is_empty() {
        Some(
            div()
                .px(px(4.0))
                .text_size(px(11.0))
                .text_color(pal.fg_muted)
                .child(format!("{active_idx}/{total}")),
        )
    } else {
        None
    };

    let mut top_row = div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .pr(px(28.0))
        .child(search_box)
        .when_some(match_badge, |row, b| row.child(b))
        .child(panel_btn(
            "cm-search-next",
            next_lbl,
            false,
            pal,
            cx.listener(|this, _, _, cx| {
                crate::editor::scroll::jump_find_match_and_scroll(this, true);
                cx.notify();
            }),
        ))
        .child(panel_btn(
            "cm-search-prev",
            prev_lbl,
            false,
            pal,
            cx.listener(|this, _, _, cx| {
                crate::editor::scroll::jump_find_match_and_scroll(this, false);
                cx.notify();
            }),
        ))
        .child(panel_toggle(
            "cm-search-case",
            case_lbl,
            match_case,
            pal,
            cx.listener(|this, _, _, cx| {
                let t = this.active_tab_mut();
                t.find_case = !t.find_case;
                t.recompute_find_matches();
                cx.notify();
            }),
        ))
        .child(panel_toggle(
            "cm-search-regex",
            regex_lbl,
            use_regex,
            pal,
            cx.listener(|this, _, _, cx| {
                let t = this.active_tab_mut();
                t.find_regex = !t.find_regex;
                t.recompute_find_matches();
                cx.notify();
            }),
        ))
        .child(panel_toggle(
            "cm-search-word",
            word_lbl,
            by_word,
            pal,
            cx.listener(|this, _, _, cx| {
                let t = this.active_tab_mut();
                t.find_whole_word = !t.find_whole_word;
                t.recompute_find_matches();
                cx.notify();
            }),
        ));

    if !replace_open {
        top_row = top_row.child(panel_btn(
            "cm-search-open-replace",
            replace_lbl.clone(),
            false,
            pal,
            cx.listener(|this, _, _, cx| {
                this.active_tab_mut().replace_open = true;
                this.editor_ui.find_focus = FindFocusField::Replace;
                cx.notify();
            }),
        ));
    }

    let replace_row = if replace_open {
        let replace_box = div()
            .id("cm-replace-input")
            .min_w(px(180.0))
            .h(px(25.0))
            .px(px(8.0))
            .rounded(px(5.0))
            .border_1()
            .border_color(if focus_field == FindFocusField::Replace {
                pal.accent
            } else {
                pal.border
            })
            .bg(pal.bg)
            .flex()
            .items_center()
            .cursor_text()
            .text_size(px(11.5))
            .text_color(if replace_query.is_empty() {
                pal.fg_faint
            } else {
                pal.fg
            })
            .on_click(cx.listener(|this, _, window, cx| {
                this.editor_ui.find_focus = FindFocusField::Replace;
                this.editor_focus.focus(window, cx);
                cx.notify();
            }))
            .child(if replace_query.is_empty() {
                replace_ph
            } else {
                replace_query
            });

        Some(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(replace_box)
                .child(panel_btn(
                    "cm-replace-one",
                    replace_lbl,
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if !this.settings.read_only_mode {
                            this.active_tab_mut().replace_current_match();
                            cx.notify();
                        }
                    }),
                ))
                .child(panel_btn(
                    "cm-replace-all",
                    replace_all_lbl,
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if !this.settings.read_only_mode {
                            this.active_tab_mut().replace_all_matches();
                            cx.notify();
                        }
                    }),
                )),
        )
    } else {
        None
    };

    Some(
        div()
            .id("cm-search-panel")
            .relative()
            .w_full()
            .px(px(10.0))
            .py(px(7.0))
            .bg(pal.bg_elevated)
            .border_b_1()
            .border_color(pal.border)
            .font_family(FONT_UI)
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(top_row)
            .when_some(replace_row, |p, r| p.child(r))
            .child(
                div()
                    .id("cm-search-close")
                    .absolute()
                    .top(px(6.0))
                    .right(px(8.0))
                    .w(px(24.0))
                    .h(px(25.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13.0))
                    .text_color(pal.fg_muted)
                    .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let t = this.active_tab_mut();
                        t.find_open = false;
                        t.replace_open = false;
                        this.editor_ui.find_focus = FindFocusField::None;
                        cx.notify();
                    }))
                    .child("×"),
            ),
    )
}

fn panel_btn(
    id: &'static str,
    label: String,
    active: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(25.0))
        .px(px(7.0))
        .rounded(px(5.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .bg(if active {
            pal.accent_soft
        } else {
            pal.bg_elevated
        })
        .text_size(px(11.0))
        .text_color(if active { pal.accent } else { pal.fg_muted })
        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
        .on_click(on_click)
        .child(label)
}

fn panel_toggle(
    id: &'static str,
    label: String,
    checked: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(25.0))
        .px(px(6.0))
        .rounded(px(5.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(4.0))
        .text_size(px(11.0))
        .text_color(if checked { pal.accent } else { pal.fg_muted })
        .hover(|s| s.bg(pal.hover))
        .on_click(on_click)
        .child(
            div()
                .w(px(12.0))
                .h(px(12.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if checked {
                    pal.accent
                } else {
                    pal.border_strong
                })
                .bg(if checked { pal.accent } else { pal.bg })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(9.0))
                .font_weight(FontWeight::BOLD)
                .text_color(pal.brand_mark_fg)
                .child(if checked { "✓" } else { "" }),
        )
        .child(label)
}
