use std::ops::Range;

use serde::{Deserialize, Serialize};
use unicode_width::UnicodeWidthStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnAlign {
    None,
    Left,
    Center,
    Right,
}

impl ColumnAlign {
    pub fn cycle(self) -> Self {
        match self {
            Self::None => Self::Left,
            Self::Left => Self::Center,
            Self::Center => Self::Right,
            Self::Right => Self::None,
        }
    }
}

/// Lossless visual GFM table model backed by an exact byte range in the
/// canonical Markdown buffer. Supports cell edits, row/column insert/delete,
/// alignment changes, and aligned GFM serialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableModel {
    pub source_range: Range<usize>,
    pub start_line: usize,
    pub end_line: usize,
    pub headers: Vec<String>,
    pub alignments: Vec<ColumnAlign>,
    pub rows: Vec<Vec<String>>,
}

impl TableModel {
    pub fn new_empty(cols: usize, body_rows: usize) -> Self {
        let cols = cols.max(1);
        let headers = (1..=cols).map(|i| format!("Col {i}")).collect();
        let alignments = vec![ColumnAlign::None; cols];
        let rows = (0..body_rows).map(|_| vec![String::new(); cols]).collect();
        Self {
            source_range: 0..0,
            start_line: 1,
            end_line: body_rows + 2,
            headers,
            alignments,
            rows,
        }
    }

    pub fn col_count(&self) -> usize {
        self.headers.len()
    }

    pub fn total_rows(&self) -> usize {
        1 + self.rows.len()
    }

    pub fn cell(&self, row: usize, col: usize) -> &str {
        if row == 0 {
            self.headers.get(col).map(String::as_str).unwrap_or("")
        } else {
            self.rows
                .get(row - 1)
                .and_then(|r| r.get(col))
                .map(String::as_str)
                .unwrap_or("")
        }
    }

    pub fn set_cell(&mut self, row: usize, col: usize, value: String) {
        let clean = value.replace(['\r', '\n'], " ");
        if row == 0 {
            if let Some(cell) = self.headers.get_mut(col) {
                *cell = clean;
            }
        } else if let Some(target_row) = self.rows.get_mut(row - 1) {
            if let Some(cell) = target_row.get_mut(col) {
                *cell = clean;
            }
        }
    }

    pub fn insert_row(&mut self, after_row: usize) {
        let cols = self.col_count();
        let insert_idx = after_row.min(self.rows.len());
        self.rows.insert(insert_idx, vec![String::new(); cols]);
    }

    pub fn delete_row(&mut self, row: usize) -> bool {
        if row == 0 || self.rows.len() <= 1 || row > self.rows.len() {
            return false;
        }
        self.rows.remove(row - 1);
        true
    }

    pub fn insert_col(&mut self, after_col: usize) {
        let idx = (after_col + 1).min(self.headers.len());
        self.headers.insert(idx, format!("Col {}", idx + 1));
        self.alignments.insert(idx, ColumnAlign::None);
        for row in &mut self.rows {
            row.insert(idx, String::new());
        }
    }

    pub fn delete_col(&mut self, col: usize) -> bool {
        if self.headers.len() <= 1 || col >= self.headers.len() {
            return false;
        }
        self.headers.remove(col);
        self.alignments.remove(col);
        for row in &mut self.rows {
            if col < row.len() {
                row.remove(col);
            }
        }
        true
    }

    pub fn set_alignment(&mut self, col: usize, align: ColumnAlign) {
        if let Some(slot) = self.alignments.get_mut(col) {
            *slot = align;
        }
    }

    /// Serializes the table to clean, display-width-aligned GFM pipe Markdown.
    pub fn to_markdown(&self) -> String {
        let cols = self.headers.len().max(1);
        let mut widths = vec![3usize; cols];
        for (c, header) in self.headers.iter().enumerate() {
            widths[c] = widths[c].max(escape_cell(header).width());
        }
        for row in &self.rows {
            for (c, cell) in row.iter().enumerate().take(cols) {
                widths[c] = widths[c].max(escape_cell(cell).width());
            }
        }

        let mut lines = Vec::with_capacity(self.rows.len() + 2);
        lines.push(format_row(&self.headers, &widths));

        let sep_cells: Vec<String> = (0..cols)
            .map(|c| {
                let w = widths[c].max(3);
                match self.alignments.get(c).copied().unwrap_or(ColumnAlign::None) {
                    ColumnAlign::None => "-".repeat(w),
                    ColumnAlign::Left => format!(":{}", "-".repeat(w.saturating_sub(1).max(2))),
                    ColumnAlign::Right => format!("{}:", "-".repeat(w.saturating_sub(1).max(2))),
                    ColumnAlign::Center => {
                        format!(":{}:", "-".repeat(w.saturating_sub(2).max(1)))
                    }
                }
            })
            .collect();
        lines.push(format!("| {} |", sep_cells.join(" | ")));

        for row in &self.rows {
            lines.push(format_row(row, &widths));
        }
        lines.join("\n")
    }
}

fn escape_cell(raw: &str) -> String {
    raw.trim().replace('|', "\\|")
}

fn format_row(cells: &[String], widths: &[usize]) -> String {
    let mut parts = Vec::with_capacity(widths.len());
    for (idx, &width) in widths.iter().enumerate() {
        let cell = cells.get(idx).map(|s| escape_cell(s)).unwrap_or_default();
        let pad = width.saturating_sub(cell.width());
        parts.push(format!("{cell}{}", " ".repeat(pad)));
    }
    format!("| {} |", parts.join(" | "))
}

