use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::app_state::StudioApp;
use crate::dialogs::widgets::{action_button, dialog_card, dialog_header, ButtonVariant};
use crate::tab_state::ToastTone;
use crate::theme::{StudioPalette, RADIUS_SM};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodingOption {
    pub value: &'static str,
    pub label: &'static str,
}

/// Exact 12 encodings from `main:src/lib/encodings.ts`.
pub const ENCODING_OPTIONS: &[EncodingOption] = &[
    EncodingOption {
        value: "auto",
        label: "Auto-detect",
    },
    EncodingOption {
        value: "utf-8",
        label: "UTF-8",
    },
    EncodingOption {
        value: "utf-16le",
        label: "UTF-16 LE",
    },
    EncodingOption {
        value: "utf-16be",
        label: "UTF-16 BE",
    },
    EncodingOption {
        value: "gb18030",
        label: "GB18030",
    },
    EncodingOption {
        value: "gbk",
        label: "GBK / GB2312",
    },
    EncodingOption {
        value: "big5",
        label: "Big5",
    },
    EncodingOption {
        value: "shift_jis",
        label: "Shift_JIS",
    },
    EncodingOption {
        value: "euc-jp",
        label: "EUC-JP",
    },
    EncodingOption {
        value: "euc-kr",
        label: "EUC-KR",
    },
    EncodingOption {
        value: "windows-1252",
        label: "Windows-1252",
    },
    EncodingOption {
        value: "iso-8859-1",
        label: "ISO-8859-1",
    },
];

pub fn encoding_option(encoding: &str) -> Option<EncodingOption> {
    let key = encoding.trim().to_ascii_lowercase();
    ENCODING_OPTIONS
        .iter()
        .copied()
        .find(|opt| opt.value == key || opt.label.to_ascii_lowercase() == key)
}

pub fn encoding_display_name(encoding: &str) -> String {
    if let Some(opt) = encoding_option(encoding) {
        if opt.value != "auto" {
            return opt.label.to_string();
        }
    }
    encoding.to_string()
}

