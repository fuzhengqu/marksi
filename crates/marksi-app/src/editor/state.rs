use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{px, Pixels, Point, ScrollHandle};

use crate::editor::view_cache::ViewParseCache;

/// Identifies which text field in the CodeMirror-style search panel currently
/// accepts keyboard/IME input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindFocusField {
    None,
    Search,
    Replace,
}

/// Active right-click context menu for a loaded image in Reading view
/// (matches `main:src/components/PreviewPane.tsx` `ImageContextMenu`).
#[derive(Debug, Clone, PartialEq)]
pub struct ImageContextMenuState {
    pub position: Point<Pixels>,
    pub path: PathBuf,
    pub display_path: String,
    pub alt: String,
    pub image_index: usize,
    pub width: u32,
    pub height: u32,
    pub fit: Option<String>,
}

/// Self-contained editor-surface UI state (scroll handles, collapsible Mermaid
/// source disclosures in Reading view, 500k-char large-preview gate, copy
/// button feedback, find/replace panel focus, and Reading-view image menu).
#[derive(Debug, Clone)]
pub struct EditorUiState {
    pub editor_scroll: ScrollHandle,
    pub reading_scroll: ScrollHandle,
    pub expanded_mermaid_sources: HashSet<usize>,
    pub confirmed_large_preview: bool,
    pub find_focus: FindFocusField,
    pub copied_key: Option<String>,
    pub image_context_menu: Option<ImageContextMenuState>,
    pub last_doc_key: u64,
    pub last_cursor_line: usize,
    pub cached_viewport_height: f32,
    /// `(doc_id, buffer_revision, text)` snapshot reused across frames until
    /// the document actually changes.
    pub source_cache: Option<(u64, u64, Rc<str>)>,
    /// `(doc_id, buffer_revision, parsed)` markdown artifacts for the views.
    pub parse_cache: Option<(u64, u64, Rc<ViewParseCache>)>,
}

impl Default for EditorUiState {
    fn default() -> Self {
        Self {
            editor_scroll: ScrollHandle::new(),
            reading_scroll: ScrollHandle::new(),
            expanded_mermaid_sources: HashSet::new(),
            confirmed_large_preview: false,
            find_focus: FindFocusField::None,
            copied_key: None,
            image_context_menu: None,
            last_doc_key: 0,
            last_cursor_line: 1,
            cached_viewport_height: 700.0,
            source_cache: None,
            parse_cache: None,
        }
    }
}

impl EditorUiState {
    pub fn reset_for_document(&mut self, doc_key: u64) {
        if self.last_doc_key != doc_key {
            self.last_doc_key = doc_key;
            self.expanded_mermaid_sources.clear();
            self.confirmed_large_preview = false;
            self.image_context_menu = None;
            self.copied_key = None;
            self.last_cursor_line = 1;
        }
    }

    pub fn toggle_mermaid_source(&mut self, start_line: usize) {
        if !self.expanded_mermaid_sources.remove(&start_line) {
            self.expanded_mermaid_sources.insert(start_line);
        }
    }

    pub fn open_image_context_menu(&mut self, state: ImageContextMenuState) {
        self.image_context_menu = Some(state);
    }

    pub fn dismiss_image_context_menu(&mut self) {
        self.image_context_menu = None;
    }

    /// Computes a clamped screen-safe origin for the 228x280 image context menu.
    pub fn clamp_menu_origin(pos: Point<Pixels>, win_w: f32, win_h: f32) -> Point<Pixels> {
        let raw_x: f32 = pos.x.into();
        let raw_y: f32 = pos.y.into();
        let x = raw_x.clamp(8.0, (win_w - 236.0).max(8.0));
        let y = raw_y.clamp(8.0, (win_h - 308.0).max(8.0));
        Point::new(px(x), px(y))
    }

    /// Typewriter mode helper: vertically centers `line_no` in `editor_scroll`
    /// without inserting artificial whitespace.
    pub fn center_line_if_needed(&mut self, line_no: usize, line_height_px: f32, active: bool) {
        if !active || line_no == self.last_cursor_line {
            return;
        }
        self.last_cursor_line = line_no;
        let line_top = 48.0 + (line_no.saturating_sub(1) as f32) * line_height_px;
        let target_y = (line_top - self.cached_viewport_height * 0.45).max(0.0);
        self.editor_scroll
            .set_offset(Point::new(px(0.0), px(-target_y)));
    }
}
