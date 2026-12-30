use gpui::{
    div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton, Window, WindowControlArea,
};

use crate::app_state::StudioApp;
use crate::theme::{StudioPalette, FONT_BRAND_SERIF, SIDEBAR_WIDTH_COMPACT, TITLEBAR_HEIGHT};

/// Renders the exact 38px MarkSI title bar from `main:src/components/TitleBar.tsx`.
/// Left: hamburger menu button + MarkSI brand mark & wordmark (hidden when menu bar is open).
/// Center: centered document filename + dirty dot as native window drag region.
/// Right: light/dark theme toggle + custom min/max/close controls (when native title bar is off).
pub fn render_titlebar(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let doc = app.doc();
    let doc_name = doc.title.clone();
    let is_dirty = doc.is_dirty();
    let menu_open = app.menu_open;
    let native_title_bar = app.settings.native_title_bar;
    let dark_appearance = pal.is_dark;
    let maximized = window.is_maximized();

    let win_w: f32 = window.viewport_size().width.into();
    let narrow = win_w < 760.0;
    let compact = win_w <= 980.0;
    let left_width = if compact {
        app.sidebar_width.clamp(190.0, SIDEBAR_WIDTH_COMPACT)
    } else {
        app.sidebar_width.max(210.0)
    };

    let hamburger_icon = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(3.5))
        .child(div().w(px(15.0)).h(px(1.5)).rounded_full().bg(pal.fg_muted))
        .child(div().w(px(15.0)).h(px(1.5)).rounded_full().bg(pal.fg_muted))
        .child(div().w(px(15.0)).h(px(1.5)).rounded_full().bg(pal.fg_muted));

    let brand_mark = div()
        .w(px(21.0))
        .h(px(21.0))
        .rounded(px(6.0))
        .bg(pal.accent)
        .flex()
        .items_center()
        .justify_center()
        .font_family(FONT_BRAND_SERIF)
        .text_size(px(13.0))
        .font_weight(FontWeight::BOLD)
        .text_color(pal.brand_mark_fg)
        .child("M");

    let mut left_col = div()
        .h_full()
        .pl(px(8.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .min_w_0();
    if narrow {
        left_col = left_col.flex_1();
    } else {
        left_col = left_col.flex_none().w(px(left_width));
    }

    let mut menu_btn = div()
        .id("titlebar-menu-btn")
        .w(px(30.0))
        .h(px(30.0))
        .mr(px(1.0))
        .rounded(px(7.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(pal.hover))
        .on_click(cx.listener(|this, _, _, cx| {
            this.menu_open = !this.menu_open;
            if !this.menu_open {
                this.active_menu = None;
            }
            cx.notify();
        }))
        .child(hamburger_icon);
    if menu_open {
        menu_btn = menu_btn.invisible();
    }

    let mut brand_el = div()
        .id("titlebar-brand")
        .flex()
        .items_center()
        .gap(px(7.0))
        .pr(px(8.0))
        .min_w_0()
        .child(brand_mark)
        .when(!narrow, |el| {
            el.child(
                div()
                    .flex()
                    .items_baseline()
                    .text_size(px(13.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(div().text_color(pal.fg).child("Mark"))
                    .child(div().text_color(pal.accent).child("SI")),
            )
        });
    if menu_open {
        brand_el = brand_el.invisible();
    }

    let left_drag_spacer = div()
        .flex_1()
        .h_full()
        .when(!native_title_bar && !menu_open, |el| {
            el.window_control_area(WindowControlArea::Drag)
        });

    left_col = left_col
        .child(menu_btn)
        .child(brand_el)
        .child(left_drag_spacer);

    let center_col = (!narrow).then(|| {
        div()
            .id("titlebar-center")
            .flex_1()
            .min_w_0()
            .h_full()
            .px(px(18.0))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(7.0))
            .when(!native_title_bar, |el| {
                el.window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |event, window, _cx| {
                        if event.click_count >= 2 {
                            window.zoom_window();
                        }
                    })
            })
            .child(
                div()
                    .id("titlebar-doc-title")
                    .max_w(px(560.0))
                    .truncate()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(pal.fg_muted)
                    .child(doc_name),
            )
            .when(is_dirty, |el| {
                el.child(
                    div()
                        .id("titlebar-dirty-dot")
                        .flex_none()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(pal.accent),
                )
            })
    });

    let theme_btn = div()
        .id("titlebar-theme-btn")
        .w(px(30.0))
        .h(px(30.0))
        .rounded(px(7.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(15.0))
        .text_color(pal.fg_muted)
        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
        .on_click(cx.listener(|this, _, window, cx| {
            this.toggle_theme(window);
            cx.notify();
        }))
        .child(if dark_appearance { "☀" } else { "☾" });

    let window_controls = (!native_title_bar).then(|| {
        let max_icon = if maximized {
            div()
                .relative()
                .w(px(11.0))
                .h(px(11.0))
                .child(
                    div()
                        .absolute()
                        .top(px(0.0))
                        .right(px(0.0))
                        .w(px(8.0))
                        .h(px(8.0))
                        .rounded(px(1.5))
                        .border_1()
                        .border_color(pal.fg_muted),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(0.0))
                        .left(px(0.0))
                        .w(px(8.0))
                        .h(px(8.0))
                        .rounded(px(1.5))
                        .bg(pal.titlebar_bg)
                        .border_1()
                        .border_color(pal.fg_muted),
                )
        } else {
            div()
                .w(px(10.0))
                .h(px(10.0))
                .rounded(px(1.5))
                .border_1()
                .border_color(pal.fg_muted)
        };

        div()
            .id("titlebar-window-controls")
            .h_full()
            .ml(px(8.0))
            .border_l_1()
            .border_color(pal.border)
            .flex()
            .items_stretch()
            .child(
                div()
                    .id("win-btn-min")
                    .w(px(42.0))
                    .h_full()
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(pal.hover))
                    .on_click(|_, window, _| {
                        window.minimize_window();
                    })
                    .child(div().w(px(10.0)).h(px(1.25)).bg(pal.fg_muted)),
            )
            .child(
                div()
                    .id("win-btn-max")
                    .w(px(42.0))
                    .h_full()
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(pal.hover))
                    .on_click(|_, window, _| {
                        window.zoom_window();
                    })
                    .child(max_icon),
            )
            .child(
                div()
                    .id("win-btn-close")
                    .w(px(42.0))
                    .h_full()
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(15.0))
                    .text_color(pal.fg_muted)
                    .hover(|s| s.bg(pal.window_close_hover).text_color(gpui::white()))
                    .on_click(|_, window, _| {
                        window.remove_window();
                    })
                    .child("✕"),
            )
    });

    let right_col = div()
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_end()
        .when(native_title_bar, |el| el.pr(px(8.0)))
        .child(theme_btn)
        .when_some(window_controls, |el, ctrl| el.child(ctrl));

    div()
        .id("marksi-titlebar")
        .relative()
        .w_full()
        .flex_none()
        .h(px(TITLEBAR_HEIGHT))
        .bg(pal.titlebar_bg)
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .child(left_col)
        .when_some(center_col, |el, c| el.child(c))
        .child(right_col)
}
