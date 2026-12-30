use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, MouseButton};
use marksi_core::workspace::{is_text_file, FileEntry};

use crate::app_state::StudioApp;
use crate::sidebar::icons;
use crate::tab_state::{FileOpKind, FileOpModal, FileOpTarget, ToastTone};
use crate::theme::StudioPalette;

struct TreeRow {
    entry: FileEntry,
    depth: usize,
    expanded: bool,
}

fn collect_tree_rows(
    entries: &[FileEntry],
    expanded_dirs: &HashMap<PathBuf, Vec<FileEntry>>,
    depth: usize,
    out: &mut Vec<TreeRow>,
) {
    for entry in entries {
        let pb = PathBuf::from(&entry.path);
        let expanded = entry.is_dir && expanded_dirs.contains_key(&pb);
        out.push(TreeRow {
            entry: entry.clone(),
            depth,
            expanded,
        });
        if expanded {
            if let Some(children) = expanded_dirs.get(&pb) {
                collect_tree_rows(children, expanded_dirs, depth + 1, out);
            }
        }
    }
}

pub fn render_empty_folder(app: &StudioApp, pal: &StudioPalette) -> impl IntoElement {
    div()
        .pt(px(22.0))
        .pb(px(18.0))
        .px(px(16.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(9.0))
        .text_color(pal.fg_faint)
        .child(icons::folder(pal.fg_faint, 20.0))
        .child(
            div()
                .max_w(px(210.0))
                .text_center()
                .text_size(px(11.5))
                .child(app.t("This folder has no visible files.")),
        )
}

pub fn render_flat_list(
    app: &StudioApp,
    pal: &StudioPalette,
    active_menu_path: Option<&str>,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let files = app.workspace_files.clone();
    if files.is_empty() {
        return div()
            .id("flat-file-list")
            .child(render_empty_folder(app, pal));
    }

    div()
        .id("flat-file-list")
        .flex()
        .flex_col()
        .gap(px(1.0))
        .children(files.into_iter().enumerate().map(|(idx, file)| {
            let open_path = PathBuf::from(&file.path);
            let target = FileOpTarget {
                path: open_path.clone(),
                name: file.name.clone(),
                is_dir: false,
            };
            let menu_open = active_menu_path == Some(file.path.as_str());
            let target_btn = target.clone();
            div()
                .id(("flat-wrap", idx))
                .relative()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .min_h(px(32.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .hover(|s| s.bg(pal.hover))
                        .child(
                            div()
                                .id(("flat-open", idx))
                                .flex_1()
                                .min_w_0()
                                .pl(px(10.0))
                                .pr(px(4.0))
                                .py(px(4.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .text_size(px(12.0))
                                .text_color(pal.fg_muted)
                                .hover(|s| s.text_color(pal.fg))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.file_actions_menu = None;
                                    if let Err(err) = this.open_file_path(&open_path) {
                                        this.show_toast(err, ToastTone::Error, cx);
                                    }
                                    cx.notify();
                                }))
                                .child("▤")
                                .child(div().truncate().child(file.name))
                                .child(
                                    div()
                                        .ml_auto()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(9.5))
                                        .text_color(pal.fg_faint)
                                        .child(file.relative_path),
                                ),
                        )
                        .child(row_actions_trigger(idx, target_btn, pal, cx)),
                )
                .when(menu_open, |el| {
                    el.child(render_file_actions_menu(app, &target, pal, cx))
                })
        }))
}

pub fn render_tree_list(
    app: &StudioApp,
    pal: &StudioPalette,
    active_menu_path: Option<&str>,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let mut rows = Vec::new();
    collect_tree_rows(&app.workspace_entries, &app.expanded_dirs, 0, &mut rows);

    div()
        .id("file-tree")
        .flex()
        .flex_col()
        .gap(px(1.0))
        .children(rows.into_iter().enumerate().map(|(idx, row)| {
            let indent = 10.0 + (row.depth as f32) * 14.0;
            let entry = row.entry;
            let is_dir = entry.is_dir;
            let expanded = row.expanded;
            let pb = PathBuf::from(&entry.path);
            let supported = is_dir || is_text_file(Path::new(&entry.name));
            let menu_open = active_menu_path == Some(entry.path.as_str());
            let target = FileOpTarget {
                path: pb.clone(),
                name: entry.name.clone(),
                is_dir,
            };
            let target_btn = target.clone();
            let pb_click = pb.clone();
            let icon = if is_dir {
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(pal.fg_faint)
                            .child(if expanded { "▾" } else { "▸" }),
                    )
                    .child(icons::folder(pal.fg_faint, 13.0))
                    .into_any_element()
            } else {
                div()
                    .flex_none()
                    .text_size(px(11.5))
                    .text_color(pal.fg_faint)
                    .child("▤")
                    .into_any_element()
            };

            div()
                .id(("tree-wrap", idx))
                .relative()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .h(px(29.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .hover(|s| s.bg(pal.hover))
                        .child(
                            div()
                                .id(("tree-open", idx))
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .pl(px(indent))
                                .pr(px(4.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .text_size(px(12.0))
                                .text_color(if is_dir { pal.fg } else { pal.fg_muted })
                                .hover(|s| s.text_color(pal.fg))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.file_actions_menu = None;
                                    if is_dir {
                                        if let Err(err) = this.toggle_dir_expanded(&pb_click) {
                                            this.show_toast(err, ToastTone::Error, cx);
                                        }
                                    } else if let Err(err) = this.open_file_path(&pb_click) {
                                        this.show_toast(err, ToastTone::Error, cx);
                                    }
                                    cx.notify();
                                }))
                                .child(icon)
                                .child(div().flex_1().min_w_0().truncate().child(entry.name)),
                        )
                        .when(supported, |el| {
                            el.child(row_actions_trigger(idx, target_btn, pal, cx))
                        }),
                )
                .when(menu_open, |el| {
                    el.child(render_file_actions_menu(app, &target, pal, cx))
                })
        }))
}

