use gpui::{div, prelude::*, px, App, ClickEvent, IntoElement, SharedString, Window};

use crate::theme::{StudioPalette, FONT_MONO, RADIUS_SM};

/// `.settings-select` dropdown trigger + expandable inline options list.
#[allow(clippy::too_many_arguments)]
pub fn select_control(
    id: &'static str,
    current_label: impl Into<SharedString>,
    options: Vec<(String, String)>,
    current_value: &str,
    is_open: bool,
    disabled: bool,
    min_width: f32,
    pal: &StudioPalette,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_choose: impl Fn(String, &mut Window, &mut App) + 'static + Clone,
) -> impl IntoElement {
    let hover_bg = pal.hover;
    let active_bg = pal.accent_soft;
    let active_fg = pal.accent;
    let fg = pal.fg;
    let border_col = if is_open { pal.accent } else { pal.border };

    div()
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .child(
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .min_w(px(min_width))
                .h(px(29.0))
                .px(px(8.0))
                .rounded(px(RADIUS_SM))
                .border_1()
                .border_color(border_col)
                .bg(pal.bg)
                .text_size(px(11.0))
                .text_color(pal.fg)
                .when(disabled, |el| el.opacity(0.45))
                .when(!disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(on_toggle)
                })
                .child(div().truncate().child(current_label.into()))
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(pal.fg_faint)
                        .child(if is_open { "▴" } else { "▾" }),
                ),
        )
        .when(is_open && !disabled, |el| {
            let cur = current_value.to_string();
            el.child(
                div()
                    .mt(px(4.0))
                    .min_w(px(min_width.max(140.0)))
                    .max_w(px(260.0))
                    .p(px(4.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(pal.border)
                    .bg(pal.bg_elevated)
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(options.into_iter().enumerate().map(|(idx, (val, lbl))| {
                        let selected = val == cur;
                        let choose = on_choose.clone();
                        div()
                            .id((id, idx + 1000))
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .cursor_pointer()
                            .text_size(px(11.0))
                            .bg(if selected {
                                active_bg
                            } else {
                                gpui::transparent_black()
                            })
                            .text_color(if selected { active_fg } else { fg })
                            .hover(move |s| s.bg(if selected { active_bg } else { hover_bg }))
                            .on_click(move |_, window, cx| choose(val.clone(), window, cx))
                            .child(lbl)
                    })),
            )
        })
}

/// Interactive range slider matching `.settings-range` (190px wide, discrete steps).
#[allow(clippy::too_many_arguments)]
pub fn range_slider(
    id: &'static str,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
    pal: &StudioPalette,
    on_change: impl Fn(i32, &mut Window, &mut App) + 'static + Clone,
) -> impl IntoElement {
    let steps = ((max - min) / step.max(1)).max(1);
    let clamped = value.clamp(min, max);
    let ratio = (clamped - min) as f32 / (max - min).max(1) as f32;
    let track_w = 142.0_f32;
    let fill_w = (track_w * ratio).clamp(0.0, track_w);
    let thumb_left = (fill_w - 6.0).clamp(0.0, track_w - 12.0);
    let dec_cb = on_change.clone();
    let inc_cb = on_change.clone();
    let hover_bg = pal.hover;

    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .w(px(190.0))
        .child(
            div()
                .id((id, 1usize))
                .flex()
                .items_center()
                .justify_center()
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(pal.fg_muted)
                .hover(move |s| s.bg(hover_bg))
                .on_click(move |_, window, cx| {
                    dec_cb((clamped - step).max(min), window, cx);
                })
                .child("−"),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .h(px(20.0))
                .flex()
                .items_center()
                .child(
                    div()
                        .w(px(track_w))
                        .h(px(4.0))
                        .rounded_full()
                        .bg(pal.border_strong)
                        .overflow_hidden()
                        .child(div().w(px(fill_w)).h_full().bg(pal.accent)),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .children((0..=steps).map(|i| {
                            let target = (min + i * step).min(max);
                            let cb = on_change.clone();
                            div()
                                .id((id, (i as usize) + 10))
                                .flex_1()
                                .h_full()
                                .cursor_pointer()
                                .on_click(move |_, window, cx| cb(target, window, cx))
                        })),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(4.0))
                        .left(px(thumb_left))
                        .w(px(12.0))
                        .h(px(12.0))
                        .rounded_full()
                        .bg(pal.accent)
                        .border_2()
                        .border_color(pal.bg_elevated)
                        .shadow_sm(),
                ),
        )
        .child(
            div()
                .id((id, 2usize))
                .flex()
                .items_center()
                .justify_center()
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(pal.fg_muted)
                .hover(move |s| s.bg(hover_bg))
                .on_click(move |_, window, cx| {
                    inc_cb((clamped + step).min(max), window, cx);
                })
                .child("+"),
        )
}

/// Interactive single-line or multiline text input matching `.settings-text` / `.settings-textarea`.
#[allow(clippy::too_many_arguments)]
pub fn text_input_box(
    id: &'static str,
    value: &str,
    placeholder: &str,
    focused: bool,
    width_px: Option<f32>,
    multiline: bool,
    min_h: f32,
    pal: &StudioPalette,
    on_focus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let display = if value.is_empty() && !focused {
        placeholder.to_string()
    } else if focused {
        format!("{value}▏")
    } else {
        value.to_string()
    };
    let text_color = if value.is_empty() && !focused {
        pal.fg_faint
    } else {
        pal.fg
    };

    div()
        .id(id)
        .when_some(width_px, |el, w| el.w(px(w)).flex_none())
        .when(width_px.is_none(), |el| el.w_full())
        .min_h(px(min_h))
        .when(!multiline, |el| el.h(px(min_h)).flex().items_center())
        .px(px(9.0))
        .when(multiline, |el| el.py(px(8.0)))
        .rounded(px(RADIUS_SM))
        .border_1()
        .border_color(if focused { pal.accent } else { pal.border })
        .bg(pal.bg)
        .font_family(FONT_MONO)
        .text_size(px(11.0))
        .when(multiline, |el| el.line_height(px(17.0)))
        .text_color(text_color)
        .cursor_text()
        .overflow_hidden()
        .on_click(on_focus)
        .child(display)
}
