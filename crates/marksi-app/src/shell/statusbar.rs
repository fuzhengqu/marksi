use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, Window};

use crate::actions::OpenEncoding;
use crate::app_state::StudioApp;
use crate::app_state_ops::encoding_display_name;
use crate::tab_state::ViewMode;
use crate::theme::{StudioPalette, STATUSBAR_HEIGHT};

/// Formats an integer with ASCII thousands separators matching `toLocaleString()`.
fn format_thousands(n: usize) -> String {
    let raw = n.to_string();
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len() + raw.len() / 3);
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

/// Renders the exact 30px MarkSI status bar from `main:src/components/StatusBar.tsx`.
/// Left: mode label, optional Large file mode badge, divider, optional Read only badge,
/// encoding (+ BOM), line ending, optional decoding warning.
/// Right: Source/Preview view toggle button, word count, char count, Ln/Col cursor position.
pub fn render_statusbar(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let doc = app.doc();
    let stats = doc.full_stats();
    let (line, col) = doc.active_line_col();
    let view_mode = app.view_mode;
    let read_only = app.settings.read_only_mode;
    let large_file = app.is_large_file();
    let has_path = doc.path.is_some();
    let had_errors = doc.had_errors;

    let win_w: f32 = window.viewport_size().width.into();
    let narrow = win_w < 760.0;

    let mode_label = match view_mode {
        ViewMode::LivePreview => {
            if large_file {
                app.t("Source")
            } else {
                app.t("Live preview")
            }
        }
        ViewMode::Reading => app.t("Reading"),
        ViewMode::Source => "Markdown".to_string(),
    };

    let mut encoding_label = encoding_display_name(&doc.encoding);
    if doc.has_bom {
        encoding_label.push_str(" BOM");
    }
    let eol_label = doc.line_ending.as_str().to_string();

    let toggle_label = if view_mode == ViewMode::Source {
        app.t("Preview")
    } else {
        app.t("Source")
    };
    let toggle_icon = if view_mode == ViewMode::Source {
        "◉"
    } else {
        "✎"
    };

    let words_label = app.t_args("{count} words", &[("count", format_thousands(stats.words))]);
    let chars_label = app.t_args("{count} chars", &[("count", format_thousands(stats.chars))]);
    let cursor_label = app.t_args(
        "Ln {line}, Col {column}",
        &[("line", line.to_string()), ("column", col.to_string())],
    );

    let left = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .min_w_0()
        .child(
            div()
                .id("status-mode")
                .text_color(pal.accent)
                .font_weight(FontWeight::SEMIBOLD)
                .child(mode_label),
        )
        .when(large_file, |el| {
            el.child(
                div()
                    .id("status-large-file")
                    .px(px(6.0))
                    .py(px(1.0))
                    .border_1()
                    .border_color(pal.border)
                    .rounded_full()
                    .text_size(px(9.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pal.fg_muted)
                    .child(app.t("Large file mode").to_uppercase()),
            )
        })
        .when(!narrow, |el| {
            el.child(div().w(px(1.0)).h(px(11.0)).bg(pal.border_strong))
                .when(read_only, |el| {
                    el.child(
                        div()
                            .id("status-readonly")
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded_full()
                            .bg(pal.accent_soft)
                            .text_color(pal.accent)
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child("⊘")
                            .child(app.t("Read only")),
                    )
                })
                .child(
                    div()
                        .id("status-encoding")
                        .when(has_path, |btn| {
                            btn.cursor_pointer()
                                .hover(|s| s.text_color(pal.fg))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.on_open_encoding(&OpenEncoding, window, cx);
                                }))
                        })
                        .child(encoding_label),
                )
                .child(
                    div()
                        .id("status-eol")
                        .cursor_pointer()
                        .hover(|s| s.text_color(pal.fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_line_ending();
                            cx.notify();
                        }))
                        .child(eol_label),
                )
                .when(had_errors, |el| {
                    el.child(
                        div()
                            .id("status-warning")
                            .text_color(pal.danger)
                            .child(app.t("decoded with replacements")),
                    )
                })
        });

    let right = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .min_w_0()
        .child(
            div()
                .id("status-view-toggle")
                .h(px(21.0))
                .px(px(6.0))
                .rounded(px(5.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(4.0))
                .text_size(px(10.0))
                .text_color(pal.fg_muted)
                .hover(|s| s.bg(pal.hover).text_color(pal.accent))
                .on_click(cx.listener(|this, _, _, cx| {
                    let next = this.view_mode.toggle_source_preview();
                    this.set_view_mode(next);
                    cx.notify();
                }))
                .child(toggle_icon)
                .child(toggle_label),
        )
        .when(!narrow, |el| {
            el.child(div().id("status-words").child(words_label))
                .child(div().id("status-chars").child(chars_label))
        })
        .child(
            div()
                .id("status-cursor")
                .text_color(pal.fg_muted)
                .child(cursor_label),
        );

    div()
        .id("marksi-statusbar")
        .w_full()
        .flex_none()
        .h(px(STATUSBAR_HEIGHT))
        .px(px(13.0))
        .bg(pal.titlebar_bg)
        .border_t_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .text_size(px(10.5))
        .text_color(pal.fg_faint)
        .child(left)
        .child(right)
}
