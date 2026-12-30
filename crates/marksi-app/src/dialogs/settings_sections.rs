use gpui::{div, prelude::*, px, Context, IntoElement};

use crate::app_state::StudioApp;
use crate::dialogs::shortcut_editor::render_shortcut_editor;
use crate::dialogs::widgets::{section_heading, settings_note, settings_row, toggle_switch};
use crate::theme::StudioPalette;

/// Section 2: Editor (exact 5 toggles from `SettingsDialog.tsx`).
pub fn section_editor(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let s = &app.settings;
    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("Aa", app.t("Editor"), pal))
        .child(settings_row(
            app.t("Spell check"),
            app.t("Use the operating system dictionary while writing."),
            toggle_switch(
                "set-spellcheck",
                s.spellcheck,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.spellcheck = !this.settings.spellcheck;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Auto pair"),
            app.t("Close brackets, quotes, and Markdown markers as you type."),
            toggle_switch(
                "set-autopair",
                s.auto_pair,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.auto_pair = !this.settings.auto_pair;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Smart punctuation"),
            app.t("Use curly quotes, dashes, and ellipses in prose."),
            toggle_switch(
                "set-smartpunc",
                s.smart_punctuation,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.smart_punctuation = !this.settings.smart_punctuation;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Emoji autocomplete"),
            app.t("Suggest emoji when you type a colon alias."),
            toggle_switch(
                "set-emoji",
                s.emoji_autocomplete,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.emoji_autocomplete = !this.settings.emoji_autocomplete;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Large-file optimizations"),
            app.t("Documents over 500,000 characters disable live preview decorations, spell check, and emoji suggestions."),
            toggle_switch(
                "set-large-file",
                s.large_file_optimizations,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.large_file_optimizations = !this.settings.large_file_optimizations;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
}

/// Section 3: Keyboard shortcuts.
pub fn section_shortcuts(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("⌨", app.t("Keyboard shortcuts"), pal))
        .child(settings_note(
            app.t("Custom shortcuts cover application commands; editor formatting keeps its standard keys."),
            false,
            pal,
        ))
        .child(render_shortcut_editor(app, pal, cx))
}

/// Section 4: Markdown.
pub fn section_markdown(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let s = &app.settings;
    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("{}", app.t("Markdown"), pal))
        .child(settings_row(
            app.t("Strict mode"),
            app.t("Require whitespace after ATX heading markers and use strict list indentation. Disable for compact headings such as ###Title and lax nested lists."),
            toggle_switch(
                "set-strict-mode",
                s.strict_mode,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.strict_mode = !this.settings.strict_mode;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Render raw HTML"),
            app.t("Render raw HTML with a strict sanitizer. Scripts, styles, images, forms, and embedded content are removed; links keep safe protocols."),
            toggle_switch(
                "set-raw-html",
                s.render_raw_html,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.render_raw_html = !this.settings.render_raw_html;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
}

/// Section 5: Writing.
pub fn section_writing(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let s = &app.settings;
    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("◎", app.t("Writing"), pal))
        .child(settings_row(
            app.t("Focus mode"),
            app.t("Dim everything except the current paragraph."),
            toggle_switch(
                "set-focus-mode",
                s.focus_mode,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.focus_mode = !this.settings.focus_mode;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Typewriter mode"),
            app.t("Keep the line you are writing vertically centered."),
            toggle_switch(
                "set-typewriter-mode",
                s.typewriter_mode,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.typewriter_mode = !this.settings.typewriter_mode;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Read-only mode"),
            app.t("Read, search, copy, and export without editing."),
            toggle_switch(
                "set-readonly-mode",
                s.read_only_mode,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.read_only_mode = !this.settings.read_only_mode;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("These modes also live in the View menu. Focus, typewriter, and read-only use Ctrl Alt F, Ctrl Alt T, and Ctrl Alt R."),
            false,
            pal,
        ))
}
