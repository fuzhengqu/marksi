pub mod file_op_dialog;
pub mod files_panel;
pub mod files_tree;
mod icons;
pub mod outline_panel;
pub mod search_panel;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton, Window};

use crate::app_state::StudioApp;
use crate::tab_state::SidebarTab;
use crate::theme::{StudioPalette, SIDEBAR_WIDTH_COMPACT, SIDEBAR_WIDTH_MAX, SIDEBAR_WIDTH_MIN};

/// Renders the exact MarkSI sidebar from `main:src/components/Sidebar.tsx`.
/// Contains ONLY the 3 original segmented tabs (`Files` / `Outline` / `Search`),
/// with a right-edge drag handle for resizing (`180px`–`520px`, default `270px`)
/// and NO bottom footer bar.
pub fn render_sidebar(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let win_w: f32 = window.viewport_size().width.into();
    let compact = win_w <= 980.0;
    let width = if compact {
        app.sidebar_width
            .clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_COMPACT)
    } else {
        app.sidebar_width
            .clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX)
    };

    let tabs: &[(SidebarTab, &str)] = &[
        (SidebarTab::Files, "Files"),
        (SidebarTab::Outline, "Outline"),
        (SidebarTab::Search, "Search"),
    ];

    let body = match app.sidebar_tab {
        SidebarTab::Files => files_panel::render_files_panel(app, pal, cx).into_any_element(),
        SidebarTab::Outline => outline_panel::render_outline_panel(app, pal, cx).into_any_element(),
        SidebarTab::Search => search_panel::render_search_panel(app, pal, cx).into_any_element(),
    };

    div()
        .id("marksi-sidebar")
        .relative()
        .flex_none()
        .w(px(width))
        .h_full()
        .bg(pal.sidebar_bg)
        .border_r_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        // Top 3-tab segmented header (44px)
        .child(
            div()
                .id("sidebar-tabs")
                .w_full()
                .flex_none()
                .h(px(44.0))
                .px(px(8.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .when(compact, |el| el.justify_start())
                .gap(px(2.0))
                .children(tabs.iter().map(|&(tab, label_key)| {
                    let active = app.sidebar_tab == tab;
                    let icon_color = if active { pal.fg } else { pal.fg_muted };
                    let icon = match tab {
                        SidebarTab::Files => icons::folder(icon_color, 15.0).into_any_element(),
                        SidebarTab::Outline => icons::list(icon_color, 15.0).into_any_element(),
                        SidebarTab::Search => icons::search(icon_color, 15.0).into_any_element(),
                    };
                    let mut btn = div()
                        .id(("sidebar-tab", tab as usize))
                        .h(px(31.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(5.0))
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if active { pal.fg } else { pal.fg_muted });
                    if compact {
                        btn = btn.flex_none().w(px(36.0));
                    } else {
                        btn = btn.flex_1();
                    }
                    if active {
                        btn = btn.bg(pal.bg_elevated).shadow_sm();
                    } else {
                        btn = btn.hover(|s| s.bg(pal.hover).text_color(pal.fg));
                    }
                    btn.on_click(cx.listener(move |this, _, _, cx| {
                        this.sidebar_tab = tab;
                        this.sidebar_open = true;
                        this.file_actions_menu = None;
                        this.sidebar_search_focused = tab == SidebarTab::Search;
                        cx.notify();
                    }))
                    .child(icon)
                    .when(!compact, |el| el.child(app.t(label_key)))
                })),
        )
        // Active panel content
        .child(
            div()
                .id("sidebar-content")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .child(body),
        )
        // Subtle drag-resize handle on right border (no visual clutter)
        .child(
            div()
                .id("sidebar-resize-handle")
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(-2.0))
                .w(px(5.0))
                .cursor_col_resize()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.dragging_sidebar = true;
                        cx.notify();
                    }),
                ),
        )
}
