use gpui::{
    div, prelude::*, px, AnyElement, App, ClickEvent, FontWeight, IntoElement, MouseButton,
    SharedString, Window,
};

pub use crate::dialogs::controls::{range_slider, select_control, text_input_box};
use crate::theme::{hex, StudioPalette, RADIUS_LG, RADIUS_SM};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Default,
    Primary,
    Quiet,
    Danger,
}

/// 1:1 port of `main:src/components/Toggle.tsx` + `.switch` / `.switch-knob` in `app.css`.
pub fn toggle_switch(
    id: impl Into<gpui::ElementId>,
    checked: bool,
    disabled: bool,
    pal: &StudioPalette,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let track_bg = if checked {
        pal.accent
    } else {
        pal.border_strong
    };
    let knob_left = if checked { 19.0 } else { 3.0 };

    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(38.0))
        .h(px(22.0))
        .rounded_full()
        .bg(track_bg)
        .when(disabled, |el| el.opacity(0.45))
        .when(!disabled, |el| el.cursor_pointer().on_click(on_toggle))
        .child(
            div()
                .absolute()
                .top(px(3.0))
                .left(px(knob_left))
                .w(px(16.0))
                .h(px(16.0))
                .rounded_full()
                .bg(hex("#ffffff"))
                .shadow_sm(),
        )
}

/// 1:1 port of `.button`, `.button-primary`, `.button-quiet`, `.button-danger` in `app.css`.
pub fn action_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    disabled: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (bg, border, text_color, hover_bg, hover_border, hover_text) = match variant {
        ButtonVariant::Default => (
            pal.bg_elevated,
            pal.border,
            pal.fg,
            pal.hover,
            pal.border_strong,
            pal.fg,
        ),
        ButtonVariant::Primary => (
            pal.accent,
            pal.accent,
            pal.brand_mark_fg,
            pal.accent_strong,
            pal.accent_strong,
            pal.brand_mark_fg,
        ),
        ButtonVariant::Quiet => (
            gpui::transparent_black(),
            gpui::transparent_black(),
            pal.fg_muted,
            pal.bg_elevated,
            pal.border,
            pal.fg,
        ),
        ButtonVariant::Danger => (
            pal.danger,
            pal.danger,
            hex("#ffffff"),
            pal.danger,
            pal.danger,
            hex("#ffffff"),
        ),
    };

    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .min_h(px(34.0))
        .px(px(14.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(text_color)
        .when(disabled, |el| el.opacity(0.45))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .hover(move |s| {
                    s.bg(hover_bg)
                        .border_color(hover_border)
                        .text_color(hover_text)
                })
                .on_click(on_click)
        })
        .child(label.into())
}

/// Compact quiet button matching `.shortcut-record` / `.custom-theme-actions .button`.
pub fn compact_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover_bg = pal.bg_elevated;
    let hover_border = pal.border;
    let hover_fg = pal.fg;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .h(px(28.0))
        .px(px(10.0))
        .rounded(px(7.0))
        .border_1()
        .border_color(gpui::transparent_black())
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(pal.fg_muted)
        .when(disabled, |el| el.opacity(0.45))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .hover(move |s| {
                    s.bg(hover_bg)
                        .border_color(hover_border)
                        .text_color(hover_fg)
                })
                .on_click(on_click)
        })
        .child(label.into())
}

/// Shared modal header (`.settings-header` / `.file-op-header` / `.history-header`).
#[allow(clippy::too_many_arguments)]
pub fn dialog_header(
    icon: &'static str,
    danger_icon: bool,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    close_id: &'static str,
    close_disabled: bool,
    pal: &StudioPalette,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover_bg = pal.hover;
    let hover_fg = pal.fg;
    let mark_bg = if danger_icon {
        pal.danger_soft
    } else {
        pal.accent_soft
    };
    let mark_fg = if danger_icon { pal.danger } else { pal.accent };

    div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .pt(px(20.0))
        .px(px(22.0))
        .pb(px(16.0))
        .border_b_1()
        .border_color(pal.border)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(34.0))
                .h(px(34.0))
                .rounded(px(9.0))
                .bg(mark_bg)
                .text_size(px(15.0))
                .text_color(mark_fg)
                .child(icon),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(title.into()),
                )
                .child(
                    div()
                        .mt(px(3.0))
                        .text_size(px(11.0))
                        .text_color(pal.fg_faint)
                        .truncate()
                        .child(subtitle.into()),
                ),
        )
        .child(
            div()
                .id(close_id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(27.0))
                .h(px(27.0))
                .rounded(px(RADIUS_SM))
                .text_size(px(16.0))
                .text_color(pal.fg_faint)
                .when(close_disabled, |el| el.opacity(0.45))
                .when(!close_disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                        .on_click(on_close)
                })
                .child("×"),
        )
}

