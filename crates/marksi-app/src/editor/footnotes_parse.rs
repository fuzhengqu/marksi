use std::collections::{HashMap, HashSet};

use marksi_core::strict_markdown::extract_front_matter;

use crate::editor::markdown_parse::{
    is_closing_fence, is_horizontal_rule, parse_opening_fence, parse_ordered_list_prefix,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FootnoteDefBlock {
    pub label: String,
    pub start_line: usize,
    pub end_line: usize,
    pub text_lines: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FootnoteIndex {
    pub definitions: Vec<FootnoteDefBlock>,
    pub def_line_by_label: HashMap<String, usize>,
    pub def_covered_lines: HashSet<usize>,
}

/// Scans footnote definitions `[^label]: text` (with lazy and indented continuations)
/// outside YAML front matter and fenced code blocks (matches `main:src/lib/footnotes.ts`).
pub fn scan_footnote_definitions(source: &str) -> FootnoteIndex {
    let mut index = FootnoteIndex::default();
    let lines: Vec<&str> = source.split('\n').collect();
    let fm_lines = extract_front_matter(source)
        .map(|f| f.line_count)
        .unwrap_or(0);
    let mut in_fence: Option<(char, usize)> = None;
    let mut i = fm_lines;

    while i < lines.len() {
        let raw = lines[i].trim_end_matches('\r');
        if let Some((ch, count)) = in_fence {
            if is_closing_fence(raw, ch, count) {
                in_fence = None;
            }
            i += 1;
            continue;
        }
        if let Some(fence) = parse_opening_fence(raw) {
            in_fence = Some(fence);
            i += 1;
            continue;
        }

        if let Some((label, first_body)) = parse_footnote_def_start(raw) {
            let norm = label.trim().to_ascii_lowercase();
            if !norm.is_empty() && !index.def_line_by_label.contains_key(&norm) {
                let start_line = i + 1;
                let mut end_idx = i;
                let mut body = vec![first_body.to_string()];
                let mut cursor = i + 1;
                while cursor < lines.len() {
                    let cand = lines[cursor].trim_end_matches('\r');
                    if cand.trim().is_empty() {
                        let mut next = cursor + 1;
                        while next < lines.len() && lines[next].trim().is_empty() {
                            next += 1;
                        }
                        if next < lines.len()
                            && (lines[next].starts_with("    ") || lines[next].starts_with('\t'))
                        {
                            body.push(lines[next].trim().to_string());
                            end_idx = next;
                            cursor = next + 1;
                            continue;
                        }
                        break;
                    }
                    if parse_footnote_def_start(cand).is_some() || is_new_block_start(cand) {
                        break;
                    }
                    body.push(cand.trim().to_string());
                    end_idx = cursor;
                    cursor += 1;
                }
                for ln in start_line..=(end_idx + 1) {
                    index.def_covered_lines.insert(ln);
                }
                index.def_line_by_label.insert(norm.clone(), start_line);
                index.definitions.push(FootnoteDefBlock {
                    label: norm,
                    start_line,
                    end_line: end_idx + 1,
                    text_lines: body,
                });
                i = end_idx + 1;
                continue;
            }
        }
        i += 1;
    }

    index
}

fn parse_footnote_def_start(line: &str) -> Option<(&str, &str)> {
    let spaces = line.bytes().take_while(|&b| b == b' ').count();
    if spaces > 3 {
        return None;
    }
    let rest = line[spaces..].strip_prefix("[^")?;
    let (label, after) = rest.split_once("]:")?;
    if label.is_empty() || label.contains(']') {
        return None;
    }
    Some((label, after.trim_start()))
}

fn is_new_block_start(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return false;
    }
    trimmed.starts_with('#')
        || trimmed.starts_with('>')
        || trimmed.starts_with("```")
        || trimmed.starts_with("~~~")
        || trimmed.starts_with("- ")
        || trimmed.starts_with("* ")
        || trimmed.starts_with("+ ")
        || is_horizontal_rule(trimmed)
        || parse_ordered_list_prefix(trimmed).is_some()
}
