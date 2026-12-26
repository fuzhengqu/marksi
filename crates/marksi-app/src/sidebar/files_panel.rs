use std::path::PathBuf;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::actions::OpenFolder;
use crate::app_state::StudioApp;
use crate::tab_state::InlinePrompt;
use crate::theme::StudioPalette;

pub fn render_files_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let ws_name = app
        .workspace_root
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| app.t("No folder open"));
    let active_path = app.active_tab().path.clone();
    let flat = app.flat_file_list;
    let filter_q = app.file_filter.to_lowercase();

    div()
        .id("files-panel")
        .size_full()
        .p(px(8.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        // Workspace header + New File / New Folder / Open Folder / Tree-Flat toggle
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .max_w(px(120.0))
                        .truncate()
                        .child(ws_name),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .child(icon_action(
                            "files-new-note",
                            "+📄",
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.inline_prompt = InlinePrompt::NewNote {
                                    value: "NewNote.md".to_string(),
                                };
                                cx.notify();
                            }),
                        ))
                        .child(icon_action(
                            "files-new-folder",
                            "+📁",
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.inline_prompt = InlinePrompt::NewFolder {
                                    value: "notes".to_string(),
                                };
                                cx.notify();
                            }),
                        ))
                        .child(icon_action(
                            "files-flat-toggle",
                            if flat { "≡" } else { "⊢" },
                            pal,
                            cx.listener(|this, _, _, cx| {
                                this.flat_file_list = !this.flat_file_list;
                                cx.notify();
                            }),
                        ))
                        .child(icon_action(
                            "files-open-folder",
                            "📂",
                            pal,
                            cx.listener(|this, _, window, cx| {
                                this.on_open_folder(&OpenFolder, window, cx);
                            }),
                        )),
                ),
        )
        // Inline create/rename prompt bar
        .when(!matches!(app.inline_prompt, InlinePrompt::None), |el| {
            let (title, val) = match &app.inline_prompt {
                InlinePrompt::NewNote { value } => (app.t("New Note"), value.clone()),
                InlinePrompt::NewFolder { value } => (app.t("New Folder"), value.clone()),
                InlinePrompt::RenameFile { value, .. } => (app.t("Rename"), value.clone()),
                InlinePrompt::RenameAsset { value, .. } => (app.t("Rename Image"), value.clone()),
                InlinePrompt::None => (String::new(), String::new()),
            };
            el.child(
                div()
                    .p(px(6.0))
                    .rounded(px(6.0))
                    .bg(pal.bg_elevated)
                    .border_1()
                    .border_color(pal.accent)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(div().text_xs().text_color(pal.accent).child(title))
                    .child(
                        div()
                            .px(px(6.0))
                            .py(px(3.0))
                            .rounded(px(4.0))
                            .bg(pal.bg)
                            .text_xs()
                            .text_color(pal.fg)
                            .child(val),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("inline-prompt-ok")
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .bg(pal.accent)
                                    .text_xs()
                                    .text_color(pal.bg_elevated)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.commit_inline_prompt();
                                        cx.notify();
                                    }))
                                    .child(app.t("Confirm")),
                            )
                            .child(
                                div()
                                    .id("inline-prompt-cancel")
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .bg(pal.badge_bg)
                                    .text_xs()
                                    .text_color(pal.fg_muted)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.inline_prompt = InlinePrompt::None;
                                        cx.notify();
                                    }))
                                    .child(app.t("Cancel")),
                            ),
                    ),
            )
        })
        // File list
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .overflow_hidden()
                .when(app.workspace_root.is_none(), |el| {
                    el.child(
                        div()
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(pal.bg_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(div().text_xs().text_color(pal.fg_muted).child(app.t(
                                "Open a folder to browse notes, backlinks, and gallery assets.",
                            )))
                            .child(
                                div()
                                    .id("files-open-cta")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .bg(pal.accent)
                                    .text_xs()
                                    .text_color(pal.bg_elevated)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.on_open_folder(&OpenFolder, window, cx);
                                    }))
                                    .child(app.t("Open Folder")),
                            ),
                    )
                })
                .when(app.workspace_root.is_some(), |el| {
                    let items: Vec<(String, String, bool)> = if flat {
                        app.workspace_files
                            .iter()
                            .filter(|f| {
                                filter_q.is_empty()
                                    || f.relative_path.to_lowercase().contains(&filter_q)
                            })
                            .map(|f| (f.path.clone(), f.relative_path.clone(), false))
                            .collect()
                    } else {
                        app.workspace_entries
                            .iter()
                            .filter(|e| {
                                filter_q.is_empty() || e.name.to_lowercase().contains(&filter_q)
                            })
                            .map(|e| (e.path.clone(), e.name.clone(), e.is_dir))
                            .collect()
                    };

                    el.children(items.into_iter().enumerate().map(
                        |(i, (path_s, label, is_dir))| {
                            let pb = PathBuf::from(&path_s);
                            let is_active = active_path.as_deref() == Some(pb.as_path());
                            let pb_open = pb.clone();
                            let pb_ren = pb.clone();
                            let pb_dup = pb.clone();
                            let pb_trash = pb.clone();
                            div()
                                .id(("ws-file-row", i))
                                .px(px(7.0))
                                .py(px(4.0))
                                .rounded(px(5.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(4.0))
                                .bg(if is_active {
                                    pal.accent_soft
                                } else {
                                    pal.sidebar_bg
                                })
                                .hover(|s| s.bg(pal.badge_bg))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if is_dir {
                                        let _ = this.open_workspace(&pb_open);
                                    } else {
                                        let _ = this.open_file_path(&pb_open);
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.0))
                                        .text_xs()
                                        .text_color(if is_active { pal.accent } else { pal.fg })
                                        .truncate()
                                        .child(if is_dir { "▸ 📁" } else { "📄" })
                                        .child(label),
                                )
                                .when(!is_dir, |row| {
                                    row.child(
                                        div()
                                            .flex()
                                            .gap(px(3.0))
                                            .child(
                                                div()
                                                    .id(("ws-file-ren", i))
                                                    .px(px(3.0))
                                                    .text_xs()
                                                    .text_color(pal.fg_muted)
                                                    .hover(|s| s.text_color(pal.accent))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let cur = pb_ren
                                                            .file_name()
                                                            .map(|n| {
                                                                n.to_string_lossy().into_owned()
                                                            })
                                                            .unwrap_or_default();
                                                        this.inline_prompt =
                                                            InlinePrompt::RenameFile {
                                                                target: pb_ren.clone(),
                                                                value: cur,
                                                            };
                                                        cx.notify();
                                                    }))
                                                    .child("✎"),
                                            )
                                            .child(
                                                div()
                                                    .id(("ws-file-dup", i))
                                                    .px(px(3.0))
                                                    .text_xs()
                                                    .text_color(pal.fg_muted)
                                                    .hover(|s| s.text_color(pal.fg))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let _ = this
                                                            .duplicate_file_in_workspace(&pb_dup);
                                                        cx.notify();
                                                    }))
                                                    .child("⧉"),
                                            )
                                            .child(
                                                div()
                                                    .id(("ws-file-trash", i))
                                                    .px(px(3.0))
                                                    .text_xs()
                                                    .text_color(pal.fg_muted)
                                                    .hover(|s| s.text_color(pal.danger))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let _ =
                                                            this.trash_file_in_workspace(&pb_trash);
                                                        cx.notify();
                                                    }))
                                                    .child("🗑"),
                                            ),
                                    )
                                })
                        },
                    ))
                }),
        )
}

fn icon_action(
    id: &'static str,
    label: &'static str,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(5.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .text_xs()
        .text_color(pal.fg_muted)
        .hover(|s| s.bg(pal.badge_bg).text_color(pal.fg))
        .on_click(on_click)
        .child(label)
}