/// 1:1 port of `main:src/components/EncodingDialog.tsx` + `.encoding-dialog` CSS.
pub fn render_encoding_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = app.active_tab();
    let doc_path = tab.path.as_ref().map(|p| p.to_string_lossy().into_owned());
    let has_path = doc_path.is_some();
    let subtitle = doc_path.unwrap_or_else(|| tab.title.clone());
    let current = encoding_option(&tab.encoding)
        .map(|o| o.value)
        .unwrap_or("auto");
    let current_display = encoding_display_name(&tab.encoding);
    let dirty = tab.is_dirty();

    let state = &app.dialogs.encoding;
    let selected = state.selected.clone();
    let busy = state.busy;
    let error = state.error.clone();
    let hover_bg = pal.hover;

    dialog_card("encoding-dialog", 540.0, 680.0, pal)
        .child(dialog_header(
            "📄",
            false,
            app.t("Reopen with encoding"),
            subtitle,
            "encoding-close",
            busy,
            pal,
            cx.listener(|this, _, _, cx| {
                if !this.dialogs.encoding.busy {
                    this.dialogs.close_all();
                    cx.notify();
                }
            }),
        ))
        .child(
            div()
                .id("encoding-body")
                .flex_1()
                .overflow_y_scroll()
                .track_scroll(&state.scroll)
                .px(px(22.0))
                .py(px(18.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(18.5))
                        .text_color(pal.fg_muted)
                        .child(app.t(
                            "Choose how to decode this file. Reopening does not write the file.",
                        )),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .mb(px(12.0))
                        .text_size(px(10.5))
                        .text_color(pal.fg_faint)
                        .child(app.t_args(
                            "Current encoding: {encoding}",
                            &[("encoding", current_display)],
                        )),
                )
                // 2-column radio grid matching `.encoding-options`
                .child(
                    div().flex().flex_col().gap(px(6.0)).children(
                        ENCODING_OPTIONS
                            .chunks(2)
                            .enumerate()
                            .map(|(row_idx, pair)| {
                                div().id(("enc-row", row_idx)).flex().gap(px(6.0)).children(
                                    pair.iter().enumerate().map(|(col_idx, opt)| {
                                        let idx = row_idx * 2 + col_idx;
                                        let is_selected = selected == opt.value;
                                        let is_current = current == opt.value;
                                        let value = opt.value;
                                        let label = app.t(opt.label);
                                        let current_tag = app.t("Current");
                                        div()
                                            .id(("encoding-opt", idx))
                                            .flex_1()
                                            .min_h(px(35.0))
                                            .px(px(10.0))
                                            .py(px(6.0))
                                            .rounded(px(7.0))
                                            .border_1()
                                            .border_color(if is_selected {
                                                pal.accent
                                            } else {
                                                pal.border
                                            })
                                            .bg(if is_selected {
                                                pal.accent_soft
                                            } else {
                                                gpui::transparent_black()
                                            })
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .text_size(px(12.0))
                                            .text_color(if is_selected {
                                                pal.fg
                                            } else {
                                                pal.fg_muted
                                            })
                                            .when(!busy, |el| {
                                                el.cursor_pointer()
                                                    .hover(move |s| {
                                                        if is_selected {
                                                            s
                                                        } else {
                                                            s.bg(hover_bg)
                                                        }
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.dialogs.encoding.selected =
                                                            value.to_string();
                                                        cx.notify();
                                                    }))
                                            })
                                            // Radio indicator circle
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_none()
                                                    .items_center()
                                                    .justify_center()
                                                    .w(px(14.0))
                                                    .h(px(14.0))
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(if is_selected {
                                                        pal.accent
                                                    } else {
                                                        pal.border_strong
                                                    })
                                                    .when(is_selected, |dot| {
                                                        dot.child(
                                                            div()
                                                                .w(px(7.0))
                                                                .h(px(7.0))
                                                                .rounded_full()
                                                                .bg(pal.accent),
                                                        )
                                                    }),
                                            )
                                            .child(div().flex_1().truncate().child(label))
                                            .when(is_current, |el| {
                                                el.child(
                                                    div()
                                                        .text_size(px(9.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(pal.accent)
                                                        .child(current_tag.to_uppercase()),
                                                )
                                            })
                                    }),
                                )
                            }),
                    ),
                )
                .when(dirty, |el| {
                    el.child(
                        div()
                            .mt(px(12.0))
                            .text_size(px(11.0))
                            .line_height(px(16.0))
                            .text_color(pal.danger)
                            .child(app.t("Unsaved changes will be lost after confirmation.")),
                    )
                })
                .when_some(error, |el, msg| {
                    el.child(
                        div()
                            .mt(px(12.0))
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(px(RADIUS_SM))
                            .bg(pal.danger_soft)
                            .text_size(px(11.0))
                            .text_color(pal.danger)
                            .child(msg),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .px(px(22.0))
                .py(px(12.0))
                .border_t_1()
                .border_color(pal.border)
                .bg(pal.titlebar_bg)
                .child(action_button(
                    "encoding-cancel",
                    app.t("Cancel"),
                    ButtonVariant::Quiet,
                    busy,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if !this.dialogs.encoding.busy {
                            this.dialogs.close_all();
                            cx.notify();
                        }
                    }),
                ))
                .child(action_button(
                    "encoding-reopen",
                    if busy {
                        app.t("Working…")
                    } else {
                        app.t("Reopen")
                    },
                    ButtonVariant::Primary,
                    busy || !has_path,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        submit_reopen_encoding(this, cx);
                    }),
                )),
        )
}

pub fn submit_reopen_encoding(app: &mut StudioApp, cx: &mut Context<StudioApp>) {
    if app.dialogs.encoding.busy || app.active_tab().path.is_none() {
        return;
    }
    let encoding = app.dialogs.encoding.selected.clone();
    app.dialogs.encoding.busy = true;
    app.dialogs.encoding.error = None;
    match app.reopen_active_with_encoding(&encoding) {
        Ok(()) => {
            let display = encoding_display_name(&app.active_tab().encoding);
            app.dialogs.encoding.busy = false;
            app.dialogs.close_all();
            let msg = app.t_args("Reopened as {encoding}.", &[("encoding", display)]);
            app.show_toast(msg, ToastTone::Success, cx);
        }
        Err(err) => {
            app.dialogs.encoding.busy = false;
            app.dialogs.encoding.error = Some(err);
        }
    }
    cx.notify();
}
