use std::path::PathBuf;

use gpui::{div, img, prelude::*, px, Context, FontWeight, IntoElement, ObjectFit, Window};
use marksi_core::gallery::build_image_markdown;

use crate::app_state::StudioApp;
use crate::tab_state::{GalleryFilter, InlinePrompt};
use crate::theme::StudioPalette;

pub fn render_gallery_panel(
    app: &StudioApp,
    pal: &StudioPalette,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let items = app.filtered_gallery_items();
    let orphan_count = app.gallery_items.iter().filter(|i| i.is_orphan()).count();
    let filter = app.gallery_filter;

    div()
        .id("gallery-panel")
        .size_full()
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .overflow_hidden()
        // Header + Refresh + Clean Orphans CTA
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg)
                        .child(format!(
                            "{} ({})",
                            app.t("Gallery"),
                            app.gallery_items.len()
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(4.0))
                        .when(orphan_count > 0, |el| {
                            el.child(
                                div()
                                    .id("gallery-clean-orphans")
                                    .px(px(7.0))
                                    .py(px(2.0))
                                    .rounded(px(5.0))
                                    .cursor_pointer()
                                    .bg(pal.danger)
                                    .text_xs()
                                    .text_color(pal.bg_elevated)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Ok(n) = this.cleanup_orphan_gallery() {
                                            this.status_toast = Some(format!(
                                                "Moved {n} orphan image(s) to Recycle Bin"
                                            ));
                                        }
                                        cx.notify();
                                    }))
                                    .child(format!("🗑 {orphan_count}")),
                            )
                        })
                        .child(
                            div()
                                .id("gallery-refresh-btn")
                                .px(px(6.0))
                                .py(px(2.0))
                                .rounded(px(5.0))
                                .cursor_pointer()
                                .bg(pal.badge_bg)
                                .text_xs()
                                .text_color(pal.fg_muted)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_workspace_indexes();
                                    cx.notify();
                                }))
                                .child("↻"),
                        ),
                ),
        )
        // Filter pills: All / Current Note / Orphan (未引用)
        .child(
            div()
                .flex()
                .gap(px(4.0))
                .child(filter_pill(
                    "gal-all",
                    app.t("All"),
                    filter == GalleryFilter::All,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.gallery_filter = GalleryFilter::All;
                        cx.notify();
                    }),
                ))
                .child(filter_pill(
                    "gal-cur",
                    app.t("In Note"),
                    filter == GalleryFilter::CurrentNote,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.gallery_filter = GalleryFilter::CurrentNote;
                        cx.notify();
                    }),
                ))
                .child(filter_pill(
                    "gal-orphan",
                    format!("{} ({orphan_count})", app.t("Orphans")),
                    filter == GalleryFilter::Orphan,
                    pal,
                    cx.listener(|this, _, _, cx| {
                        this.gallery_filter = GalleryFilter::Orphan;
                        cx.notify();
                    }),
                )),
        )
        // Image cards grid
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .overflow_hidden()
                .when(items.is_empty(), |el| {
                    el.child(
                        div()
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(pal.bg_elevated)
                            .border_1()
                            .border_color(pal.border)
                            .text_xs()
                            .text_color(pal.fg_muted)
                            .child(app.t("No images match this filter.")),
                    )
                })
                .children(items.into_iter().take(40).enumerate().map(|(i, item)| {
                    let safe_path = app.resolve_safe_local_image(&item.path);
                    let dim_str = match (item.width, item.height) {
                        (Some(w), Some(h)) => format!("{w}×{h}"),
                        _ => "image".to_string(),
                    };
                    let size_kb = (item.size as f64 / 1024.0).max(0.1);
                    let ref_count = item.references.len();
                    let is_orphan = item.is_orphan();
                    let item_lightbox = item.clone();
                    let item_name = item.name.clone();
                    let item_rel = item.relative_path.clone();
                    let item_path = PathBuf::from(&item.path);

                    div()
                        .id(("gallery-card", i))
                        .p(px(7.0))
                        .rounded(px(8.0))
                        .bg(pal.bg_elevated)
                        .border_1()
                        .border_color(if is_orphan { pal.danger } else { pal.border })
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .when_some(safe_path, |card, canon| {
                            card.child(
                                div()
                                    .id(("gallery-thumb", i))
                                    .w_full()
                                    .h(px(88.0))
                                    .rounded(px(5.0))
                                    .bg(pal.bg)
                                    .overflow_hidden()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_lightbox_for(&item_lightbox);
                                        cx.notify();
                                    }))
                                    .child(img(canon).size_full().object_fit(ObjectFit::Contain)),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(pal.fg)
                                        .max_w(px(135.0))
                                        .truncate()
                                        .child(item.name.clone()),
                                )
                                .child(
                                    div()
                                        .px(px(5.0))
                                        .rounded(px(8.0))
                                        .bg(if is_orphan {
                                            pal.danger
                                        } else {
                                            pal.accent_soft
                                        })
                                        .text_color(if is_orphan {
                                            pal.bg_elevated
                                        } else {
                                            pal.accent
                                        })
                                        .child(if is_orphan {
                                            app.t("Orphan")
                                        } else {
                                            format!("{ref_count} refs")
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .text_color(pal.fg_muted)
                                .child(format!("{dim_str} · {size_kb:.1} KB"))
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .id(("gallery-insert", i))
                                                .px(px(6.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .cursor_pointer()
                                                .bg(pal.accent_soft)
                                                .text_color(pal.accent)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let md =
                                                        build_image_markdown(&item_name, &item_rel);
                                                    this.active_tab_mut()
                                                        .buffer
                                                        .insert_at_all_cursors(&md);
                                                    cx.notify();
                                                }))
                                                .child(app.t("Insert")),
                                        )
                                        .child(
                                            div()
                                                .id(("gallery-rename", i))
                                                .px(px(6.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .cursor_pointer()
                                                .bg(pal.badge_bg)
                                                .text_color(pal.fg_muted)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let current = item_path
                                                        .file_name()
                                                        .map(|n| n.to_string_lossy().into_owned())
                                                        .unwrap_or_default();
                                                    this.inline_prompt =
                                                        InlinePrompt::RenameAsset {
                                                            target: item_path.clone(),
                                                            value: current,
                                                        };
                                                    this.sidebar_tab =
                                                        crate::tab_state::SidebarTab::Files;
                                                    cx.notify();
                                                }))
                                                .child("✎"),
                                        ),
                                ),
                        )
                })),
        )
}

fn filter_pill(
    id: &'static str,
    label: String,
    active: bool,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .text_xs()
        .bg(if active {
            pal.accent_soft
        } else {
            pal.badge_bg
        })
        .text_color(if active { pal.accent } else { pal.fg_muted })
        .on_click(on_click)
        .child(label)
}
