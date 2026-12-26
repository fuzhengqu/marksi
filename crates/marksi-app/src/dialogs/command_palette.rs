use std::path::PathBuf;

use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};

use crate::app_state::StudioApp;
use crate::tab_state::{ActiveModal, SidebarTab, ViewMode};
use crate::theme::StudioPalette;

#[derive(Clone)]
pub struct PaletteEntry {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub file_path: Option<PathBuf>,
}

pub fn build_palette_entries(app: &StudioApp, query: &str, files_only: bool) -> Vec<PaletteEntry> {
    let q = query.trim().to_lowercase();
    let mut entries = Vec::new();

    if files_only {
        for f in &app.workspace_files {
            if q.is_empty()
                || f.name.to_lowercase().contains(&q)
                || f.relative_path.to_lowercase().contains(&q)
            {
                entries.push(PaletteEntry {
                    id: format!("file:{}", f.path),
                    label: f.name.clone(),
                    hint: f.relative_path.clone(),
                    file_path: Some(PathBuf::from(&f.path)),
                });
            }
        }
        return entries;
    }

    let commands: &[(&str, &str, &str)] = &[
        ("view:source", "Switch to Source Mode", "Ctrl+/"),
        ("view:live", "Switch to Live Preview Mode", "Ctrl+/"),
        ("view:reading", "Switch to Reading Mode", "Ctrl+Shift+M"),
        ("view:split", "Toggle Split View", "Ctrl+\\"),
        ("view:focus", "Toggle Focus Mode", "F8"),
        ("view:typewriter", "Toggle Typewriter Mode", "F9"),
        ("tab:new", "New Tab", "Ctrl+N"),
        (
            "sidebar:gallery",
            "Open Image Gallery & Orphan Manager",
            "Ctrl+Shift+G",
        ),
        (
            "sidebar:knowledge",
            "Open Backlinks & Tags Panel",
            "Ctrl+Shift+K",
        ),
        (
            "modal:export",
            "Export Document (HTML / PDF / PNG / Pandoc)",
            "Ctrl+Shift+E",
        ),
        ("modal:history", "Local Snapshot History", ""),
        ("modal:settings", "Preferences & Trusted Tools", "Ctrl+,"),
        ("theme:cycle", "Cycle Color Theme", ""),
        ("insert:table", "Insert Visual Table (3×3)", ""),
        ("insert:mermaid", "Insert Mermaid Diagram", ""),
        ("insert:math", "Insert LaTeX Math Block", ""),
    ];

    for &(id, label, hint) in commands {
        if q.is_empty() || label.to_lowercase().contains(&q) || id.contains(&q) {
            entries.push(PaletteEntry {
                id: id.to_string(),
                label: label.to_string(),
                hint: hint.to_string(),
                file_path: None,
            });
        }
    }
    entries
}

pub fn execute_palette_entry(app: &mut StudioApp, entry: &PaletteEntry) {
    app.active_modal = ActiveModal::None;
    if let Some(path) = &entry.file_path {
        let _ = app.open_file_path(path);
        return;
    }
    match entry.id.as_str() {
        "view:source" => app.set_view_mode(ViewMode::Source),
        "view:live" => app.set_view_mode(ViewMode::LivePreview),
        "view:reading" => app.set_view_mode(ViewMode::Reading),
        "view:split" => app.toggle_split_view(),
        "view:focus" => app.settings.focus_mode = !app.settings.focus_mode,
        "view:typewriter" => app.settings.typewriter_mode = !app.settings.typewriter_mode,
        "tab:new" => app.new_tab(),
        "sidebar:gallery" => {
            app.sidebar_open = true;
            app.sidebar_tab = SidebarTab::Gallery;
            app.refresh_workspace_indexes();
        }
        "sidebar:knowledge" => {
            app.sidebar_open = true;
            app.sidebar_tab = SidebarTab::Knowledge;
            app.refresh_workspace_indexes();
        }
        "modal:export" => {
            app.active_modal = ActiveModal::Export {
                selected_format: "html".to_string(),
                status: None,
            };
        }
        "modal:history" => app.open_history_modal(),
        "modal:settings" => app.active_modal = ActiveModal::Settings { tab: 0 },
        "theme:cycle" => app.cycle_theme_mode(),
        "insert:table" => app.format_active(marksi_core::smart_typing::FormatCommand::Table),
        "insert:mermaid" => {
            app.format_active(marksi_core::smart_typing::FormatCommand::MermaidBlock)
        }
        "insert:math" => app.format_active(marksi_core::smart_typing::FormatCommand::MathBlock),
        _ => {}
    }
}

pub fn render_command_palette(
    app: &StudioApp,
    query: &str,
    selected: usize,
    files_only: bool,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let entries = build_palette_entries(app, query, files_only);
    let sel_idx = selected.min(entries.len().saturating_sub(1));

    div()
        .id("command-palette-modal")
        .w(px(520.0))
        .max_h(px(460.0))
        .p(px(12.0))
        .rounded(px(12.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(pal.border)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(if files_only {
                            app.t("Quick Open File")
                        } else {
                            app.t("Command Palette")
                        }),
                )
                .child(div().text_xs().text_color(pal.fg_muted).child("ESC")),
        )
        .child(
            div()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(7.0))
                .bg(pal.bg)
                .border_1()
                .border_color(pal.accent)
                .text_xs()
                .text_color(if query.is_empty() {
                    pal.fg_muted
                } else {
                    pal.fg
                })
                .child(if query.is_empty() {
                    app.t("Type to filter commands or notes...")
                } else {
                    query.to_string()
                }),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .overflow_hidden()
                .children(entries.into_iter().take(12).enumerate().map(|(i, entry)| {
                    let is_sel = i == sel_idx;
                    let entry_clone = entry.clone();
                    div()
                        .id(("palette-row", i))
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .bg(if is_sel {
                            pal.accent_soft
                        } else {
                            pal.bg_elevated
                        })
                        .hover(|s| s.bg(pal.accent_soft))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            execute_palette_entry(this, &entry_clone);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(if is_sel { pal.accent } else { pal.fg })
                                .child(entry.label),
                        )
                        .child(div().text_xs().text_color(pal.fg_muted).child(entry.hint))
                })),
        )
}
