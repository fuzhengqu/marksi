use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, KeyDownEvent};
use marksi_core::settings::{
    conflict_label, default_shortcuts, event_to_shortcut, ShortcutKeyEvent, SHORTCUT_DEFINITIONS,
    SHORTCUT_GROUPS,
};

use crate::app_state::StudioApp;
use crate::dialogs::widgets::compact_button;
use crate::theme::{StudioPalette, FONT_MONO};

/// Handles key capture while `ShortcutEditor` is actively recording a shortcut.
/// Matches `ShortcutEditor.tsx` 1:1:
/// - `Escape` cancels recording without closing Settings.
/// - `Backspace` / `Delete` unbinds the shortcut (`""`).
/// - Otherwise converts via `event_to_shortcut`, checks `conflict_label`, and saves.
pub fn handle_shortcut_recording_key(
    app: &mut StudioApp,
    event: &KeyDownEvent,
    cx: &mut Context<StudioApp>,
) -> bool {
    let Some(recording_id) = app.dialogs.settings.recording_shortcut.clone() else {
        return false;
    };

    let key = event.keystroke.key.as_str();
    if key.eq_ignore_ascii_case("escape") {
        app.dialogs.settings.recording_shortcut = None;
        app.dialogs.settings.shortcut_error = None;
        cx.notify();
        return true;
    }

    if key.eq_ignore_ascii_case("backspace") || key.eq_ignore_ascii_case("delete") {
        app.settings.shortcuts.insert(recording_id, String::new());
        app.save_settings();
        app.dialogs.settings.recording_shortcut = None;
        app.dialogs.settings.shortcut_error = None;
        cx.notify();
        return true;
    }

    // Ignore bare modifier presses until a non-modifier key arrives.
    if matches!(
        key.to_ascii_lowercase().as_str(),
        "control" | "shift" | "alt" | "meta" | "super" | "command"
    ) {
        return true;
    }

    let mapped_key = if key.eq_ignore_ascii_case("space") {
        " "
    } else {
        key
    };
    let sk_event = ShortcutKeyEvent {
        key: mapped_key,
        ctrl: event.keystroke.modifiers.control,
        meta: event.keystroke.modifiers.platform,
        alt: event.keystroke.modifiers.alt,
        shift: event.keystroke.modifiers.shift,
    };

    let Some(binding) = event_to_shortcut(&sk_event) else {
        app.dialogs.settings.shortcut_error = Some(app.t("Use Ctrl or Alt with another key."));
        cx.notify();
        return true;
    };

    if let Some(conflict) = conflict_label(&app.settings.shortcuts, &recording_id, &binding) {
        let translated_name = app.t(conflict);
        app.dialogs.settings.shortcut_error =
            Some(app.t_args("Already used by {name}.", &[("name", translated_name)]));
        cx.notify();
        return true;
    }

    app.settings.shortcuts.insert(recording_id, binding);
    app.save_settings();
    app.dialogs.settings.recording_shortcut = None;
    app.dialogs.settings.shortcut_error = None;
    cx.notify();
    true
}

/// 1:1 port of `main:src/components/ShortcutEditor.tsx` + `.shortcut-*` CSS.
pub fn render_shortcut_editor(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let recording = app.dialogs.settings.recording_shortcut.clone();
    let error = app.dialogs.settings.shortcut_error.clone();
    let press_keys = app.t("Press keys…");
    let unassigned = app.t("Unassigned");
    let change_label = app.t("Change");

    div()
        .pt(px(4.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .children(SHORTCUT_GROUPS.iter().enumerate().map(|(g_idx, &group)| {
            let group_label = app.t(group).to_uppercase();
            let defs: Vec<_> = SHORTCUT_DEFINITIONS
                .iter()
                .enumerate()
                .filter(|(_, d)| d.group == group)
                .collect();

            div()
                .id(("shortcut-group", g_idx))
                .flex()
                .flex_col()
                .child(
                    div()
                        .pt(px(8.0))
                        .pb(px(3.0))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_faint)
                        .child(group_label),
                )
                .children(defs.into_iter().map(|(def_idx, def)| {
                    let is_rec = recording.as_deref() == Some(def.id);
                    let other_rec = recording.is_some() && !is_rec;
                    let current = app
                        .settings
                        .shortcuts
                        .get(def.id)
                        .map(String::as_str)
                        .unwrap_or(def.default_binding);
                    let key_display = if is_rec {
                        press_keys.clone()
                    } else if current.is_empty() {
                        unassigned.clone()
                    } else {
                        current.to_string()
                    };
                    let def_id = def.id;
                    let btn_label = if is_rec {
                        press_keys.clone()
                    } else {
                        change_label.clone()
                    };

                    div()
                        .id(("shortcut-row", def_idx))
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .min_h(px(33.0))
                        .py(px(3.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .child(app.t(def.label)),
                        )
                        .child(
                            div()
                                .min_w(px(124.0))
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .border_1()
                                .border_color(if is_rec { pal.accent } else { pal.border })
                                .bg(if is_rec {
                                    pal.accent_soft
                                } else {
                                    pal.sidebar_bg
                                })
                                .font_family(FONT_MONO)
                                .text_size(px(10.5))
                                .text_color(if is_rec { pal.accent } else { pal.fg_muted })
                                .text_center()
                                .child(key_display),
                        )
                        .child(compact_button(
                            ("shortcut-rec", def_idx),
                            btn_label,
                            other_rec,
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                this.dialogs.active_input = None;
                                this.dialogs.open_select = None;
                                this.dialogs.settings.recording_shortcut = Some(def_id.to_string());
                                this.dialogs.settings.shortcut_error = None;
                                cx.notify();
                            }),
                        ))
                }))
        }))
        .when_some(error, |el, msg| {
            el.child(
                div()
                    .mt(px(2.0))
                    .text_size(px(11.0))
                    .text_color(pal.danger)
                    .child(msg),
            )
        })
        // Footer (`.shortcut-footer`)
        .child(
            div()
                .pt(px(8.0))
                .border_t_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(pal.fg_faint)
                        .child(app.t("Press Escape to cancel.")),
                )
                .child(compact_button(
                    "reset-shortcuts",
                    app.t("Reset shortcuts"),
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.dialogs.settings.recording_shortcut = None;
                        this.dialogs.settings.shortcut_error = None;
                        this.settings.shortcuts = default_shortcuts();
                        this.save_settings();
                        cx.notify();
                    }),
                )),
        )
}
