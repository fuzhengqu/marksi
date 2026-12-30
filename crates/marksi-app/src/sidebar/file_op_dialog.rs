use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, KeyDownEvent, MouseButton};
use marksi_core::workspace::validate_file_name;

use crate::app_state::StudioApp;
use crate::app_state_ops::{normalize_relative_folder, same_file_path};
use crate::tab_state::{FileOpKind, ToastTone};
use crate::theme::{StudioPalette, RADIUS_LG};

/// Renders the Rename / Duplicate / Move / Delete modal from `main:src/components/Sidebar.tsx`.
pub fn render_file_op_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let modal = app.file_op_modal.as_ref()?;
    let kind = modal.kind;
    let target_name = modal.target.name.clone();
    let target_path = modal.target.path.to_string_lossy().into_owned();
    let value = modal.value.clone();
    let error = modal.error.clone();
    let is_danger = kind == FileOpKind::Delete;

    let validation_error = match kind {
        FileOpKind::Rename => validate_file_name(&value).err(),
        FileOpKind::Move => {
            if normalize_relative_folder(&value).is_none() {
                Some("Choose a folder inside the workspace.".to_string())
            } else {
                None
            }
        }
        FileOpKind::Duplicate | FileOpKind::Delete => None,
    };

    let deleting_open = kind == FileOpKind::Delete
        && app
            .doc()
            .path
            .as_ref()
            .is_some_and(|p| same_file_path(p, &modal.target.path));
    let doc_dirty = app.doc().is_dirty();

    let (title_key, icon, confirm_key) = match kind {
        FileOpKind::Rename => ("Rename file", "✎", "Rename"),
        FileOpKind::Duplicate => ("Duplicate file", "⧉", "Create copy"),
        FileOpKind::Move => ("Move file", "↳", "Move"),
        FileOpKind::Delete => ("Delete file", "⌫", "Delete"),
    };
    let can_submit = !modal.busy && validation_error.is_none();

    Some(
        div()
            .id("file-op-scrim")
            .absolute()
            .inset_0()
            .bg(pal.scrim)
            .p(px(24.0))
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.file_op_modal = None;
                cx.notify();
            }))
            .child(
                div()
                    .id("file-op-dialog")
                    .w(px(470.0))
                    .max_w_full()
                    .bg(pal.bg_elevated)
                    .border_1()
                    .border_color(pal.border)
                    .rounded(px(RADIUS_LG))
                    .shadow_lg()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    // Header
                    .child(
                        div()
                            .px(px(22.0))
                            .pt(px(20.0))
                            .pb(px(16.0))
                            .border_b_1()
                            .border_color(pal.border)
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .w(px(34.0))
                                    .h(px(34.0))
                                    .flex_none()
                                    .rounded(px(9.0))
                                    .bg(if is_danger {
                                        pal.danger_soft
                                    } else {
                                        pal.accent_soft
                                    })
                                    .text_color(if is_danger { pal.danger } else { pal.accent })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(15.0))
                                    .child(icon),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .child(
                                        div()
                                            .text_size(px(17.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(pal.fg)
                                            .child(app.t(title_key)),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(10.5))
                                            .text_color(pal.fg_faint)
                                            .child(target_path),
                                    ),
                            )
                            .child(
                                div()
                                    .id("file-op-close")
                                    .w(px(27.0))
                                    .h(px(27.0))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(14.0))
                                    .text_color(pal.fg_faint)
                                    .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.file_op_modal = None;
                                        cx.notify();
                                    }))
                                    .child("✕"),
                            ),
                    )
                    // Body
                    .child(
                        div()
                            .px(px(22.0))
                            .py(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .when(
                                matches!(kind, FileOpKind::Rename | FileOpKind::Move),
                                |el| {
                                    let field_label = if kind == FileOpKind::Rename {
                                        app.t("New name")
                                    } else {
                                        app.t("Destination folder")
                                    };
                                    let hint = if kind == FileOpKind::Rename {
                                        app.t("Use a supported Markdown or text file extension.")
                                    } else {
                                        app.t("Relative to the workspace root. Leave empty for the root.")
                                    };
                                    let placeholder = if kind == FileOpKind::Rename {
                                        "note.md".to_string()
                                    } else {
                                        app.t("Leave empty for the workspace root")
                                    };
                                    el.child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(pal.fg)
                                            .child(field_label),
                                    )
                                    .child(
                                        div()
                                            .id("file-op-input")
                                            .w_full()
                                            .h(px(34.0))
                                            .px(px(10.0))
                                            .bg(pal.sidebar_bg)
                                            .border_1()
                                            .border_color(pal.accent)
                                            .rounded(px(7.0))
                                            .flex()
                                            .items_center()
                                            .text_size(px(12.5))
                                            .text_color(if value.is_empty() {
                                                pal.fg_faint
                                            } else {
                                                pal.fg
                                            })
                                            .child(if value.is_empty() {
                                                placeholder
                                            } else {
                                                format!("{value}│")
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(pal.fg_faint)
                                            .child(hint),
                                    )
                                },
                            )
                            .when(kind == FileOpKind::Duplicate, |el| {
                                el.child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(pal.fg_muted)
                                        .child(app.t_args(
                                            "A copy of “{name}” will be created in the same folder.",
                                            &[("name", target_name.clone())],
                                        )),
                                )
                            })
                            .when(kind == FileOpKind::Delete, |el| {
                                el.child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(pal.fg_muted)
                                        .child(app.t_args(
                                            "Delete “{name}”? This cannot be undone.",
                                            &[("name", target_name.clone())],
                                        )),
                                )
                                .when(deleting_open, |d| {
                                    d.child(
                                        div()
                                            .mt(px(4.0))
                                            .text_size(px(12.0))
                                            .text_color(pal.danger)
                                            .child(if doc_dirty {
                                                app.t("The open document will close and unsaved changes will be lost.")
                                            } else {
                                                app.t("The open document will close.")
                                            }),
                                    )
                                })
                            })
                            .when_some(validation_error, |el, msg| {
                                el.child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(pal.danger)
                                        .child(app.t(&msg)),
                                )
                            })
                            .when_some(error, |el, msg| {
                                el.child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(pal.danger)
                                        .child(msg),
                                )
                            }),
                    )
                    // Footer
                    .child(
                        div()
                            .px(px(22.0))
                            .py(px(12.0))
                            .bg(pal.titlebar_bg)
                            .border_t_1()
                            .border_color(pal.border)
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("file-op-cancel")
                                    .h(px(32.0))
                                    .px(px(14.0))
                                    .rounded(px(7.0))
                                    .cursor_pointer()
                                    .bg(pal.bg_elevated)
                                    .border_1()
                                    .border_color(pal.border)
                                    .flex()
                                    .items_center()
                                    .text_size(px(12.0))
                                    .text_color(pal.fg_muted)
                                    .hover(|s| s.bg(pal.hover).text_color(pal.fg))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.file_op_modal = None;
                                        cx.notify();
                                    }))
                                    .child(app.t("Cancel")),
                            )
                            .child({
                                let mut btn = div()
                                    .id("file-op-confirm")
                                    .h(px(32.0))
                                    .px(px(14.0))
                                    .rounded(px(7.0))
                                    .flex()
                                    .items_center()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .bg(if is_danger { pal.danger } else { pal.accent })
                                    .text_color(gpui::white());
                                if can_submit {
                                    btn = btn.cursor_pointer().on_click(cx.listener(
                                        |this, _, _, cx| {
                                            submit_file_op(this, cx);
                                        },
                                    ));
                                } else {
                                    btn = btn.opacity(0.45);
                                }
                                btn.child(app.t(confirm_key))
                            }),
                    ),
            ),
    )
}

