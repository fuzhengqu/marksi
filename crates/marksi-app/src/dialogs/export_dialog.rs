use gpui::{div, prelude::*, px, Context, IntoElement};
use marksi_core::settings::{ExportOptions, ExportProfile};

use crate::app_state::StudioApp;
use crate::dialogs::export_page_setup::{commit_and_export, section_page_setup, ExportAction};
use crate::dialogs::state::SelectDropdownId;
use crate::dialogs::widgets::{
    action_button, dialog_card, dialog_header, section_heading, select_control, settings_note,
    settings_row, toggle_switch, ButtonVariant,
};
use crate::theme::StudioPalette;

fn profile_description(profile: ExportProfile) -> &'static str {
    match profile {
        ExportProfile::Document => {
            "Balanced HTML with front matter metadata and no headers or footers."
        }
        ExportProfile::Print => {
            "A4 portrait with the document title and page numbers in the margins."
        }
        ExportProfile::Minimal => {
            "Clean HTML without front matter metadata and with narrow margins."
        }
        ExportProfile::Custom => "Your own combination of metadata and page settings.",
    }
}

fn profile_code(profile: ExportProfile) -> &'static str {
    match profile {
        ExportProfile::Document => "document",
        ExportProfile::Print => "print",
        ExportProfile::Minimal => "minimal",
        ExportProfile::Custom => "custom",
    }
}

fn profile_label(profile: ExportProfile) -> &'static str {
    match profile {
        ExportProfile::Document => "Document",
        ExportProfile::Print => "Print",
        ExportProfile::Minimal => "Minimal",
        ExportProfile::Custom => "Custom",
    }
}

pub fn active_export_draft(app: &StudioApp) -> ExportOptions {
    app.dialogs
        .export
        .draft
        .clone()
        .unwrap_or_else(|| app.settings.export_options.clone().normalized())
}

pub fn mutate_export_draft(app: &mut StudioApp, f: impl FnOnce(&mut ExportOptions)) {
    let mut draft = active_export_draft(app);
    f(&mut draft);
    draft.profile = ExportProfile::Custom;
    app.dialogs.export.draft = Some(draft.normalized());
}

pub(crate) fn toggle_export_select(app: &mut StudioApp, id: SelectDropdownId) {
    app.dialogs.open_select = if app.dialogs.open_select == Some(id) {
        None
    } else {
        Some(id)
    };
}

