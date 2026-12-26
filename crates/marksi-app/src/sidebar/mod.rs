pub mod files_panel;
pub mod gallery_panel;
pub mod knowledge_panel;
pub mod outline_panel;
pub mod search_panel;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, Window};

use crate::app_state::StudioApp;
use crate::tab_state::SidebarTab;
use crate::theme::StudioPalette;

pub fn render_sidebar(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tabs: &[(SidebarTab, &str, &str)] = &[
        (SidebarTab::Files, "Files", "📁"),
        (SidebarTab::Outline, "Outline", "☰"),
        (SidebarTab::Search, "Search", "⌕"),
        (SidebarTab::Knowledge, "Links", "⌘"),
        (SidebarTab::Gallery, "Gallery", "🖼"),
    ];

    let body = match app.sidebar_tab {
        SidebarTab::Files => files_panel::render_files_panel(app, pal, cx).into_any_element(),
        SidebarTab::Outline => outline_panel::render_outline_panel(app, pal, cx).into_any_element(),
        SidebarTab::Search => search_panel::render_search_panel(app, pal, cx).into_any_element(),
        SidebarTab::Knowledge => {
            knowledge_panel::render_knowledge_panel(app, pal, cx).into_any_element()
        }
        SidebarTab::Gallery => {
            gallery_panel::render_gallery_panel(app, pal, window, cx).into_any_element()
        }
    };

    div()
        .id("marksi-sidebar")
        .w(px(app.sidebar_width.clamp(180.0, 520.0)))
        .h_full()
        .bg(pal.sidebar_bg)
        .border_r_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        // Top 5-mode segmented icon rail
        .child(
            div()
                .w_full()
                .px(px(6.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(2.0))
                .children(tabs.iter().map(|&(tab, label, icon)| {
                    let active = app.sidebar_tab == tab;
                    div()
                        .id(("sidebar-tab", tab as usize))
                        .flex_1()
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(3.0))
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .bg(if active {
                            pal.bg_elevated
                        } else {
                            pal.sidebar_bg
                        })
                        .text_color(if active { pal.accent } else { pal.fg_muted })
                        .hover(|s| s.bg(pal.badge_bg).text_color(pal.fg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.sidebar_tab = tab;
                            if tab == SidebarTab::Gallery || tab == SidebarTab::Knowledge {
                                this.refresh_workspace_indexes();
                            }
                            cx.notify();
                        }))
                        .child(icon)
                        .child(app.t(label))
                })),
        )
        // Panel content
        .child(div().flex_1().w_full().overflow_hidden().child(body))
        // Width resize stepper strip at bottom of sidebar
        .child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .border_t_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(pal.fg_muted)
                .child(format!("{}px", app.sidebar_width.round() as i32))
                .child(
                    div()
                        .flex()
                        .gap(px(4.0))
                        .child(
                            div()
                                .id("sidebar-narrow")
                                .px(px(5.0))
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .hover(|s| s.bg(pal.badge_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sidebar_width = (this.sidebar_width - 24.0).max(180.0);
                                    cx.notify();
                                }))
                                .child("−"),
                        )
                        .child(
                            div()
                                .id("sidebar-wide")
                                .px(px(5.0))
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .hover(|s| s.bg(pal.badge_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sidebar_width = (this.sidebar_width + 24.0).min(520.0);
                                    cx.notify();
                                }))
                                .child("+"),
                        ),
                ),
        )
}
