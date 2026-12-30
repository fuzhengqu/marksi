use std::path::Path;

use gpui::{div, prelude::*, px, Context, IntoElement};
use marksi_core::settings::ExportOptions;

use crate::app_state::StudioApp;
use crate::dialogs::export_dialog::{
    active_export_draft, mutate_export_draft, toggle_export_select,
};
use crate::dialogs::state::{DialogInputField, SelectDropdownId};
use crate::dialogs::widgets::{
    section_heading, select_control, settings_note, settings_row, text_input_box,
};
use crate::tab_state::ToastTone;
use crate::theme::StudioPalette;

#[derive(Clone, Copy)]
pub enum ExportAction {
    Html,
    Custom,
    Pdf,
}

fn suggested_export_name(title: &str, ext: &str) -> String {
    let stem = title
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(title)
        .trim();
    let base = if stem.is_empty() { "Untitled" } else { stem };
    format!("{base}.{ext}")
}

/// Section 3 of ExportDialog: Page setup (Paper size, Orientation, Margins, Header, Footer).
pub fn section_page_setup(
    app: &StudioApp,
    draft: &ExportOptions,
    busy: bool,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let open_sel = app.dialogs.open_select;
    let active_inp = app.dialogs.active_input;
    let page_size_opts = vec![
        ("a4".to_string(), "A4".to_string()),
        ("letter".to_string(), "Letter".to_string()),
        ("legal".to_string(), "Legal".to_string()),
    ];
    let orientation_opts = vec![
        ("portrait".to_string(), app.t("Portrait")),
        ("landscape".to_string(), app.t("Landscape")),
    ];
    let margin_opts = vec![
        ("normal".to_string(), app.t("Normal")),
        ("narrow".to_string(), app.t("Narrow")),
        ("wide".to_string(), app.t("Wide")),
    ];
    let page_size_lbl = match draft.page_size.as_str() {
        "letter" => "Letter",
        "legal" => "Legal",
        _ => "A4",
    };
    let orientation_lbl = if draft.orientation == "landscape" {
        app.t("Landscape")
    } else {
        app.t("Portrait")
    };
    let margin_lbl = match draft.margin.as_str() {
        "narrow" => app.t("Narrow"),
        "wide" => app.t("Wide"),
        _ => app.t("Normal"),
    };

    div()
        .pt(px(16.0))
        .pb(px(14.0))
        .flex()
        .flex_col()
        .child(section_heading("☰", app.t("Page setup"), pal))
        .child(settings_row(
            app.t("Paper size"),
            app.t("Used when printing or saving as PDF."),
            select_control(
                "export-pagesize-select",
                page_size_lbl,
                page_size_opts,
                &draft.page_size,
                open_sel == Some(SelectDropdownId::ExportPageSize),
                busy,
                110.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    toggle_export_select(this, SelectDropdownId::ExportPageSize);
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            mutate_export_draft(this, |d| d.page_size = val);
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Orientation"),
            app.t("Portrait or landscape pages."),
            select_control(
                "export-orientation-select",
                orientation_lbl,
                orientation_opts,
                &draft.orientation,
                open_sel == Some(SelectDropdownId::ExportOrientation),
                busy,
                110.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    toggle_export_select(this, SelectDropdownId::ExportOrientation);
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            mutate_export_draft(this, |d| d.orientation = val);
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Margins"),
            app.t("Page margins for print and PDF output."),
            select_control(
                "export-margin-select",
                margin_lbl,
                margin_opts,
                &draft.margin,
                open_sel == Some(SelectDropdownId::ExportMargin),
                busy,
                110.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    toggle_export_select(this, SelectDropdownId::ExportMargin);
                    cx.notify();
                }),
                {
                    let entity = cx.entity().downgrade();
                    move |val, _, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            mutate_export_draft(this, |d| d.margin = val);
                            this.dialogs.open_select = None;
                            cx.notify();
                        });
                    }
                },
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Header"),
            app.t("Optional text for the top page margin."),
            text_input_box(
                "export-header-input",
                &draft.header,
                "{title}",
                active_inp == Some(DialogInputField::ExportHeader),
                Some(210.0),
                false,
                29.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.dialogs.active_input = Some(DialogInputField::ExportHeader);
                    this.dialogs.open_select = None;
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_row(
            app.t("Footer"),
            app.t("Optional text for the bottom page margin."),
            text_input_box(
                "export-footer-input",
                &draft.footer,
                "{page} / {pages}",
                active_inp == Some(DialogInputField::ExportFooter),
                Some(210.0),
                false,
                29.0,
                pal,
                cx.listener(|this, _, _, cx| {
                    this.dialogs.active_input = Some(DialogInputField::ExportFooter);
                    this.dialogs.open_select = None;
                    cx.notify();
                }),
            ),
            pal,
        ))
        .child(settings_note(
            app.t("Header and footer tokens: {title}, {page}, {pages}. Paper size and margins apply to the exported HTML and the system print dialog; the print dialog may add its own header and footer."),
            false,
            pal,
        ))
}

pub fn commit_and_export(app: &mut StudioApp, action: ExportAction, cx: &mut Context<StudioApp>) {
    let draft = active_export_draft(app);
    app.settings.export_options = draft.clone();
    app.save_settings();

    let tab = app.active_tab();
    let (ext, filter_label) = match action {
        ExportAction::Html | ExportAction::Custom => ("html", "HTML"),
        ExportAction::Pdf => ("pdf", "PDF"),
    };
    let default_name = suggested_export_name(&tab.title, ext);
    let mut picker = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter(filter_label, &[ext]);
    if let Some(parent) = tab.path.as_deref().and_then(Path::parent) {
        picker = picker.set_directory(parent);
    }
    let Some(dest) = picker.save_file() else {
        return;
    };

    app.dialogs.export.busy = true;
    let result = match action {
        ExportAction::Html => app.export_html_to(&draft, &dest),
        ExportAction::Custom => app.export_custom_to(&draft, &dest),
        ExportAction::Pdf => app.export_pdf_to(&draft, &dest),
    };
    app.dialogs.export.busy = false;
    match result {
        Ok(()) => {
            let name = dest
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| dest.to_string_lossy().into_owned());
            app.dialogs.close_all();
            let msg = app.t_args("Exported {name}", &[("name", name)]);
            app.show_toast(msg, ToastTone::Success, cx);
        }
        Err(err) => {
            app.show_toast(err, ToastTone::Error, cx);
        }
    }
    cx.notify();
}