/// 1:1 port of `main:src/components/ExportDialog.tsx` + `.export-dialog` CSS.
pub fn render_export_dialog(
    app: &StudioApp,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let draft = active_export_draft(app);
    let busy = app.dialogs.export.busy;
    let has_content = !app.active_tab().text().trim().is_empty();
    let metadata_disabled = !draft.use_front_matter;
    let custom_export_available = !app.settings.custom_export_program.trim().is_empty()
        || !app.trusted_tools.custom_export_program.trim().is_empty();
    let open_sel = app.dialogs.open_select;

    let profile_opts = vec![
        ("document".to_string(), app.t("Document")),
        ("print".to_string(), app.t("Print")),
        ("minimal".to_string(), app.t("Minimal")),
        ("custom".to_string(), app.t("Custom")),
    ];

    dialog_card("export-dialog", 600.0, 760.0, pal)
        .child(dialog_header(
            "⤓",
            false,
            app.t("Export document"),
            app.t("Choose a profile, metadata, and page setup."),
            "export-close",
            busy,
            pal,
            cx.listener(|this, _, _, cx| {
                if !this.dialogs.export.busy {
                    this.dialogs.close_all();
                    cx.notify();
                }
            }),
        ))
        .child(
            div()
                .id("export-body")
                .flex_1()
                .overflow_y_scroll()
                .track_scroll(&app.dialogs.export.scroll)
                .px(px(22.0))
                .pb(px(8.0))
                .flex()
                .flex_col()
                // Section 1: Profile
                .child(
                    div()
                        .pt(px(16.0))
                        .pb(px(14.0))
                        .border_b_1()
                        .border_color(pal.border)
                        .flex()
                        .flex_col()
                        .child(section_heading("◫", app.t("Profile"), pal))
                        .child(settings_row(
                            app.t("Export profile"),
                            app.t(profile_description(draft.profile)),
                            select_control(
                                "export-profile-select",
                                app.t(profile_label(draft.profile)),
                                profile_opts,
                                profile_code(draft.profile),
                                open_sel == Some(SelectDropdownId::ExportProfile),
                                busy,
                                122.0,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    toggle_export_select(this, SelectDropdownId::ExportProfile);
                                    cx.notify();
                                }),
                                {
                                    let entity = cx.entity().downgrade();
                                    move |val, _, cx| {
                                        let _ = entity.update(cx, |this, cx| {
                                            let next = match val.as_str() {
                                                "document" => {
                                                    ExportOptions::preset(ExportProfile::Document)
                                                }
                                                "print" => {
                                                    ExportOptions::preset(ExportProfile::Print)
                                                }
                                                "minimal" => {
                                                    ExportOptions::preset(ExportProfile::Minimal)
                                                }
                                                _ => {
                                                    let mut d = active_export_draft(this);
                                                    d.profile = ExportProfile::Custom;
                                                    d
                                                }
                                            };
                                            this.dialogs.export.draft = Some(next);
                                            this.dialogs.open_select = None;
                                            cx.notify();
                                        });
                                    }
                                },
                            ),
                            pal,
                        )),
                )
                // Section 2: Metadata
                .child(
                    div()
                        .pt(px(16.0))
                        .pb(px(14.0))
                        .border_b_1()
                        .border_color(pal.border)
                        .flex()
                        .flex_col()
                        .child(section_heading("📄", app.t("Metadata"), pal))
                        .child(settings_row(
                            app.t("Use front matter"),
                            app.t("Read the title, author, date, and tags from YAML front matter."),
                            toggle_switch(
                                "exp-front-matter",
                                draft.use_front_matter,
                                busy,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    mutate_export_draft(this, |d| {
                                        d.use_front_matter = !d.use_front_matter;
                                    });
                                    cx.notify();
                                }),
                            ),
                            pal,
                        ))
                        .child(settings_row(
                            app.t("Metadata tags"),
                            app.t("Add author, description, and keywords tags to the HTML head."),
                            toggle_switch(
                                "exp-meta-tags",
                                draft.include_metadata_tags,
                                busy || metadata_disabled,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    mutate_export_draft(this, |d| {
                                        d.include_metadata_tags = !d.include_metadata_tags;
                                    });
                                    cx.notify();
                                }),
                            ),
                            pal,
                        ))
                        .child(settings_row(
                            app.t("Document info panel"),
                            app.t("Show author, date, summary, tags, and keywords above the document."),
                            toggle_switch(
                                "exp-doc-info",
                                draft.include_document_info,
                                busy || metadata_disabled,
                                pal,
                                cx.listener(|this, _, _, cx| {
                                    mutate_export_draft(this, |d| {
                                        d.include_document_info = !d.include_document_info;
                                    });
                                    cx.notify();
                                }),
                            ),
                            pal,
                        )),
                )
                // Section 3: Page setup
                .child(section_page_setup(app, &draft, busy, pal, cx))
                .when(!has_content, |el| {
                    el.child(settings_note(
                        app.t("Add some content before exporting."),
                        true,
                        pal,
                    ))
                })
                .when(!custom_export_available, |el| {
                    el.child(settings_note(
                        app.t("Configure a custom export command in Preferences to enable this action."),
                        false,
                        pal,
                    ))
                }),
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
                    "export-cancel",
                    app.t("Cancel"),
                    ButtonVariant::Quiet,
                    busy,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        if !this.dialogs.export.busy {
                            this.dialogs.close_all();
                            cx.notify();
                        }
                    }),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(action_button(
                            "export-custom-btn",
                            app.t("Custom export"),
                            ButtonVariant::Default,
                            busy || !has_content || !custom_export_available,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                commit_and_export(this, ExportAction::Custom, cx);
                            }),
                        ))
                        .child(action_button(
                            "export-print-btn",
                            app.t("Print / PDF"),
                            ButtonVariant::Default,
                            busy || !has_content,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                commit_and_export(this, ExportAction::Pdf, cx);
                            }),
                        ))
                        .child(action_button(
                            "export-html-btn",
                            if busy {
                                app.t("Exporting…")
                            } else {
                                app.t("Export HTML")
                            },
                            ButtonVariant::Primary,
                            busy || !has_content,
                            pal,
                            cx.listener(|this, _, _, cx| {
                                commit_and_export(this, ExportAction::Html, cx);
                            }),
                        )),
                ),
        )
}
