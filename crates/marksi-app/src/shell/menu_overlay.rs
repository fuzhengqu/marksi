use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton, Window};

use crate::app_state::StudioApp;
use crate::shell::menu_items::{build_section_rows, MenuRow};
use crate::tab_state::MenuSection;
use crate::theme::{StudioPalette, FONT_MONO, RADIUS_MD, TITLEBAR_HEIGHT};

const MENU_SECTIONS: &[(MenuSection, &str, f32)] = &[
    (MenuSection::File, "File", 8.0),
    (MenuSection::Edit, "Edit", 56.0),
    (MenuSection::Format, "Format", 104.0),
    (MenuSection::View, "View", 164.0),
    (MenuSection::Help, "Help", 214.0),
];

/// Renders the exact MarkSI overlay menu bar + dropdown from `main:src/components/MenuOverlay.tsx`.
/// Clicking the hamburger hides the hamburger/brand and reveals the compact 5-section
/// menu bar (`File`, `Edit`, `Format`, `View`, `Help`) at the top-left of the titlebar.
/// Clicking a section opens its dropdown; hovering across sections while open switches dropdowns.
pub fn render_menu_overlay(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    if !app.menu_open {
        return None;
    }

    let win_w: f32 = window.viewport_size().width.into();
    let win_h: f32 = window.viewport_size().height.into();
    let active_section = app.active_menu;

    let menu_bar = div()
        .id("menu-bar")
        .absolute()
        .top(px(0.0))
        .left(px(8.0))
        .h(px(TITLEBAR_HEIGHT))
        .flex()
        .items_center()
        .gap(px(1.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .children(
            MENU_SECTIONS
                .iter()
                .map(|&(section, label_key, default_x)| {
                    let active = active_section == Some(section);
                    let label = app.t(label_key);
                    let clamped_x = default_x.min((win_w - 268.0).max(8.0)).max(8.0);
                    div()
                        .id(("menu-bar-item", section as usize))
                        .h(px(30.0))
                        .px(px(10.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .text_size(px(11.5))
                        .text_color(if active { pal.fg } else { pal.fg_muted })
                        .when(active, |el| el.bg(pal.hover))
                        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered
                                && this.active_menu.is_some()
                                && this.active_menu != Some(section)
                            {
                                this.active_menu = Some(section);
                                this.menu_dropdown_left = clamped_x;
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.active_menu = Some(section);
                            this.menu_dropdown_left = clamped_x;
                            cx.notify();
                        }))
                        .child(label)
                }),
        );

    let dropdown = active_section.map(|section| {
        let rows = build_section_rows(app, pal, section);
        let left = app
            .menu_dropdown_left
            .min((win_w - 268.0).max(8.0))
            .max(8.0);
        let max_h = (win_h - TITLEBAR_HEIGHT - 12.0).max(160.0);

        div()
            .id("menu-dropdown")
            .absolute()
            .top(px(TITLEBAR_HEIGHT + 4.0))
            .left(px(left))
            .w(px(252.0))
            .max_h(px(max_h))
            .overflow_y_scroll()
            .p(px(5.0))
            .bg(pal.bg_elevated)
            .border_1()
            .border_color(pal.border)
            .rounded(px(RADIUS_MD))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .children(rows.into_iter().enumerate().map(|(idx, row)| {
                match row {
                    MenuRow::Separator => div()
                        .id(("menu-sep", idx))
                        .h(px(1.0))
                        .mx(px(9.0))
                        .my(px(6.0))
                        .bg(pal.border)
                        .into_any_element(),
                    MenuRow::Item {
                        id,
                        icon,
                        label,
                        shortcut,
                        checked,
                        disabled,
                    } => {
                        let is_checked = checked == Some(true);
                        let mut el = div()
                            .id(("menu-item", idx))
                            .w_full()
                            .min_h(px(31.0))
                            .px(px(9.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .text_size(px(12.0))
                            .text_color(if is_checked { pal.fg } else { pal.fg_muted });
                        if disabled {
                            el = el.opacity(0.4);
                        } else {
                            el = el
                                .cursor_pointer()
                                .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.menu_open = false;
                                    this.active_menu = None;
                                    this.dispatch_menu_id(id, window, cx);
                                }));
                        }
                        el.child(
                            div()
                                .w(px(17.0))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .text_color(pal.fg_faint)
                                .child(icon),
                        )
                        .child(div().flex_1().min_w_0().truncate().child(label))
                        .when(is_checked, |row_el| {
                            row_el.child(
                                div()
                                    .flex_none()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(pal.accent)
                                    .child("✓"),
                            )
                        })
                        .when(!shortcut.is_empty(), |row_el| {
                            row_el.child(
                                div()
                                    .flex_none()
                                    .font_family(FONT_MONO)
                                    .text_size(px(9.5))
                                    .text_color(pal.fg_faint)
                                    .child(shortcut),
                            )
                        })
                        .into_any_element()
                    }
                }
            }))
    });

    Some(
        div()
            .id("menu-overlay-layer")
            .absolute()
            .inset_0()
            .child(div().id("menu-scrim").absolute().inset_0().on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.menu_open = false;
                    this.active_menu = None;
                    cx.notify();
                }),
            ))
            .child(menu_bar)
            .when_some(dropdown, |layer, dd| layer.child(dd)),
    )
}
