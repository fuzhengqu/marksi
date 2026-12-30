pub mod about_dialog;
pub mod controls;
pub mod draft_recovery;
pub mod encodings;
pub mod export_dialog;
pub mod export_page_setup;
pub mod history_detail;
pub mod history_dialog;
pub mod keyboard;
pub mod lightbox;
pub mod pandoc_dialog;
pub mod quick_open;
pub mod settings_appearance;
pub mod settings_dialog;
pub mod settings_files;
pub mod settings_sections;
pub mod settings_tools;
pub mod shortcut_editor;
pub mod state;
pub mod time_fmt;
pub mod toast;
pub mod update_dialog;
pub mod widgets;

use gpui::{Context, IntoElement, Window};

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

pub use keyboard::handle_dialog_key_down;
pub use state::{DialogModal, DialogsState};
pub use toast::render_toast;
pub use update_dialog::render_update_notice;

use widgets::modal_scrim;

/// Renders the currently active modal dialog (or DraftRecovery / ImageLightbox) over a scrim.
pub fn render_active_modal(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    if let Some(ref draft) = app.dialogs.draft_to_recover {
        let dialog = draft_recovery::render_draft_recovery(app, draft, pal, cx).into_any_element();
        return Some(
            modal_scrim("draft-scrim", false, false, pal, |_, _, _| {}, dialog).into_any_element(),
        );
    }

    if app.dialogs.modal == DialogModal::Lightbox {
        let lb = app.dialogs.lightbox.as_ref()?;
        return Some(lightbox::render_lightbox(app, lb, pal, cx).into_any_element());
    }

    let (top_aligned, dismissible, content) = match app.dialogs.modal {
        DialogModal::None | DialogModal::Lightbox => return None,
        DialogModal::QuickOpen => (
            true,
            true,
            quick_open::render_quick_open(app, pal, cx).into_any_element(),
        ),
        DialogModal::Settings => (
            false,
            true,
            settings_dialog::render_settings_dialog(app, pal, window, cx).into_any_element(),
        ),
        DialogModal::Export => (
            false,
            !app.dialogs.export.busy,
            export_dialog::render_export_dialog(app, pal, cx).into_any_element(),
        ),
        DialogModal::Encoding => (
            false,
            false,
            encodings::render_encoding_dialog(app, pal, cx).into_any_element(),
        ),
        DialogModal::Pandoc => (
            false,
            !app.dialogs.pandoc.busy,
            pandoc_dialog::render_pandoc_dialog(app, pal, cx).into_any_element(),
        ),
        DialogModal::History => (
            false,
            false,
            history_dialog::render_history_dialog(app, pal, cx).into_any_element(),
        ),
        DialogModal::Update => (
            false,
            true,
            update_dialog::render_update_dialog(app, pal, cx).into_any_element(),
        ),
        DialogModal::About => (
            false,
            true,
            about_dialog::render_about_dialog(app, pal, cx).into_any_element(),
        ),
    };

    Some(
        modal_scrim(
            "modal-scrim",
            top_aligned,
            dismissible,
            pal,
            cx.listener(|this, _, _, cx| {
                if !this.dialogs.is_modal_busy() {
                    this.dialogs.close_all();
                    cx.notify();
                }
            }),
            content,
        )
        .into_any_element(),
    )
}