fn row_actions_trigger(
    idx: usize,
    target: FileOpTarget,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    div()
        .id(("file-row-actions", idx))
        .flex_none()
        .w(px(22.0))
        .h(px(22.0))
        .mr(px(4.0))
        .rounded(px(5.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .text_color(pal.fg_faint)
        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            if this
                .file_actions_menu
                .as_ref()
                .is_some_and(|m| m.path == target.path)
            {
                this.file_actions_menu = None;
            } else {
                this.file_actions_menu = Some(target.clone());
            }
            cx.notify();
        }))
        .child("⋯")
}

fn render_file_actions_menu(
    app: &StudioApp,
    target: &FileOpTarget,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let pinned_here = app.is_pinned(&target.path.to_string_lossy());
    let pin_label = if pinned_here {
        app.t("Unpin from sidebar")
    } else {
        app.t("Pin to sidebar")
    };
    let target_pin = target.clone();
    let is_dir = target.is_dir;

    let file_actions: &[(FileOpKind, &str, &str, bool)] = &[
        (FileOpKind::Rename, "✎", "Rename", false),
        (FileOpKind::Duplicate, "⧉", "Duplicate", false),
        (FileOpKind::Move, "↳", "Move to folder…", false),
        (FileOpKind::Delete, "⌫", "Delete", true),
    ];

    div()
        .id("file-actions-menu")
        .mt(px(2.0))
        .mb(px(4.0))
        .mx(px(4.0))
        .p(px(4.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(pal.border)
        .rounded(px(8.0))
        .shadow_md()
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .child(
            div()
                .px(px(8.0))
                .pt(px(4.0))
                .pb(px(6.0))
                .truncate()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg_faint)
                .child(target.name.to_uppercase()),
        )
        .child(
            div()
                .id("file-action-pin")
                .w_full()
                .h(px(29.0))
                .px(px(8.0))
                .rounded(px(5.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(11.5))
                .text_color(pal.fg_muted)
                .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let was_pinned = this.is_pinned(&target_pin.path.to_string_lossy());
                    this.toggle_pin(
                        target_pin.path.clone(),
                        target_pin.name.clone(),
                        target_pin.is_dir,
                    );
                    this.file_actions_menu = None;
                    let msg = if was_pinned {
                        this.t("Unpinned from sidebar.")
                    } else {
                        this.t("Pinned to sidebar.")
                    };
                    this.show_toast(msg, ToastTone::Success, cx);
                    cx.notify();
                }))
                .child("⌖")
                .child(pin_label),
        )
        .when(!is_dir, |el| {
            el.child(div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(pal.border))
                .children(
                    file_actions
                        .iter()
                        .enumerate()
                        .map(|(i, &(kind, icon, key, danger))| {
                            let target_op = target.clone();
                            div()
                                .id(("file-action-op", i))
                                .w_full()
                                .h(px(29.0))
                                .px(px(8.0))
                                .rounded(px(5.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .text_size(px(11.5))
                                .text_color(if danger { pal.danger } else { pal.fg_muted })
                                .hover(|s| {
                                    s.bg(pal.hover).text_color(if danger {
                                        pal.danger
                                    } else {
                                        pal.fg
                                    })
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.file_actions_menu = None;
                                    let init_val = match kind {
                                        FileOpKind::Rename => target_op.name.clone(),
                                        FileOpKind::Move => {
                                            this.relative_folder_of(&target_op.path)
                                        }
                                        FileOpKind::Duplicate | FileOpKind::Delete => String::new(),
                                    };
                                    this.file_op_modal = Some(FileOpModal {
                                        kind,
                                        target: target_op.clone(),
                                        value: init_val,
                                        error: None,
                                        busy: false,
                                    });
                                    cx.notify();
                                }))
                                .child(icon)
                                .child(app.t(key))
                        }),
                )
        })
}
