use std::ops::Range;

use gpui::{
    px, size, Bounds, ClipboardItem, Context, EntityInputHandler, Pixels, Point, UTF16Selection,
    Window,
};
use marksi_core::document::Selection;

use crate::app_state::StudioApp;
use crate::editor::state::FindFocusField;
use crate::theme::{
    CONTENT_WIDTH_MAX, CONTENT_WIDTH_MIN, EDITOR_FONT_SIZE_MAX, EDITOR_FONT_SIZE_MIN,
};

/// Full native IME (`EntityInputHandler`) implementation for Windows TSF /
/// Linux XIM/Wayland / macOS NSTextInputClient. Translates UTF-16 IME offsets
/// through `DocumentBuffer` without corrupting CJK multi-byte UTF-8 boundaries.
/// Also routes typing to the active Find/Replace field or Table cell draft when focused.
impl EntityInputHandler for StudioApp {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let tab = self.active_tab();
        let start_b = tab.buffer.utf16_to_byte(range_utf16.start);
        let end_b = tab.buffer.utf16_to_byte(range_utf16.end);
        let adj_start = tab.buffer.byte_to_utf16(start_b);
        let adj_end = tab.buffer.byte_to_utf16(end_b);
        *adjusted_range = Some(adj_start..adj_end);
        let full = tab.buffer.text();
        Some(full[start_b..end_b].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let tab = self.active_tab();
        let sel = tab.buffer.main_selection();
        let r = sel.range();
        let start = tab.buffer.byte_to_utf16(r.start);
        let end = tab.buffer.byte_to_utf16(r.end);
        Some(UTF16Selection {
            range: start..end,
            reversed: sel.head < sel.anchor,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        let tab = self.active_tab();
        let marked = tab.marked_range.as_ref()?;
        let start = tab.buffer.byte_to_utf16(marked.start);
        let end = tab.buffer.byte_to_utf16(marked.end);
        Some(start..end)
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.active_tab_mut().marked_range = None;
        cx.notify();
    }

    fn paste(&mut self, item: ClipboardItem, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = item.text() else {
            return;
        };
        match self.editor_ui.find_focus {
            FindFocusField::Search => {
                let tab = self.active_tab_mut();
                tab.find_query.push_str(&text);
                tab.recompute_find_matches();
                cx.notify();
                return;
            }
            FindFocusField::Replace => {
                self.active_tab_mut().replace_query.push_str(&text);
                cx.notify();
                return;
            }
            FindFocusField::None => {}
        }
        if self.active_tab().editing_cell.is_some() {
            if !self.settings.read_only_mode {
                self.active_tab_mut().table_cell_draft.push_str(&text);
                commit_table_cell_draft(self);
                cx.notify();
            }
            return;
        }
        self.smart_paste_text(&text, None);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Route into active Find/Replace panel input when focused.
        match self.editor_ui.find_focus {
            FindFocusField::Search => {
                let tab = self.active_tab_mut();
                tab.find_query.push_str(new_text);
                tab.recompute_find_matches();
                cx.notify();
                return;
            }
            FindFocusField::Replace => {
                self.active_tab_mut().replace_query.push_str(new_text);
                cx.notify();
                return;
            }
            FindFocusField::None => {}
        }

        if self.settings.read_only_mode {
            return;
        }

        // Route into active inline table cell editor when focused.
        if self.active_tab().editing_cell.is_some() {
            self.active_tab_mut().table_cell_draft.push_str(new_text);
            commit_table_cell_draft(self);
            cx.notify();
            return;
        }

        // Single typed non-IME character routes through smart typing (CJK smart quotes + auto-pair).
        if range_utf16.is_none()
            && self.active_tab().marked_range.is_none()
            && new_text.chars().count() == 1
        {
            if let Some(ch) = new_text.chars().next() {
                if !ch.is_control() {
                    self.type_char(ch, false);
                    cx.notify();
                    return;
                }
            }
        }

        let tab = self.active_tab_mut();
        let byte_range = match range_utf16 {
            Some(r) => tab.buffer.utf16_to_byte(r.start)..tab.buffer.utf16_to_byte(r.end),
            None => tab
                .marked_range
                .take()
                .unwrap_or_else(|| tab.buffer.main_selection().range()),
        };
        tab.marked_range = None;
        tab.buffer.replace_byte_range(byte_range, new_text);
        tab.sync_anchor_to_cursor();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.read_only_mode && self.editor_ui.find_focus == FindFocusField::None {
            return;
        }
        let tab = self.active_tab_mut();
        let byte_range = match range_utf16 {
            Some(r) => tab.buffer.utf16_to_byte(r.start)..tab.buffer.utf16_to_byte(r.end),
            None => tab
                .marked_range
                .clone()
                .unwrap_or_else(|| tab.buffer.main_selection().range()),
        };
        let insert_start = byte_range.start;
        tab.buffer.replace_byte_range(byte_range, new_text);
        let insert_end = insert_start + new_text.len();

        if new_text.is_empty() {
            tab.marked_range = None;
        } else {
            tab.marked_range = Some(insert_start..insert_end);
        }

        if let Some(sel_u16) = new_selected_range_utf16 {
            let base_u16 = tab.buffer.byte_to_utf16(insert_start);
            let a = tab.buffer.utf16_to_byte(base_u16 + sel_u16.start);
            let h = tab.buffer.utf16_to_byte(base_u16 + sel_u16.end);
            tab.buffer.set_selection(Selection { anchor: a, head: h });
        } else {
            tab.buffer.set_selection(Selection::caret(insert_end));
        }
        tab.sync_anchor_to_cursor();
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let tab = self.active_tab();
        let byte = tab.buffer.utf16_to_byte(range_utf16.start);
        let text = tab.buffer.text();
        let clamped = byte.min(text.len());
        let line_idx = text[..clamped].bytes().filter(|&b| b == b'\n').count();
        let line_start = text[..clamped].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let col_chars = text[line_start..clamped].chars().count();

        let zoom = self.settings.zoom_level;
        let base_px = (self.settings.editor_font_size as f32)
            .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
            * zoom;
        let line_h = base_px * 1.72;
        let char_w = base_px * 0.54;
        let col_w =
            (self.settings.content_width as f32).clamp(CONTENT_WIDTH_MIN, CONTENT_WIDTH_MAX) * zoom;
        let avail_w: f32 = element_bounds.size.width.into();
        let left_margin = ((avail_w - col_w).max(48.0) * 0.5) + 8.0;

        let x = element_bounds.origin.x + px(left_margin + col_chars as f32 * char_w);
        let y = element_bounds.origin.y + px(48.0 * zoom + line_idx as f32 * line_h);
        Some(Bounds::new(Point::new(x, y), size(px(2.0), px(line_h))))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let bounds = self.last_editor_bounds?;
        let zoom = self.settings.zoom_level;
        let base_px = (self.settings.editor_font_size as f32)
            .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX)
            * zoom;
        let line_h = base_px * 1.72;
        let char_w = base_px * 0.54;
        let col_w =
            (self.settings.content_width as f32).clamp(CONTENT_WIDTH_MIN, CONTENT_WIDTH_MAX) * zoom;
        let avail_w: f32 = bounds.size.width.into();
        let left_margin = ((avail_w - col_w).max(48.0) * 0.5) + 8.0;

        let rel_y: f32 = (point.y - bounds.origin.y).into();
        let target_line = ((rel_y - 48.0 * zoom).max(0.0) / line_h) as usize;
        let tab = self.active_tab();
        let text = tab.buffer.text();
        let mut offset = 0usize;
        for (idx, line) in text.split('\n').enumerate() {
            if idx == target_line {
                let rel_x: f32 = (point.x - bounds.origin.x).into();
                let col = ((rel_x - left_margin).max(0.0) / char_w) as usize;
                let byte_in_line = line
                    .char_indices()
                    .nth(col)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
                return Some(tab.buffer.byte_to_utf16(offset + byte_in_line));
            }
            offset = (offset + line.len() + 1).min(text.len());
        }
        Some(tab.buffer.byte_to_utf16(text.len()))
    }
}

/// Persists `table_cell_draft` back into the canonical GFM table Markdown.
pub fn commit_table_cell_draft(app: &mut StudioApp) {
    let tab = app.active_tab_mut();
    let Some(t_idx) = tab.active_table else {
        return;
    };
    let Some((row, col)) = tab.editing_cell else {
        return;
    };
    let draft = tab.table_cell_draft.clone();
    tab.mutate_table(t_idx, |table| {
        table.set_cell(row, col, draft);
    });
}
