use std::cell::RefCell;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

use marksi_core::document::{DocumentBuffer, LineEnding, Selection};
use marksi_core::markdown::{compute_rope_stats, extract_outline, OutlineItem, TextStats};
use marksi_core::table_model::{parse_tables, ColumnAlign, TableModel};
use regex::RegexBuilder;

pub const LARGE_FILE_CHARS: usize = 500_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Source,
    LivePreview,
    Reading,
}

impl ViewMode {
    /// Mirrors `toggleViewMode` in `main:src/store/useAppStore.ts`:
    /// toggles between Source and LivePreview (and returns to Source from Reading).
    pub fn toggle_source_preview(self) -> Self {
        match self {
            Self::Source => Self::LivePreview,
            Self::LivePreview | Self::Reading => Self::Source,
        }
    }

    pub fn to_core(self) -> marksi_core::settings::ViewMode {
        match self {
            Self::Source => marksi_core::settings::ViewMode::Source,
            Self::LivePreview => marksi_core::settings::ViewMode::Preview,
            Self::Reading => marksi_core::settings::ViewMode::Reading,
        }
    }

    pub fn from_core(mode: marksi_core::settings::ViewMode) -> Self {
        match mode {
            marksi_core::settings::ViewMode::Source => Self::Source,
            marksi_core::settings::ViewMode::Preview => Self::LivePreview,
            marksi_core::settings::ViewMode::Reading => Self::Reading,
        }
    }
}

/// Exact 3 sidebar tabs from `main:src/types.ts` (`"files" | "outline" | "search"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    Files,
    Outline,
    Search,
}

/// Exact search scopes from `main:src/types.ts` (`"document" | "workspace"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    Document,
    Workspace,
}

/// Exact 5 overlay menu bar sections from `main:src/components/MenuOverlay.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSection {
    File,
    Edit,
    Format,
    View,
    Help,
}

/// Exact copy formats from `main:src/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyFormat {
    Markdown,
    Html,
    Text,
}

/// Exact toast tones from `main:src/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastTone {
    Info,
    Success,
    Error,
}

/// Sidebar file-operation kinds matching `main:src/lib/fileOps.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileOpKind {
    Rename,
    Duplicate,
    Move,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileOpTarget {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileOpModal {
    pub kind: FileOpKind,
    pub target: FileOpTarget,
    pub value: String,
    pub error: Option<String>,
    pub busy: bool,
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
    pub had_errors: bool,
    pub modified_ms: Option<u64>,
    pub scroll_anchor_line: usize,
    pub marked_range: Option<Range<usize>>,
    pub active_table: Option<usize>,
    pub editing_cell: Option<(usize, usize)>,
    pub table_cell_draft: String,
    pub find_open: bool,
    pub replace_open: bool,
    pub find_query: String,
    pub replace_query: String,
    pub find_case: bool,
    pub find_regex: bool,
    pub find_whole_word: bool,
    pub find_matches: Vec<Range<usize>>,
    pub active_match: usize,
    /// Per-revision caches for status-bar statistics and outline extraction.
    stats_cache: RefCell<Option<(u64, TextStats)>>,
    outline_cache: OutlineCache,
}

type OutlineCache = RefCell<Option<(u64, bool, Rc<Vec<OutlineItem>>)>>;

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
            had_errors: false,
            modified_ms: None,
            scroll_anchor_line: 1,
            marked_range: None,
            active_table: None,
            editing_cell: None,
            table_cell_draft: String::new(),
            find_open: false,
            replace_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_case: false,
            find_regex: false,
            find_whole_word: false,
            find_matches: Vec::new(),
            active_match: 0,
            stats_cache: RefCell::new(None),
            outline_cache: RefCell::new(None),
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.buffer.revision() != self.saved_revision
    }

    pub fn mark_saved(&mut self) {
        self.saved_revision = self.buffer.revision();
    }

    pub fn mark_dirty(&mut self) {
        self.saved_revision = self.buffer.revision().wrapping_add(1);
    }

    pub fn text(&self) -> String {
        self.buffer.text()
    }

    pub fn is_large_file(&self, optimizations_enabled: bool) -> bool {
        optimizations_enabled && self.buffer.len_chars() >= LARGE_FILE_CHARS
    }

    /// 1-based `(line, col_chars)` of the primary cursor.
    pub fn active_line_col(&self) -> (usize, usize) {
        let head = self.buffer.main_selection().head;
        self.buffer.line_col_of_byte(head)
    }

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
        let revision = self.buffer.revision();
        if let Some((cached_rev, stats)) = *self.stats_cache.borrow() {
            if cached_rev == revision {
                return stats;
            }
        }
        let stats = compute_rope_stats(self.buffer.rope());
        *self.stats_cache.borrow_mut() = Some((revision, stats));
        stats
    }

    pub fn outline_arc(&self, strict_mode: bool) -> Rc<Vec<OutlineItem>> {
        let revision = self.buffer.revision();
        if let Some((cached_rev, cached_strict, items)) = &*self.outline_cache.borrow() {
            if *cached_rev == revision && *cached_strict == strict_mode {
                return items.clone();
            }
        }
        let items = Rc::new(extract_outline(&self.buffer.text(), strict_mode));
        *self.outline_cache.borrow_mut() = Some((revision, strict_mode, items.clone()));
        items
    }

    pub fn outline(&self, strict_mode: bool) -> Vec<OutlineItem> {
        self.outline_arc(strict_mode).as_ref().clone()
    }

    pub fn recompute_find_matches(&mut self) {
        self.find_matches.clear();
        if self.find_query.is_empty() {
            self.active_match = 0;
            return;
        }
        let source = self.buffer.text();
        let base = if self.find_regex {
            self.find_query.clone()
        } else {
            regex::escape(&self.find_query)
        };
        let pat = if self.find_whole_word {
            format!(r"\b(?:{base})\b")
        } else {
            base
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

    pub fn replace_current_match(&mut self) -> bool {
        if self.find_matches.is_empty() {
            return false;
        }
        let idx = self.active_match.min(self.find_matches.len() - 1);
        let range = self.find_matches[idx].clone();
        let repl = self.replace_query.clone();
        self.buffer.replace_byte_range(range, &repl);
        self.recompute_find_matches();
        self.sync_anchor_to_cursor();
        true
    }

    pub fn replace_all_matches(&mut self) -> usize {
        if self.find_matches.is_empty() {
            return 0;
        }
        let count = self.find_matches.len();
        let repl = self.replace_query.clone();
        let ranges: Vec<Range<usize>> = self.find_matches.iter().rev().cloned().collect();
        for range in ranges {
            self.buffer.replace_byte_range(range, &repl);
        }
        self.recompute_find_matches();
        self.sync_anchor_to_cursor();
        count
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

    #[allow(dead_code)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_stats_and_outline_until_revision_changes() {
        let mut tab = DocTab::untitled(1, "t.md", "# A\n\nbody\n");
        let first_outline = tab.outline_arc(true);
        let second_outline = tab.outline_arc(true);
        assert!(Rc::ptr_eq(&first_outline, &second_outline));
        assert_eq!(first_outline[0].text, "A");
        assert_eq!(tab.full_stats().words, 2);

        tab.buffer.insert_at_all_cursors("# B\n");
        let updated_outline = tab.outline_arc(true);
        assert!(!Rc::ptr_eq(&first_outline, &updated_outline));
        assert_eq!(tab.full_stats().words, 3);
        let strict_outline = tab.outline_arc(false);
        assert!(!Rc::ptr_eq(&updated_outline, &strict_outline));
    }
}
