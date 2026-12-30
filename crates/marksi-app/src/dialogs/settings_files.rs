use gpui::{div, prelude::*, px, Context, IntoElement};

use crate::app_state::StudioApp;
use crate::dialogs::state::{DialogInputField, SelectDropdownId};
use crate::dialogs::widgets::{
    action_button, section_heading, select_control, settings_note, settings_row,
    settings_row_stacked, text_input_box, toggle_switch, ButtonVariant,
};
use crate::tab_state::ToastTone;
use crate::theme::StudioPalette;

pub(crate) fn focus_input(app: &mut StudioApp, field: DialogInputField) {
    app.dialogs.active_input = Some(field);
    app.dialogs.open_select = None;
    app.dialogs.settings.recording_shortcut = None;
}

fn delay_label(ms: u64) -> &'static str {
    match ms {
        800 => "0.8 seconds",
        3000 => "3 seconds",
        5000 => "5 seconds",
        _ => "1.5 seconds",
    }
}

/// Section 6: Images (exact 1:1 port of `SettingsDialog.tsx`).
pub fn section_images(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let s = &app.settings;
    let active = app.dialogs.active_input;
    let clearing = app.dialogs.settings.clearing_remote_cache;

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("🖼", app.t("Images"), pal))
        .child(settings_row(
            app.t("Asset folder"),
            app.t("Relative to the document folder."),
            text_input_box(
                "set-image-asset-folder",
                &s.image_asset_folder,
                "assets",
                active == Some(DialogInputField::SettingsAssetFolder),
                Some(170.0),
                false,
                29.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    focus_input(this, DialogInputField::SettingsAssetFolder);
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("Inserted, dropped, and pasted images are copied into this folder. Use a relative path such as assets or media/images."),
            false,
            pal,
        ))
        .child(settings_row_stacked(
            app.t("Image root path"),
            app.t("Optional folder for /-relative images and as a fallback when an image is not next to the document."),
            text_input_box(
                "set-image-root-path",
                &s.image_root_path,
                "../shared",
                active == Some(DialogInputField::SettingsImageRootPath),
                None,
                false,
                29.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    focus_input(this, DialogInputField::SettingsImageRootPath);
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("Use an absolute folder or a path relative to the workspace or document folder. The canonical Markdown is not changed."),
            false,
            pal,
        ))
        .child(settings_row_stacked(
            app.t("Image root URL"),
            app.t("Optional web base for relative images when remote loading is enabled."),
            text_input_box(
                "set-image-root-url",
                &s.image_root_url,
                "https://example.com/assets/",
                active == Some(DialogInputField::SettingsImageRootUrl),
                None,
                false,
                29.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    focus_input(this, DialogInputField::SettingsImageRootUrl);
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Load remote images"),
            app.t("Download remote images only after you enable this. Images are cached locally."),
            toggle_switch(
                "set-load-remote-images",
                s.load_remote_images,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.load_remote_images = !this.settings.load_remote_images;
                    this.remote_image_failures.clear();
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Remote image cache"),
            app.t("Cached images stay on this device."),
            action_button(
                "set-clear-remote-cache",
                if clearing {
                    app.t("Clearing…")
                } else {
                    app.t("Clear cache")
                },
                ButtonVariant::Default,
                clearing,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.dialogs.settings.clearing_remote_cache = true;
                    match this.clear_remote_image_cache() {
                        Ok(count) if count > 0 => {
                            let msg = this.t_args(
                                "Cleared {count} cached images.",
                                &[("count", count.to_string())],
                            );
                            this.show_toast(msg, ToastTone::Success, cx);
                        }
                        Ok(_) => {
                            let msg = this.t("Remote image cache is already empty.");
                            this.show_toast(msg, ToastTone::Success, cx);
                        }
                        Err(err) => {
                            this.show_toast(err, ToastTone::Error, cx);
                        }
                    }
                    this.dialogs.settings.clearing_remote_cache = false;
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("Remote requests go directly to the image host. Localhost, private addresses, redirects, non-image responses, and files over 10 MB are blocked. MarkSI never uploads images."),
            false,
            pal,
        ))
}

/// Section 7: Files (exact 1:1 port of `SettingsDialog.tsx`).
pub fn section_files(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let s = &app.settings;
    let delay_open = app.dialogs.open_select == Some(SelectDropdownId::SettingsAutoSaveDelay);
    let delay_options = vec![
        ("800".to_string(), app.t("0.8 seconds")),
        ("1500".to_string(), app.t("1.5 seconds")),
        ("3000".to_string(), app.t("3 seconds")),
        ("5000".to_string(), app.t("5 seconds")),
    ];

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("💾", app.t("Files"), pal))
        .child(settings_row(
            app.t("Auto save"),
            app.t("Save named documents automatically after a pause."),
            toggle_switch(
                "set-auto-save",
                s.auto_save,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.auto_save = !this.settings.auto_save;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Auto-save pause"),
            app.t("How long to wait after the last edit."),
            select_control(
                "set-autosave-delay",
                app.t(delay_label(s.auto_save_delay_ms)),
                delay_options,
                &s.auto_save_delay_ms.to_string(),
                delay_open,
                !s.auto_save,
                120.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.dialogs.open_select = if this.dialogs.open_select
                        == Some(SelectDropdownId::SettingsAutoSaveDelay)
                    {
                        None
                    } else {
                        Some(SelectDropdownId::SettingsAutoSaveDelay)
                    };
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            if let Ok(ms) = val.parse::<u64>() {
                                this.settings.auto_save_delay_ms = ms;
                                this.save_settings();
                            }
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Flat file list"),
            app.t("Show every workspace file without expanding folders."),
            toggle_switch(
                "set-flat-file-list",
                s.flat_file_list,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.flat_file_list = !this.settings.flat_file_list;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Native title bar"),
            app.t("Use the operating system title bar instead of MarkSI's custom one. Changes take effect immediately."),
            toggle_switch(
                "set-native-titlebar",
                s.native_title_bar,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.native_title_bar = !this.settings.native_title_bar;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Remember window size and position"),
            app.t("Restore the last window bounds when the app starts. Offscreen windows return to the nearest monitor."),
            toggle_switch(
                "set-remember-frame",
                s.remember_window_frame,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.remember_window_frame = !this.settings.remember_window_frame;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Restore last session"),
            app.t("Reopen the last document and folder at startup. A recovered draft or command-line file takes precedence."),
            toggle_switch(
                "set-restore-session",
                s.restore_session,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.restore_session = !this.settings.restore_session;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Local history"),
            app.t("Keep a capped set of snapshots when you save."),
            toggle_switch(
                "set-local-history",
                s.local_history,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.local_history = !this.settings.local_history;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("Unsaved drafts are always kept locally for crash recovery. MarkSI never sends document content anywhere."),
            false,
            pal,
        ))
}

/// Section 8: Updates.
pub fn section_updates(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .border_b_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .child(section_heading("↻", app.t("Updates"), pal))
        .child(settings_row(
            app.t("Check for updates automatically"),
            app.t("Check GitHub at most once every 24 hours. MarkSI never sends document data."),
            toggle_switch(
                "set-auto-updates",
                app.settings.check_updates_automatically,
                false,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.settings.check_updates_automatically =
                        !this.settings.check_updates_automatically;
                    this.save_settings();
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("You can also check manually from Help > Check for updates."),
            false,
            pal,
        ))
}