/// Top-right absolute close button for centered dialogs (`AboutDialog`, `UpdateDialog`).
pub fn modal_close_corner(
    id: &'static str,
    pal: &StudioPalette,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover_bg = pal.hover;
    let hover_fg = pal.fg;
    div()
        .id(id)
        .absolute()
        .top(px(12.0))
        .right(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .w(px(27.0))
        .h(px(27.0))
        .rounded(px(RADIUS_SM))
        .cursor_pointer()
        .text_size(px(16.0))
        .text_color(pal.fg_faint)
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_click(on_close)
        .child("×")
}

/// `.settings-section-heading` uppercase 9.5px muted label with icon.
pub fn section_heading(
    icon: &'static str,
    label: impl Into<SharedString>,
    pal: &StudioPalette,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(7.0))
        .mb(px(7.0))
        .text_size(px(9.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(pal.fg_faint)
        .child(icon)
        .child(label.into().to_uppercase())
}

/// Horizontal `.settings-row`: left label+description, right control.
pub fn settings_row(
    label: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    control: impl IntoElement,
    pal: &StudioPalette,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(24.0))
        .min_h(px(49.0))
        .py(px(5.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(pal.fg)
                        .child(label.into()),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .line_height(px(15.0))
                        .text_color(pal.fg_faint)
                        .child(desc.into()),
                ),
        )
        .child(control)
}

/// Stacked `.settings-row.settings-row-stacked`: label+description above full-width control.
pub fn settings_row_stacked(
    label: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    control: impl IntoElement,
    pal: &StudioPalette,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .py(px(5.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(pal.fg)
                        .child(label.into()),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .line_height(px(15.0))
                        .text_color(pal.fg_faint)
                        .child(desc.into()),
                ),
        )
        .child(control)
}

/// `.settings-note` muted info card (or `.export-empty-note` / `.pandoc-error` when danger).
pub fn settings_note(
    text: impl Into<SharedString>,
    danger: bool,
    pal: &StudioPalette,
) -> impl IntoElement {
    div()
        .mt(px(7.0))
        .mb(px(2.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(RADIUS_SM))
        .bg(pal.sidebar_bg)
        .text_size(px(10.0))
        .line_height(px(15.5))
        .text_color(if danger { pal.danger } else { pal.fg_faint })
        .child(text.into())
}

/// Shared modal scrim backdrop matching `.modal-scrim` and `.quick-open-scrim`.
pub fn modal_scrim(
    id: &'static str,
    top_aligned: bool,
    dismissible: bool,
    pal: &StudioPalette,
    on_dismiss: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
    child: AnyElement,
) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .inset_0()
        .bg(pal.scrim)
        .flex()
        .justify_center()
        .when(top_aligned, |el| {
            el.items_start().pt(px(84.0)).px(px(20.0)).pb(px(32.0))
        })
        .when(!top_aligned, |el| el.items_center().p(px(24.0)))
        .when(dismissible, |el| {
            el.on_mouse_down(MouseButton::Left, on_dismiss)
        })
        .child(
            div()
                .id("modal-surface-stop")
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .child(child),
        )
}

/// Standard `.settings-dialog` card frame (`rounded(14px)`, `bg_elevated`, `border`, shadow).
pub fn dialog_card(
    id: &'static str,
    width: f32,
    max_height: f32,
    pal: &StudioPalette,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w(px(width))
        .max_h(px(max_height))
        .overflow_hidden()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(pal.border)
        .bg(pal.bg_elevated)
        .shadow_lg()
        .flex()
        .flex_col()
}
