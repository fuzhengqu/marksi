use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;

use marksi_core::document::{DocumentBuffer, LineEnding, Selection};
use marksi_core::markdown::{compute_text_stats, extract_outline, OutlineItem, TextStats};
use marksi_core::table_model::{parse_tables, ColumnAlign, TableModel};
use regex::RegexBuilder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Source,
    LivePreview,
    Reading,
}

impl ViewMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Source => Self::LivePreview,
            Self::LivePreview => Self::Reading,
            Self::Reading => Self::Source,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    Files,
    Outline,
    Search,
    Knowledge,
    Gallery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GalleryFilter {
    All,
    CurrentNote,
    Orphan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSection {
    File,
    Edit,
    Paragraph,
    Format,
    View,
    Themes,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneId {
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightboxState {
    pub path: PathBuf,
    pub relative_path: String,
    pub name: String,
    pub size: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub zoom: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActiveModal {
    None,
    CommandPalette {
        query: String,
        selected: usize,
        files_only: bool,
    },
    Lightbox(LightboxState),
    Export {
        selected_format: String,
        status: Option<String>,
    },
    History {
        selected_idx: usize,
    },
    Settings {
        tab: usize,
    },
    About {
        update_status: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlinePrompt {
    None,
    NewNote { value: String },
    NewFolder { value: String },
    RenameFile { target: PathBuf, value: String },
    RenameAsset { target: PathBuf, value: String },
}

#[derive(Debug, Clone)]
pub struct DocTab {
    pub id: u64,
    pub title: String,
    pub path: Option<PathBuf>,
    pub buffer: DocumentBuffer,
    pub saved_revision: u64,
    pub encoding: String,
    pub line_ending: LineEnding,
    pub has_bom: bool,
    pub pinned: bool,
    pub scroll_anchor_line: usize,
    pub marked_range: Option<Range<usize>>,
    pub folded_lines: HashSet<usize>,
    pub active_table: Option<usize>,
    pub editing_cell: Option<(usize, usize)>,
    pub table_cell_draft: String,
    pub find_open: bool,
    pub replace_open: bool,
    pub find_query: String,
    pub replace_query: String,
    pub find_case: bool,
    pub find_regex: bool,
    pub find_matches: Vec<Range<usize>>,
    pub active_match: usize,
}

impl DocTab {
    pub fn untitled(id: u64, title: impl Into<String>, content: &str) -> Self {
        Self {
            id,
            title: title.into(),
            path: None,
            buffer: DocumentBuffer::from_str(content),
            saved_revision: 0,
            encoding: "UTF-8".to_string(),
            line_ending: LineEnding::Lf,
            has_bom: false,
            pinned: false,
            scroll_anchor_line: 1,
            marked_range: None,
            folded_lines: HashSet::new(),
            active_table: None,
            editing_cell: None,
            table_cell_draft: String::new(),
            find_open: false,
            replace_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_case: false,
            find_regex: false,
            find_matches: Vec::new(),
            active_match: 0,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.buffer.revision() != self.saved_revision
    }

    pub fn mark_saved(&mut self) {
        self.saved_revision = self.buffer.revision();
    }

    pub fn text(&self) -> String {
        self.buffer.text()
    }

    /// 1-based `(line, col_chars)` of the primary cursor.
    pub fn active_line_col(&self) -> (usize, usize) {
        let head = self.buffer.main_selection().head;
        let text = self.buffer.text();
        let clamped = head.min(text.len());
        let line = text[..clamped].bytes().filter(|&b| b == b'\n').count() + 1;
        let line_start = text[..clamped].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let col = text[line_start..clamped].chars().count() + 1;
        (line, col)
    }

    /// Keeps `scroll_anchor_line` aligned with the active cursor line so switching
    /// Source <-> Live Preview <-> Reading preserves the exact reading block.
    pub fn sync_anchor_to_cursor(&mut self) {
        let (line, _) = self.active_line_col();
        self.scroll_anchor_line = line.max(1);
    }

    pub fn jump_to_line(&mut self, line_1based: usize) {
        let target_line = line_1based.max(1);
        let text = self.buffer.text();
        let mut offset = 0usize;
        for (idx, line) in text.split('\n').enumerate() {
            if idx + 1 == target_line {
                break;
            }
            offset = (offset + line.len() + 1).min(text.len());
        }
        self.buffer.set_selection(Selection::caret(offset));
        self.scroll_anchor_line = target_line;
    }

    pub fn full_stats(&self) -> TextStats {
        compute_text_stats(&self.buffer.text())
    }

    pub fn selected_stats(&self) -> Option<TextStats> {
        let sel = self.buffer.main_selection();
        if sel.is_empty() {
            return None;
        }
        let text = self.buffer.text();
        let r = sel.range();
        if r.end <= text.len() && text.is_char_boundary(r.start) && text.is_char_boundary(r.end) {
            Some(compute_text_stats(&text[r]))
        } else {
            None
        }
    }

    pub fn outline(&self, strict_mode: bool) -> Vec<OutlineItem> {
        extract_outline(&self.buffer.text(), strict_mode)
    }

    pub fn recompute_find_matches(&mut self) {
        self.find_matches.clear();
        if self.find_query.is_empty() {
            self.active_match = 0;
            return;
        }
        let source = self.buffer.text();
        let pat = if self.find_regex {
            self.find_query.clone()
        } else {
            regex::escape(&self.find_query)
        };
        if let Ok(re) = RegexBuilder::new(&pat)
            .case_insensitive(!self.find_case)
            .unicode(true)
            .build()
        {
            for m in re.find_iter(&source).take(2000) {
                self.find_matches.push(m.start()..m.end());
            }
        }
        if self.active_match >= self.find_matches.len() {
            self.active_match = 0;
        }
    }

    pub fn jump_find_match(&mut self, forward: bool) {
        if self.find_matches.is_empty() {
            return;
        }
        self.active_match = if forward {
            (self.active_match + 1) % self.find_matches.len()
        } else if self.active_match == 0 {
            self.find_matches.len() - 1
        } else {
            self.active_match - 1
        };
        let r = self.find_matches[self.active_match].clone();
        self.buffer.set_selection(Selection {
            anchor: r.start,
            head: r.end,
        });
        self.sync_anchor_to_cursor();
    }

    pub fn toggle_task_on_line(&mut self, line_1based: usize) -> bool {
        let text = self.buffer.text();
        let mut offset = 0usize;
        for (idx, line) in text.split('\n').enumerate() {
            if idx + 1 == line_1based {
                if let Some(pos) = line.find("- [ ] ") {
                    let start = offset + pos + 3;
                    self.buffer.replace_byte_range(start..(start + 1), "x");
                    return true;
                }
                if let Some(pos) = line.find("- [x] ").or_else(|| line.find("- [X] ")) {
                    let start = offset + pos + 3;
                    self.buffer.replace_byte_range(start..(start + 1), " ");
                    return true;
                }
                return false;
            }
            offset += line.len() + 1;
        }
        false
    }

    #[cfg(test)]
    pub fn tables(&self) -> Vec<TableModel> {
        parse_tables(&self.buffer.text())
    }

    pub fn mutate_table<F>(&mut self, table_idx: usize, mutate: F) -> bool
    where
        F: FnOnce(&mut TableModel),
    {
        let text = self.buffer.text();
        let mut tables = parse_tables(&text);
        let Some(table) = tables.get_mut(table_idx) else {
            return false;
        };
        let range = table.source_range.clone();
        mutate(table);
        let replacement = table.to_markdown();
        self.buffer.replace_byte_range(range, &replacement);
        true
    }

    #[cfg(test)]
    pub fn set_table_cell(
        &mut self,
        table_idx: usize,
        row: usize,
        col: usize,
        value: String,
    ) -> bool {
        self.mutate_table(table_idx, |t| t.set_cell(row, col, value))
    }

    pub fn insert_table_row(&mut self, table_idx: usize, after_row: usize) -> bool {
        self.mutate_table(table_idx, |t| t.insert_row(after_row))
    }

    pub fn delete_table_row(&mut self, table_idx: usize, row: usize) -> bool {
        self.mutate_table(table_idx, |t| {
            t.delete_row(row);
        })
    }

    pub fn insert_table_col(&mut self, table_idx: usize, after_col: usize) -> bool {
        self.mutate_table(table_idx, |t| t.insert_col(after_col))
    }

    pub fn delete_table_col(&mut self, table_idx: usize, col: usize) -> bool {
        self.mutate_table(table_idx, |t| {
            t.delete_col(col);
        })
    }

    pub fn cycle_table_align(&mut self, table_idx: usize, col: usize) -> bool {
        self.mutate_table(table_idx, |t| {
            let next = t
                .alignments
                .get(col)
                .copied()
                .unwrap_or(ColumnAlign::None)
                .cycle();
            t.set_alignment(col, next);
        })
    }
}