/// Scans top-level GFM pipe tables outside fenced code blocks and YAML front
/// matter, returning exact source byte ranges for interactive editing.
pub fn parse_tables(source: &str) -> Vec<TableModel> {
    let mut tables = Vec::new();
    let lines: Vec<&str> = source.split('\n').collect();
    let mut line_starts = Vec::with_capacity(lines.len() + 1);
    let mut offset = 0usize;
    for line in &lines {
        line_starts.push(offset);
        offset += line.len() + 1;
    }
    line_starts.push(source.len());

    let mut idx = 0usize;
    let mut fence: Option<(char, usize)> = None;

    while idx < lines.len() {
        let line = lines[idx].trim_end_matches('\r');
        if let Some((ch, len)) = fence {
            let trimmed = line.trim_start_matches(' ');
            if line.len() - trimmed.len() <= 3
                && trimmed.chars().take_while(|&c| c == ch).count() >= len
                && trimmed.trim_start_matches(ch).trim().is_empty()
            {
                fence = None;
            }
            idx += 1;
            continue;
        }
        let spaces = line.chars().take_while(|&c| c == ' ').count();
        if spaces <= 3 {
            let rest = &line[spaces..];
            if let Some(ch) = rest.chars().next().filter(|&c| c == '`' || c == '~') {
                let count = rest.chars().take_while(|&c| c == ch).count();
                if count >= 3 {
                    fence = Some((ch, count));
                    idx += 1;
                    continue;
                }
            }
        }

        if idx + 1 < lines.len() {
            let next = lines[idx + 1].trim_end_matches('\r');
            if let Some(alignments) = parse_delimiter_row(next) {
                let header_cells = split_table_row(line);
                if header_cells.len() == alignments.len() && !header_cells.is_empty() {
                    let start_idx = idx;
                    let mut end_idx = idx + 1;
                    let mut rows = Vec::new();
                    let mut scan = idx + 2;
                    while scan < lines.len() {
                        let candidate = lines[scan].trim_end_matches('\r');
                        if candidate.trim().is_empty() || !candidate.contains('|') {
                            break;
                        }
                        let mut cells = split_table_row(candidate);
                        cells.resize(alignments.len(), String::new());
                        rows.push(cells);
                        end_idx = scan;
                        scan += 1;
                    }
                    let byte_start = line_starts[start_idx];
                    let byte_end = (line_starts[end_idx] + lines[end_idx].len()).min(source.len());
                    tables.push(TableModel {
                        source_range: byte_start..byte_end,
                        start_line: start_idx + 1,
                        end_line: end_idx + 1,
                        headers: header_cells,
                        alignments,
                        rows,
                    });
                    idx = scan;
                    continue;
                }
            }
        }
        idx += 1;
    }

    tables
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return Vec::new();
    }
    let inner = trimmed
        .strip_prefix('|')
        .unwrap_or(trimmed)
        .strip_suffix('|')
        .unwrap_or_else(|| trimmed.strip_prefix('|').unwrap_or(trimmed));
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            if ch != '|' {
                current.push('\\');
            }
            current.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    if escaped {
        current.push('\\');
    }
    cells.push(current.trim().to_string());
    cells
}

fn parse_delimiter_row(line: &str) -> Option<Vec<ColumnAlign>> {
    let cells = split_table_row(line);
    if cells.is_empty() {
        return None;
    }
    let mut alignments = Vec::with_capacity(cells.len());
    for cell in cells {
        let t = cell.trim();
        if t.len() < 3 {
            return None;
        }
        let left = t.starts_with(':');
        let right = t.ends_with(':');
        let core = t
            .strip_prefix(':')
            .unwrap_or(t)
            .strip_suffix(':')
            .unwrap_or_else(|| t.strip_prefix(':').unwrap_or(t));
        if core.is_empty() || !core.chars().all(|c| c == '-') {
            return None;
        }
        alignments.push(match (left, right) {
            (true, true) => ColumnAlign::Center,
            (true, false) => ColumnAlign::Left,
            (false, true) => ColumnAlign::Right,
            (false, false) => ColumnAlign::None,
        });
    }
    Some(alignments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_edits_and_serializes_gfm_table() {
        let md = "Intro\n\n| Name | Score |\n| :--- | ---: |\n| Alice | 98 |\n| Bob | 85 |\n";
        let tables = parse_tables(md);
        assert_eq!(tables.len(), 1);
        let mut table = tables[0].clone();
        assert_eq!(table.headers, vec!["Name", "Score"]);
        assert_eq!(
            table.alignments,
            vec![ColumnAlign::Left, ColumnAlign::Right]
        );
        table.set_cell(1, 1, "100".to_string());
        table.insert_row(2);
        table.set_cell(3, 0, "中文".to_string());
        table.set_cell(3, 1, "99".to_string());
        table.insert_col(1);
        table.set_alignment(2, ColumnAlign::Center);

        let serialized = table.to_markdown();
        assert!(serialized.contains("| Alice | 100"));
        assert!(serialized.contains("| 中文  | 99"));
        assert!(serialized.contains(":---:"));
        let reparsed = parse_tables(&serialized);
        assert_eq!(reparsed.len(), 1);
        assert_eq!(reparsed[0].rows.len(), 3);
        assert_eq!(reparsed[0].col_count(), 3);
    }
}
