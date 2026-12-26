use std::ops::Range;

use gpui::{
    px, size, Bounds, ClipboardItem, Context, EntityInputHandler, Pixels, Point, UTF16Selection,
    Window,
};
use marksi_core::document::Selection;

use crate::app_state::StudioApp;

/// Full native IME (`EntityInputHandler`) implementation for Windows TSF /
/// Linux XIM/Wayland / macOS NSTextInputClient. Translates UTF-16 IME offsets
/// through `DocumentBuffer` without corrupting CJK multi-byte UTF-8 boundaries.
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
        if let Some(text) = item.text() {
            self.smart_paste_text(&text, None);
            cx.notify();
        }
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.read_only_mode {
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
        if self.settings.read_only_mode {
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

        let line_h = 26.0 * self.settings.zoom_level;
        let char_w = 8.5 * self.settings.zoom_level;
        let x = element_bounds.origin.x + px(48.0 + col_chars as f32 * char_w);
        let y = element_bounds.origin.y + px(24.0 + line_idx as f32 * line_h);
        Some(Bounds::new(Point::new(x, y), size(px(2.0), px(line_h))))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let bounds = self.last_editor_bounds?;
        let line_h = 26.0 * self.settings.zoom_level;
        let rel_y: f32 = (point.y - bounds.origin.y).into();
        let target_line = ((rel_y - 24.0).max(0.0) / line_h) as usize;
        let tab = self.active_tab();
        let text = tab.buffer.text();
        let mut offset = 0usize;
        for (idx, line) in text.split('\n').enumerate() {
            if idx == target_line {
                let rel_x: f32 = (point.x - bounds.origin.x).into();
                let col = ((rel_x - 48.0).max(0.0) / (8.5 * self.settings.zoom_level)) as usize;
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