pub fn handle_file_op_key_down(
    app: &mut StudioApp,
    event: &KeyDownEvent,
    cx: &mut Context<StudioApp>,
) -> bool {
    let Some(modal) = app.file_op_modal.as_mut() else {
        return false;
    };
    let key = event.keystroke.key.as_str();
    match key {
        "escape" => {
            app.file_op_modal = None;
            cx.notify();
            return true;
        }
        "enter" => {
            submit_file_op(app, cx);
            return true;
        }
        "backspace" => {
            if matches!(modal.kind, FileOpKind::Rename | FileOpKind::Move) {
                modal.value.pop();
                modal.error = None;
                cx.notify();
            }
            return true;
        }
        _ => {}
    }
    if matches!(modal.kind, FileOpKind::Rename | FileOpKind::Move)
        && !event.keystroke.modifiers.control
        && !event.keystroke.modifiers.alt
        && !event.keystroke.modifiers.platform
    {
        if let Some(ch) = &event.keystroke.key_char {
            if !ch.chars().any(char::is_control) {
                modal.value.push_str(ch);
                modal.error = None;
                cx.notify();
                return true;
            }
        }
    }
    true
}

pub fn submit_file_op(app: &mut StudioApp, cx: &mut Context<StudioApp>) {
    let Some(modal) = app.file_op_modal.clone() else {
        return;
    };
    let res: Result<String, String> = match modal.kind {
        FileOpKind::Rename => {
            if let Err(e) = validate_file_name(&modal.value) {
                if let Some(m) = app.file_op_modal.as_mut() {
                    m.error = Some(e);
                }
                cx.notify();
                return;
            }
            app.rename_file_in_workspace(&modal.target.path, modal.value.trim())
                .map(|r| app.t_args("Renamed to {name}", &[("name", r.name)]))
        }
        FileOpKind::Duplicate => app
            .duplicate_file_in_workspace(&modal.target.path)
            .map(|r| app.t_args("Created {name}", &[("name", r.name)])),
        FileOpKind::Move => {
            let Some(folder) = normalize_relative_folder(&modal.value) else {
                let msg = app.t("Choose a folder inside the workspace.");
                if let Some(m) = app.file_op_modal.as_mut() {
                    m.error = Some(msg);
                }
                cx.notify();
                return;
            };
            app.move_file_in_workspace(&modal.target.path, &folder)
                .map(|r| app.t_args("Moved to {name}", &[("name", r.name)]))
        }
        FileOpKind::Delete => app
            .delete_file_in_workspace(&modal.target.path)
            .map(|()| app.t_args("Deleted {name}", &[("name", modal.target.name.clone())])),
    };

    match res {
        Ok(msg) => {
            app.file_op_modal = None;
            app.show_toast(msg, ToastTone::Success, cx);
        }
        Err(err) => {
            if let Some(m) = app.file_op_modal.as_mut() {
                m.error = Some(err);
            }
        }
    }
    cx.notify();
}
