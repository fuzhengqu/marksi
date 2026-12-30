use std::path::PathBuf;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::actions::{NewDocument, OpenFile, OpenFolder, OpenQuickOpen};
use crate::app_state::StudioApp;
use crate::sidebar::files_tree::{render_empty_folder, render_flat_list, render_tree_list};
use crate::sidebar::icons;
use crate::tab_state::ToastTone;
use crate::theme::StudioPalette;

/// Renders the exact Files sidebar panel from `main:src/components/Sidebar.tsx`.
pub fn render_files_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let has_workspace = app.workspace_root.is_some();
    let ws_title = app
        .workspace_root
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| app.t("Workspace").to_uppercase());
    let pinned = app.settings.pinned.clone();
    let recent = app.settings.recent.clone();
    let flat_mode = app.settings.flat_file_list;
    let active_menu_path = app
        .file_actions_menu
        .as_ref()
        .map(|t| t.path.to_string_lossy().into_owned());

    let pinned_section = (!pinned.is_empty()).then(|| {
        div()
            .id("pinned-section")
            .pb(px(8.0))
            .border_b_1()
            .border_color(pal.border)
            .flex()
            .flex_col()
            .child(
                div()
                    .pt(px(12.0))
                    .pb(px(6.0))
                    .px(px(8.0))
                    .text_size(px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pal.fg_faint)
                    .child(app.t("Pinned").to_uppercase()),
            )
            .child(div().flex().flex_col().gap(px(1.0)).children(
                pinned.into_iter().enumerate().map(|(idx, item)| {
                    let path_open = PathBuf::from(&item.path);
                    let path_rm = item.path.clone();
                    let is_dir = item.is_dir;
                    div()
                        .id(("pinned-row", idx))
                        .w_full()
                        .h(px(29.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .text_size(px(12.0))
                        .text_color(pal.fg_muted)
                        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                        .child(
                            div()
                                .id(("pinned-open", idx))
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .px(px(9.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(7.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let res = if is_dir {
                                        this.open_workspace(&path_open)
                                    } else {
                                        this.open_file_path(&path_open)
                                    };
                                    if let Err(err) = res {
                                        this.show_toast(err, ToastTone::Error, cx);
                                    }
                                    cx.notify();
                                }))
                                .child(if is_dir {
                                    icons::folder(pal.fg_muted, 13.0).into_any_element()
                                } else {
                                    div().text_size(px(11.5)).child("▤").into_any_element()
                                })
                                .child(div().flex_1().min_w_0().truncate().child(item.name)),
                        )
                        .child(
                            div()
                                .id(("pinned-unpin", idx))
                                .flex_none()
                                .w(px(22.0))
                                .h(px(22.0))
                                .mr(px(4.0))
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.0))
                                .text_color(pal.fg_faint)
                                .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove_pin(&path_rm);
                                    cx.notify();
                                }))
                                .child("×"),
                        )
                }),
            ))
    });

    let workspace_header = div()
        .min_h(px(26.0))
        .px(px(8.0))
        .pt(px(7.0))
        .pb(px(5.0))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg_faint)
                .child(ws_title),
        )
        .when(has_workspace, |el| {
            el.child(
                div()
                    .id("files-refresh-btn")
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.0))
                    .text_color(pal.fg_faint)
                    .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.refresh_workspace_indexes();
                        cx.notify();
                    }))
                    .child("↻"),
            )
        });

    let body = if has_workspace {
        if flat_mode {
            render_flat_list(app, pal, active_menu_path.as_deref(), cx).into_any_element()
        } else if app.workspace_entries.is_empty() {
            render_empty_folder(app, pal).into_any_element()
        } else {
            render_tree_list(app, pal, active_menu_path.as_deref(), cx).into_any_element()
        }
    } else {
        render_empty_workspace(app, &recent, pal, cx).into_any_element()
    };

    div()
        .id("files-panel")
        .size_full()
        .overflow_y_scroll()
        .px(px(8.0))
        .pt(px(7.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        .when_some(pinned_section, |el, s| el.child(s))
        .child(workspace_header)
        .child(body)
}

fn render_empty_workspace(
    app: &StudioApp,
    recent: &[marksi_core::settings::RecentFile],
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    div()
        .id("workspace-empty")
        .pt(px(12.0))
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(quiet_action_btn(
                            "empty-open-file",
                            app.t("Open file"),
                            pal,
                            cx.listener(|this, _, window, cx| {
                                this.on_open_file(&OpenFile, window, cx);
                            }),
                        ))
                        .child(quiet_action_btn(
                            "empty-open-folder",
                            app.t("Open folder"),
                            pal,
                            cx.listener(|this, _, window, cx| {
                                this.on_open_folder(&OpenFolder, window, cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(quiet_action_btn(
                            "empty-quick-open",
                            app.t("Quick open"),
                            pal,
                            cx.listener(|this, _, window, cx| {
                                this.on_open_quick_open(&OpenQuickOpen, window, cx);
                            }),
                        ))
                        .child(quiet_action_btn(
                            "empty-new-doc",
                            app.t("New document"),
                            pal,
                            cx.listener(|this, _, window, cx| {
                                this.on_new_document(&NewDocument, window, cx);
                            }),
                        )),
                ),
        )
        .child(
            div()
                .pt(px(20.0))
                .pb(px(6.0))
                .px(px(8.0))
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg_faint)
                .child(app.t("Recent files").to_uppercase()),
        )
        .when(recent.is_empty(), |el| {
            el.child(
                div()
                    .px(px(9.0))
                    .py(px(8.0))
                    .text_size(px(11.5))
                    .text_color(pal.fg_faint)
                    .child(app.t("No recent documents yet.")),
            )
        })
        .when(!recent.is_empty(), |el| {
            el.child(
                div()
                    .id("recent-files-list")
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .children(
                        recent
                            .iter()
                            .take(8)
                            .cloned()
                            .enumerate()
                            .map(|(idx, item)| {
                                let path_open = PathBuf::from(&item.path);
                                let path_rm = item.path.clone();
                                div()
                                    .id(("recent-row", idx))
                                    .w_full()
                                    .h(px(29.0))
                                    .rounded(px(6.0))
                                    .flex()
                                    .items_center()
                                    .text_size(px(12.0))
                                    .text_color(pal.fg_muted)
                                    .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                                    .child(
                                        div()
                                            .id(("recent-open", idx))
                                            .flex_1()
                                            .min_w_0()
                                            .h_full()
                                            .px(px(9.0))
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .gap(px(7.0))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Err(err) = this.open_file_path(&path_open) {
                                                    this.show_toast(err, ToastTone::Error, cx);
                                                }
                                                cx.notify();
                                            }))
                                            .child("▤")
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .truncate()
                                                    .child(item.name),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(("recent-rm", idx))
                                            .flex_none()
                                            .w(px(22.0))
                                            .h(px(22.0))
                                            .mr(px(4.0))
                                            .rounded(px(4.0))
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(11.0))
                                            .text_color(pal.fg_faint)
                                            .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_recent(&path_rm);
                                                cx.notify();
                                            }))
                                            .child("×"),
                                    )
                            }),
                    ),
            )
        })
}

fn quiet_action_btn(
    id: &'static str,
    label: String,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .h(px(31.0))
        .px(px(6.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(pal.border)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.5))
        .text_color(pal.fg_muted)
        .hover(|s| s.border_color(pal.accent).bg(pal.hover).text_color(pal.fg))
        .on_click(on_click)
        .child(label)
}
