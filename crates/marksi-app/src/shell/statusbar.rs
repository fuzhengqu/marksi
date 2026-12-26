use gpui::{div, prelude::*, px, Context, IntoElement};

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

pub fn render_statusbar(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = app.active_tab();
    let stats = tab.full_stats();
    let sel_stats = tab.selected_stats();
    let (line, col) = tab.active_line_col();
    let zoom_pct = (app.settings.zoom_level * 100.0).round() as u32;
    let dirty_label = if tab.is_dirty() {
        app.t("Unsaved")
    } else {
        app.t("Saved")
    };
    let encoding = tab.encoding.clone();
    let eol = tab.line_ending.as_str().to_string();
    let toast = app.status_toast.clone();

    let count_text = if let Some(sel) = sel_stats {
        format!(
            "{}: {} · {}  |  {} {} · {} {} · ~{}m",
            app.t("Selected"),
            sel.words,
            sel.chars,
            stats.words,
            app.t("words"),
            stats.chars,
            app.t("chars"),
            stats.reading_minutes
        )
    } else {
        format!(
            "{} {} · {} {} · ~{}m",
            stats.words,
            app.t("words"),
            stats.chars,
            app.t("chars"),
            stats.reading_minutes
        )
    };

    div()
        .id("marksi-statusbar")
        .w_full()
        .h(px(28.0))
        .px(px(12.0))
        .bg(pal.titlebar_bg)
        .border_t_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .justify_between()
        .text_xs()
        .text_color(pal.fg_muted)
        // Left: sidebar toggle + encoding + EOL + dirty indicator + optional toast
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .id("status-sidebar-btn")
                        .cursor_pointer()
                        .hover(|s| s.text_color(pal.fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sidebar_open = !this.sidebar_open;
                            cx.notify();
                        }))
                        .child(if app.sidebar_open { "◧" } else { "◨" }),
                )
                .child(
                    div()
                        .id("status-encoding-btn")
                        .cursor_pointer()
                        .hover(|s| s.text_color(pal.fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            let next = match this.active_tab().encoding.as_str() {
                                "UTF-8" => "GB18030",
                                "GB18030" => "UTF-16LE",
                                _ => "UTF-8",
                            };
                            let _ = this.reopen_active_with_encoding(next);
                            cx.notify();
                        }))
                        .child(encoding),
                )
                .child(
                    div()
                        .id("status-eol-btn")
                        .cursor_pointer()
                        .hover(|s| s.text_color(pal.fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_line_ending();
                            cx.notify();
                        }))
                        .child(eol),
                )
                .child(
                    div()
                        .text_color(if tab.is_dirty() {
                            pal.accent
                        } else {
                            pal.fg_muted
                        })
                        .child(dirty_label),
                )
                .when_some(toast, |el, msg| {
                    el.child(
                        div()
                            .px(px(6.0))
                            .rounded(px(4.0))
                            .bg(pal.accent_soft)
                            .text_color(pal.accent)
                            .max_w(px(280.0))
                            .truncate()
                            .child(msg),
                    )
                }),
        )
        // Right: Selection/Document word counts + Ln/Col + Zoom %
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .when(app.settings.focus_mode, |el| {
                    el.child(div().text_color(pal.accent).child("Focus"))
                })
                .when(app.settings.typewriter_mode, |el| {
                    el.child(div().text_color(pal.accent).child("Typewriter"))
                })
                .when(app.settings.read_only_mode, |el| {
                    el.child(div().text_color(pal.danger).child("Read-Only"))
                })
                .child(count_text)
                .child(format!("Ln {line}, Col {col}"))
                .child(
                    div()
                        .id("status-zoom-btn")
                        .cursor_pointer()
                        .hover(|s| s.text_color(pal.fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.zoom_level = 1.0;
                            cx.notify();
                        }))
                        .child(format!("{zoom_pct}%")),
                ),
        )
}
