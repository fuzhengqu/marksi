pub mod input;
pub mod live_blocks;
pub mod live_view;
pub mod overlays;
pub mod source_view;
pub mod table_editor;

use gpui::{
    canvas, div, prelude::*, px, Context, ElementInputHandler, ExternalPaths, IntoElement, Window,
};

use crate::app_state::StudioApp;
use crate::editor::live_view::render_live_or_reading;
use crate::editor::overlays::{render_completion_popup, render_selection_bubble};
use crate::editor::source_view::render_source_view;
use crate::tab_state::{PaneId, ViewMode};
use crate::theme::StudioPalette;

/// Renders the primary editor canvas (or Left/Right Split View), wiring native
/// IME `ElementInputHandler`, batch multi-file `ExternalPaths` drag-drop,
/// floating selection bubble toolbar, and `/` / `[[` / `#` / `:` popups.
pub fn render_editor_area(
    app: &mut StudioApp,
    pal: &StudioPalette,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let primary_idx = app.active_tab_idx.min(app.tabs.len().saturating_sub(1));
    let split = app.split_enabled;
    let secondary_idx = app
        .secondary_tab_idx
        .unwrap_or(primary_idx)
        .min(app.tabs.len().saturating_sub(1));
    let mode = app.view_mode;

    let primary_view = match mode {
        ViewMode::Source => render_source_view(app, primary_idx, pal, cx).into_any_element(),
        ViewMode::LivePreview => {
            render_live_or_reading(app, primary_idx, false, pal, cx).into_any_element()
        }
        ViewMode::Reading => {
            render_live_or_reading(app, primary_idx, true, pal, cx).into_any_element()
        }
    };

    let secondary_view = if split {
        Some(match mode {
            ViewMode::Source => {
                render_live_or_reading(app, secondary_idx, false, pal, cx).into_any_element()
            }
            ViewMode::LivePreview | ViewMode::Reading => {
                render_source_view(app, secondary_idx, pal, cx).into_any_element()
            }
        })
    } else {
        None
    };

    let bubble = render_selection_bubble(app, pal, cx);
    let completion = render_completion_popup(app, pal, cx);

    let entity_handle = cx.entity();
    let editor_focus = app.editor_focus.clone();

    div()
        .id("marksi-editor-surface")
        .key_context("MarksiEditor")
        .track_focus(&app.editor_focus)
        .relative()
        .flex_1()
        .h_full()
        .bg(pal.bg)
        .overflow_hidden()
        // Batch drag-drop handler importing ALL dropped images (fixing legacy paths[0] bug)
        .on_drop(cx.listener(|this, dropped: &ExternalPaths, _, cx| {
            let paths = dropped.paths();
            if paths.is_empty() {
                return;
            }
            let image_paths: Vec<_> = paths
                .iter()
                .filter(|p| marksi_core::gallery::is_image_path(p))
                .cloned()
                .collect();
            if !image_paths.is_empty() {
                match this.import_dropped_images(&image_paths) {
                    Ok(n) => {
                        this.status_toast = Some(format!("Imported {n} image(s)"));
                    }
                    Err(e) => {
                        this.status_toast = Some(e);
                    }
                }
            } else if let Some(first) = paths.first() {
                let _ = this.open_file_path(first);
            }
            cx.notify();
        }))
        // Invisible full-bleed canvas registering native CJK IME `ElementInputHandler`
        .child(
            canvas(
                move |bounds, _window, cx| {
                    entity_handle.update(cx, |this, _| {
                        this.last_editor_bounds = Some(bounds);
                    });
                    bounds
                },
                {
                    let entity_for_paint = cx.entity();
                    move |bounds, _, window, cx| {
                        window.handle_input(
                            &editor_focus,
                            ElementInputHandler::new(bounds, entity_for_paint),
                            cx,
                        );
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
        // Primary + optional Split Secondary panes
        .child(
            div()
                .size_full()
                .flex()
                .child(
                    div()
                        .id("pane-primary")
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.active_pane = PaneId::Primary;
                            this.active_menu = None;
                            this.editor_focus.focus(window, cx);
                            cx.notify();
                        }))
                        .child(primary_view),
                )
                .when_some(secondary_view, |row, sec| {
                    row.child(div().w(px(1.0)).h_full().bg(pal.border)).child(
                        div()
                            .id("pane-secondary")
                            .flex_1()
                            .h_full()
                            .overflow_hidden()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.active_pane = PaneId::Secondary;
                                this.active_menu = None;
                                this.editor_focus.focus(window, cx);
                                cx.notify();
                            }))
                            .child(sec),
                    )
                }),
        )
        // Floating Selection Bubble Toolbar
        .when_some(bubble, |el, toolbar| {
            el.child(
                div()
                    .absolute()
                    .top(px(10.0))
                    .right(px(20.0))
                    .child(toolbar),
            )
        })
        // Floating `/` Slash / `[[` WikiLink / `#` Tag / `:` Emoji completion menu
        .when_some(completion, |el, menu| {
            el.child(div().absolute().top(px(52.0)).left(px(48.0)).child(menu))
        })
}
