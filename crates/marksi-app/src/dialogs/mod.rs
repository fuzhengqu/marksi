pub mod about_dialog;
pub mod command_palette;
pub mod export_dialog;
pub mod history_dialog;
pub mod lightbox;
pub mod settings_dialog;

use gpui::{div, prelude::*, Context, IntoElement, Window};

use crate::app_state::StudioApp;
use crate::tab_state::ActiveModal;
use crate::theme::StudioPalette;

pub fn render_active_modal(
    app: &StudioApp,
    pal: &StudioPalette,
    window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> Option<impl IntoElement> {
    let modal = match &app.active_modal {
        ActiveModal::None => return None,
        ActiveModal::CommandPalette {
            query,
            selected,
            files_only,
        } => command_palette::render_command_palette(app, query, *selected, *files_only, pal, cx)
            .into_any_element(),
        ActiveModal::Lightbox(lb) => lightbox::render_lightbox(app, lb, pal, cx).into_any_element(),
        ActiveModal::Export {
            selected_format,
            status,
        } => export_dialog::render_export_dialog(app, selected_format, status.as_deref(), pal, cx)
            .into_any_element(),
        ActiveModal::History { selected_idx } => {
            history_dialog::render_history_dialog(app, *selected_idx, pal, cx).into_any_element()
        }
        ActiveModal::Settings { tab } => {
            settings_dialog::render_settings_dialog(app, *tab, pal, window, cx).into_any_element()
        }
        ActiveModal::About { update_status } => {
            about_dialog::render_about_dialog(app, update_status.as_deref(), pal, cx)
                .into_any_element()
        }
    };

    Some(
        div()
            .id("modal-backdrop")
            .absolute()
            .inset_0()
            .bg(gpui::hsla(0.0, 0.0, 0.0, 0.45))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_modal = ActiveModal::None;
                cx.notify();
            }))
            .child(
                div()
                    .id("modal-stop-prop")
                    .on_click(|_, _, _| {})
                    .child(modal),
            ),
    )
}
