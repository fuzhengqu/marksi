pub mod code_cards;
pub mod find_panel;
pub mod footnotes_parse;
pub mod highlight;
pub mod image_attrs;
pub mod inline_parse;
pub mod inline_render;
pub mod input;
pub mod live_blocks;
pub mod live_rows;
pub mod live_view;
pub mod markdown_parse;
pub mod overlays;
pub mod reading_blocks;
pub mod reading_parts;
pub mod reading_view;
pub mod scroll;
pub mod source_view;
pub mod state;
pub mod syntax;
pub mod table_editor;
pub mod view_cache;

pub use state::{EditorUiState, FindFocusField};

use gpui::{
    canvas, div, prelude::*, Context, ElementInputHandler, ExternalPaths, IntoElement,
    KeyDownEvent, Window,
};

use crate::app_state::StudioApp;
use crate::editor::find_panel::render_find_panel;
use crate::editor::input::commit_table_cell_draft;
use crate::editor::live_view::render_live_view;
use crate::editor::overlays::render_emoji_popup;
use crate::editor::reading_view::render_reading_view;
use crate::editor::source_view::render_source_view;
use crate::tab_state::{ToastTone, ViewMode};
use crate::theme::{StudioPalette, EDITOR_FONT_SIZE_MAX, EDITOR_FONT_SIZE_MIN};

