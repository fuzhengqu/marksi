use gpui::{px, Pixels, Point};
use marksi_core::document::Selection;

use crate::app_state::StudioApp;
use crate::editor::EditorUiState;
use crate::tab_state::ViewMode;
use crate::theme::{EDITOR_FONT_SIZE_MAX, EDITOR_FONT_SIZE_MIN};

/// Produces a negative Y scroll offset that places `line_1based` near the top
/// of the scrolling surface. Clamped at zero for the first lines.
pub fn line_scroll_offset(
    line_1based: usize,
    line_height_px: f32,
    top_pad_px: f32,
) -> Point<Pixels> {
    if line_1based <= 1 {
        return Point::new(px(0.0), px(0.0));
    }
    let line = line_1based as f32;
    let top = top_pad_px + (line - 1.0) * line_height_px;
    let offset = (top - line_height_px * 0.25).max(0.0);
    Point::new(px(0.0), px(-offset))
}

impl EditorUiState {
    /// Applies a line-based scroll anchor to the handle that owns `mode`.
    /// Source and Live Preview share `editor_scroll`; Reading has its own.
    pub fn scroll_to_line(
        &mut self,
        mode: ViewMode,
        line_1based: usize,
        line_height_px: f32,
        zoom: f32,
    ) {
        let (handle, top_pad) = match mode {
            ViewMode::Reading => (&self.reading_scroll, 50.0 * zoom),
            ViewMode::Source | ViewMode::LivePreview => (&self.editor_scroll, 48.0 * zoom),
        };
        handle.set_offset(line_scroll_offset(line_1based, line_height_px, top_pad));
    }
}

/// Current Source/Live Preview line height in device-independent pixels.
pub fn editor_line_height(app: &StudioApp) -> f32 {
    let base = (app.settings.editor_font_size as f32)
        .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
        * app.settings.zoom_level;
    base * 1.72
}

/// Consumes `DocTab::scroll_anchor_line` into the active view's scroll handle.
pub fn scroll_to_anchor(app: &mut StudioApp) {
    let mode = app.view_mode;
    let line = app.active_tab().scroll_anchor_line;
    let line_height = editor_line_height(app);
    let zoom = app.settings.zoom_level;
    app.editor_ui.scroll_to_line(mode, line, line_height, zoom);
}

/// Moves the caret to a 1-based line and scrolls the active view to it.
pub fn jump_to_line_and_scroll(app: &mut StudioApp, line: usize) {
    app.doc_mut().jump_to_line(line);
    scroll_to_anchor(app);
}

/// Advances the active find match and scrolls the active view to the match line.
pub fn jump_find_match_and_scroll(app: &mut StudioApp, forward: bool) {
    app.active_tab_mut().jump_find_match(forward);
    scroll_to_anchor(app);
}

impl StudioApp {
    /// Clicking a rendered Live Preview block activates the raw source at that
    /// line. The viewport offset is preserved (and typewriter mode does not
    /// recenter) so the block does not jump to the start of the viewport.
    pub fn activate_live_line(&mut self, line_no: usize, byte_offset: usize) {
        let preserved = self.editor_ui.editor_scroll.offset();
        {
            let tab = self.active_tab_mut();
            tab.buffer.set_selection(Selection::caret(byte_offset));
            tab.scroll_anchor_line = line_no;
        }
        self.editor_ui.last_cursor_line = line_no;
        self.editor_ui.editor_scroll.set_offset(preserved);
    }
}
