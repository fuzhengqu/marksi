use gpui::{div, prelude::*, px, Context, IntoElement, Window};

use crate::app_state::StudioApp;
use crate::dialogs::settings_appearance::section_appearance;
use crate::dialogs::settings_files::{section_files, section_images, section_updates};
use crate::dialogs::settings_sections::{
    section_editor, section_markdown, section_shortcuts, section_writing,
};
use crate::dialogs::settings_tools::{section_advanced, section_custom_export, section_pandoc};
use crate::dialogs::widgets::{action_button, dialog_card, dialog_header, ButtonVariant};
use crate::theme::StudioPalette;

/// 1:1 port of `main:src/components/SettingsDialog.tsx` + `.settings-dialog` CSS.
/// Single vertically scrollable 11-section surface (width 640px, max-height 760px)
/// with header (`Preferences`) and footer (`Reset` + `Done`).
pub fn render_settings_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let state = &app.dialogs.settings;
    if !state.themes_queued.get() {
        state.themes_queued.set(true);
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |app, cx| {
                if let Err(err) = app.reload_custom_themes() {
                    app.dialogs.settings.themes_error = Some(err);
                } else {
                    app.dialogs.settings.themes_error = None;
                }
                cx.notify();
            });
        })
        .detach();
    }

    dialog_card("settings-dialog", 640.0, 760.0, pal)
        .child(dialog_header(
            "⚙",
            false,
            app.t("Preferences"),
            app.t("Changes apply immediately and stay on this device."),
            "settings-close",
            false,
            pal,
            cx.listener(|this, _, _, cx| {
                this.dialogs.close_all();
                cx.notify();
            }),
        ))
        .child(
            div()
                .id("settings-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&app.dialogs.settings.scroll)
                .px(px(22.0))
                .pb(px(8.0))
                .flex()
                .flex_col()
                .child(section_appearance(app, pal, cx))
                .child(section_editor(app, pal, cx))
                .child(section_shortcuts(app, pal, cx))
                .child(section_markdown(app, pal, cx))
                .child(section_writing(app, pal, cx))
                .child(section_images(app, pal, cx))
                .child(section_files(app, pal, cx))
                .child(section_updates(app, pal, cx))
                .child(section_custom_export(app, pal, cx))
                .child(section_pandoc(app, pal, cx))
                .child(section_advanced(app, pal, cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .px(px(22.0))
                .py(px(12.0))
                .border_t_1()
                .border_color(pal.border)
                .bg(pal.titlebar_bg)
                .child(action_button(
                    "settings-reset",
                    app.t("Reset"),
                    ButtonVariant::Quiet,
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.reset_settings();
                        this.dialogs.settings.json_text =
                            marksi_core::settings::serialize_settings(&this.settings);
                        this.dialogs.settings.json_error = None;
                        this.dialogs.settings.json_warnings.clear();
                        cx.notify();
                    }),
                ))
                .child(action_button(
                    "settings-done",
                    app.t("Done"),
                    ButtonVariant::Primary,
                    false,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.dialogs.close_all();
                        cx.notify();
                    }),
                )),
        )
}
