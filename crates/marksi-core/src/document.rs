use std::ops::Range;

use ropey::Rope;
use serde::{Deserialize, Serialize};
use smallvec::{smallvec, SmallVec};

pub use crate::document_io::*;

pub const MAX_BINARY_EXPORT_BYTES: usize = 128 * 1024 * 1024;
const MAX_UNDO_ENTRIES: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineEnding {
    Lf,
    Crlf,
}

impl LineEnding {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::Crlf => "CRLF",
        }
    }

    pub fn from_label(label: &str) -> Self {
        if label.eq_ignore_ascii_case("CRLF") {
            Self::Crlf
        } else {
            Self::Lf
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentPayload {
    pub path: String,
    pub content: String,
    pub encoding: String,
    pub line_ending: LineEnding,
    pub has_bom: bool,
    pub had_errors: bool,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileMeta {
    pub path: String,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    pub fn caret(offset: usize) -> Self {
        Self {
            anchor: offset,
            head: offset,
        }
    }

    pub fn range(self) -> Range<usize> {
        if self.anchor <= self.head {
            self.anchor..self.head
        } else {
            self.head..self.anchor
        }
    }

    pub fn is_empty(self) -> bool {
        self.anchor == self.head
    }
}

#[derive(Debug, Clone)]
struct EditSnapshot {
    text: String,
    selections: SmallVec<[Selection; 1]>,
}

/// Rope-backed canonical Markdown buffer supporting O(log N) edits,
/// multi-cursor selections, UTF-16 offset conversion for OS IME handlers,
/// and coalesced undo/redo history.
#[derive(Debug, Clone)]
pub struct DocumentBuffer {
    rope: Rope,
    selections: SmallVec<[Selection; 1]>,
    undo_stack: Vec<EditSnapshot>,
    redo_stack: Vec<EditSnapshot>,
    revision: u64,
}

impl Default for DocumentBuffer {
    fn default() -> Self {
        Self::from_str("")
    }
}

impl DocumentBuffer {
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(text: &str) -> Self {
        Self {
            rope: Rope::from_str(&normalize_newlines(text)),
            selections: smallvec![Selection::caret(0)],
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            revision: 0,
        }
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    pub fn set_text(&mut self, text: &str) {
        self.rope = Rope::from_str(text);
        self.selections = smallvec![Selection::caret(0)];
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn len_lines(&self) -> usize {
        self.rope.len_lines()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }

    pub fn main_selection(&self) -> Selection {
        self.selections
            .first()
            .copied()
            .unwrap_or_else(|| Selection::caret(0))
    }

    pub fn set_selection(&mut self, selection: Selection) {
        let max = self.rope.len_bytes();
        let clamped = Selection {
            anchor: self.clamp_to_char_boundary(selection.anchor.min(max)),
            head: self.clamp_to_char_boundary(selection.head.min(max)),
        };
        self.selections = smallvec![clamped];
    }

    pub fn set_selections(&mut self, selections: impl IntoIterator<Item = Selection>) {
        let max = self.rope.len_bytes();
        let mut next: SmallVec<[Selection; 1]> = selections
            .into_iter()
            .map(|sel| Selection {
                anchor: self.clamp_to_char_boundary(sel.anchor.min(max)),
                head: self.clamp_to_char_boundary(sel.head.min(max)),
            })
            .collect();
        if next.is_empty() {
            next.push(Selection::caret(0));
        }
        self.selections = next;
    }

    pub fn add_cursor(&mut self, offset: usize) {
        let clamped = self.clamp_to_char_boundary(offset.min(self.rope.len_bytes()));
        if !self
            .selections
            .iter()
            .any(|sel| sel.is_empty() && sel.head == clamped)
        {
            self.selections.push(Selection::caret(clamped));
        }
    }

    pub fn line_col_of_byte(&self, byte_offset: usize) -> (usize, usize) {
        let offset = self.clamp_to_char_boundary(byte_offset.min(self.rope.len_bytes()));
        let char_idx = self.rope.byte_to_char(offset);
        let line_idx = self.rope.char_to_line(char_idx);
        let line_start_char = self.rope.line_to_char(line_idx);
        (line_idx + 1, char_idx.saturating_sub(line_start_char) + 1)
    }

    pub fn byte_of_line(&self, one_based_line: usize) -> usize {
        let idx = one_based_line
            .saturating_sub(1)
            .min(self.rope.len_lines().saturating_sub(1));
        self.rope.line_to_byte(idx)
    }

    pub fn byte_to_utf16(&self, byte_offset: usize) -> usize {
        let offset = self.clamp_to_char_boundary(byte_offset.min(self.rope.len_bytes()));
        let char_idx = self.rope.byte_to_char(offset);
        self.rope.char_to_utf16_cu(char_idx)
    }

    pub fn utf16_to_byte(&self, utf16_offset: usize) -> usize {
        let clamped = utf16_offset.min(self.rope.len_utf16_cu());
        let char_idx = self.rope.utf16_cu_to_char(clamped);
        self.rope.char_to_byte(char_idx)
    }

    pub fn byte_range_to_utf16(&self, range: Range<usize>) -> Range<usize> {
        self.byte_to_utf16(range.start)..self.byte_to_utf16(range.end)
    }

    pub fn utf16_range_to_byte(&self, range: Range<usize>) -> Range<usize> {
        self.utf16_to_byte(range.start)..self.utf16_to_byte(range.end)
    }

    pub fn clamp_to_char_boundary(&self, byte_offset: usize) -> usize {
        let max = self.rope.len_bytes();
        let mut idx = byte_offset.min(max);
        while idx > 0 && !self.rope.try_byte_to_char(idx).is_ok() {
            idx -= 1;
        }
        idx
    }

    fn push_undo_snapshot(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_ENTRIES {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(EditSnapshot {
            text: self.rope.to_string(),
            selections: self.selections.clone(),
        });
        self.redo_stack.clear();
    }

    /// Replaces a single byte range as one undoable edit.
    pub fn replace_byte_range(&mut self, range: Range<usize>, replacement: &str) {
        let start = self.clamp_to_char_boundary(range.start.min(self.rope.len_bytes()));
        let end = self.clamp_to_char_boundary(range.end.max(start).min(self.rope.len_bytes()));
        let clean = normalize_newlines(replacement);
        self.push_undo_snapshot();
        let start_char = self.rope.byte_to_char(start);
        let end_char = self.rope.byte_to_char(end);
        self.rope.remove(start_char..end_char);
        self.rope.insert(start_char, &clean);
        let new_caret = start + clean.len();
        self.selections = smallvec![Selection::caret(new_caret)];
        self.revision = self.revision.wrapping_add(1);
    }

    /// Applies multiple non-overlapping edits atomically (sorted from highest
    /// offset to lowest) as a single undoable transaction, updating all cursors.
    pub fn apply_multi_edits(&mut self, edits: &[(Range<usize>, String)]) {
        if edits.is_empty() {
            return;
        }
        self.push_undo_snapshot();
        let mut indexed: Vec<(usize, Range<usize>, String)> = edits
            .iter()
            .enumerate()
            .map(|(idx, (range, text))| {
                let start = self.clamp_to_char_boundary(range.start.min(self.rope.len_bytes()));
                let end =
                    self.clamp_to_char_boundary(range.end.max(start).min(self.rope.len_bytes()));
                (idx, start..end, normalize_newlines(text))
            })
            .collect();
        indexed.sort_by(|a, b| {
            b.1.start
                .cmp(&a.1.start)
                .then_with(|| b.1.end.cmp(&a.1.end))
        });

        let mut deltas: Vec<(usize, isize)> = Vec::with_capacity(indexed.len());
        let mut new_positions: Vec<(usize, usize)> = Vec::with_capacity(indexed.len());

        for (orig_idx, range, text) in indexed {
            let start_char = self.rope.byte_to_char(range.start);
            let end_char = self.rope.byte_to_char(range.end);
            self.rope.remove(start_char..end_char);
            self.rope.insert(start_char, &text);
            let old_len = range.end.saturating_sub(range.start) as isize;
            let delta = text.len() as isize - old_len;
            deltas.push((range.start, delta));
            new_positions.push((orig_idx, range.start + text.len()));
        }

        // Shift positions for earlier edits affected by later-applied lower-offset edits.
        new_positions.sort_by_key(|(idx, _)| *idx);
        let mut next_selections: SmallVec<[Selection; 1]> = SmallVec::new();
        for (_, mut pos) in new_positions {
            for &(edit_start, delta) in &deltas {
                if edit_start < pos {
                    pos = (pos as isize + delta).max(0) as usize;
                }
            }
            next_selections.push(Selection::caret(self.clamp_to_char_boundary(pos)));
        }
        if !next_selections.is_empty() {
            self.selections = next_selections;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn insert_at_all_cursors(&mut self, text: &str) {
        let edits: Vec<(Range<usize>, String)> = self
            .selections
            .iter()
            .map(|sel| (sel.range(), text.to_string()))
            .collect();
        self.apply_multi_edits(&edits);
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(EditSnapshot {
            text: self.rope.to_string(),
            selections: self.selections.clone(),
        });
        self.rope = Rope::from_str(&prev.text);
        self.selections = prev.selections;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(EditSnapshot {
            text: self.rope.to_string(),
            selections: self.selections.clone(),
        });
        self.rope = Rope::from_str(&next.text);
        self.selections = next.selections;
        self.revision = self.revision.wrapping_add(1);
        true
    }
}