/// Renders the primary writing/reading surface 1:1 with `main` (`EditorPane` + `PreviewPane`):
/// - Single centered writing column (`content_width`, default 860px)
/// - Sticky CodeMirror-style Find/Replace bar when opened (`Ctrl+F` / `Ctrl+H`)
/// - Three view modes: Source, Live Preview (default), Reading View
/// - Native CJK IME (`ElementInputHandler`), batch drag-drop images/files,
///   Typewriter auto-centering, and optional `:emoji:` autocomplete tooltip.
pub fn render_editor_area(
    app: &mut StudioApp,
    pal: &StudioPalette,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let doc_id = app.active_tab().id;
    app.editor_ui.reset_for_document(doc_id);

    // Apply Typewriter vertical centering when enabled in Source / Live Preview.
    let mode = app.view_mode;
    if mode != ViewMode::Reading && app.settings.typewriter_mode {
        let (active_line, _) = app.active_tab().active_line_col();
        let zoom = app.settings.zoom_level;
        let base_px = (app.settings.editor_font_size as f32)
            .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
            * zoom;
        app.editor_ui
            .center_line_if_needed(active_line, base_px * 1.72, true);
    }

    let find_bar = if mode != ViewMode::Reading {
        render_find_panel(app, pal, cx)
    } else {
        None
    };

    let surface = match mode {
        ViewMode::Source => render_source_view(app, pal, cx).into_any_element(),
        ViewMode::LivePreview => render_live_view(app, pal, cx),
        ViewMode::Reading => render_reading_view(app, pal, cx),
    };

    let emoji_popup = if mode != ViewMode::Reading {
        render_emoji_popup(app, pal, cx)
    } else {
        None
    };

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
        .flex()
        .flex_col()
        // Batch drag-drop handler importing ALL dropped images (or opening dropped doc/folder)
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
                if this.settings.read_only_mode {
                    let msg =
                        this.t("Read-only mode is on. Turn it off from the View menu to edit.");
                    this.show_toast(msg, ToastTone::Info, cx);
                    cx.notify();
                    return;
                }
                match this.import_dropped_images(&image_paths) {
                    Ok(n) => {
                        let name = image_paths
                            .first()
                            .and_then(|p| p.file_name())
                            .map(|f| f.to_string_lossy().into_owned())
                            .unwrap_or_else(|| format!("{n} images"));
                        let msg = this.t_args("Inserted image {name}", &[("name", name)]);
                        this.show_toast(msg, ToastTone::Success, cx);
                    }
                    Err(e) => {
                        this.show_toast(e, ToastTone::Error, cx);
                    }
                }
            } else if let Some(first) = paths.first() {
                if let Err(e) = this.open_target(first) {
                    this.show_toast(e, ToastTone::Error, cx);
                }
            }
            cx.notify();
        }))
        // Invisible full-bleed canvas registering native CJK IME `ElementInputHandler`
        .child(
            canvas(
                move |bounds, _window, cx| {
                    entity_handle.update(cx, |this, _| {
                        this.last_editor_bounds = Some(bounds);
                        let h: f32 = bounds.size.height.into();
                        if h > 100.0 {
                            this.editor_ui.cached_viewport_height = h;
                        }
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
        // Sticky CodeMirror-style Find & Replace panel
        .when_some(find_bar, |col, bar| col.child(bar))
        // Writing / Reading surface
        .child(
            div()
                .id("pane-primary")
                .flex_1()
                .w_full()
                .min_h_0()
                .overflow_hidden()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.active_menu = None;
                    this.editor_ui.dismiss_image_context_menu();
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }))
                .child(surface),
        )
        // Compact `:emoji:` autocomplete tooltip
        .when_some(emoji_popup, |el, menu| {
            el.child(
                div()
                    .absolute()
                    .top(gpui::px(88.0))
                    .left(gpui::px(72.0))
                    .child(menu),
            )
        })
}

/// Optional keyboard handler for Find/Replace inputs, inline Table cell editing,
/// and image context menu dismissal. Returns `true` if handled.
pub fn handle_editor_key_down(
    app: &mut StudioApp,
    event: &KeyDownEvent,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> bool {
    let key = event.keystroke.key.as_str();
    let mods = &event.keystroke.modifiers;

    // Escape closes image context menu, active table cell edit, or Find panel.
    if key == "escape" {
        if app.editor_ui.image_context_menu.is_some() {
            app.editor_ui.dismiss_image_context_menu();
            cx.notify();
            return true;
        }
        if app.active_tab().editing_cell.is_some() {
            let t = app.active_tab_mut();
            t.editing_cell = None;
            t.active_table = None;
            cx.notify();
            return true;
        }
        if app.active_tab().find_open {
            let t = app.active_tab_mut();
            t.find_open = false;
            t.replace_open = false;
            app.editor_ui.find_focus = FindFocusField::None;
            cx.notify();
            return true;
        }
        return false;
    }

    // Find / Replace input editing (Backspace, Enter, Shift+Enter, Tab)
    if app.editor_ui.find_focus != FindFocusField::None {
        match key {
            "backspace" => {
                match app.editor_ui.find_focus {
                    FindFocusField::Search => {
                        let t = app.active_tab_mut();
                        t.find_query.pop();
                        t.recompute_find_matches();
                    }
                    FindFocusField::Replace => {
                        app.active_tab_mut().replace_query.pop();
                    }
                    FindFocusField::None => {}
                }
                cx.notify();
                return true;
            }
            "enter" => {
                match app.editor_ui.find_focus {
                    FindFocusField::Search => {
                        crate::editor::scroll::jump_find_match_and_scroll(app, !mods.shift);
                    }
                    FindFocusField::Replace => {
                        if !app.settings.read_only_mode {
                            app.active_tab_mut().replace_current_match();
                        }
                    }
                    FindFocusField::None => {}
                }
                cx.notify();
                return true;
            }
            "tab" if app.active_tab().replace_open => {
                app.editor_ui.find_focus = match app.editor_ui.find_focus {
                    FindFocusField::Search => FindFocusField::Replace,
                    _ => FindFocusField::Search,
                };
                cx.notify();
                return true;
            }
            _ => {}
        }
        return false;
    }

    // Inline table cell navigation (Backspace, Enter, Tab)
    if let Some((row, col)) = app.active_tab().editing_cell {
        match key {
            "backspace" if !app.settings.read_only_mode => {
                app.active_tab_mut().table_cell_draft.pop();
                commit_table_cell_draft(app);
                cx.notify();
                return true;
            }
            "enter" => {
                commit_table_cell_draft(app);
                app.active_tab_mut().editing_cell = None;
                cx.notify();
                return true;
            }
            "tab" => {
                commit_table_cell_draft(app);
                let t_idx = app.active_tab().active_table.unwrap_or(0);
                let tables =
                    marksi_core::table_model::parse_tables(&app.active_tab().buffer.text());
                if let Some(table) = tables.get(t_idx) {
                    let cols = table.col_count().max(1);
                    let total_rows = table.total_rows().max(1);
                    let (next_r, next_c) = if mods.shift {
                        if col > 0 {
                            (row, col - 1)
                        } else if row > 0 {
                            (row - 1, cols - 1)
                        } else {
                            (row, col)
                        }
                    } else if col + 1 < cols {
                        (row, col + 1)
                    } else if row + 1 < total_rows {
                        (row + 1, 0)
                    } else {
                        (row, col)
                    };
                    let next_draft = table.cell(next_r, next_c).to_string();
                    let t = app.active_tab_mut();
                    t.editing_cell = Some((next_r, next_c));
                    t.table_cell_draft = next_draft;
                    cx.notify();
                }
                return true;
            }
            _ => {}
        }
    }

    false
}
