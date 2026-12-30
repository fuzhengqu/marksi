use std::collections::HashMap;
use std::ops::Range;

use marksi_core::markdown::{parse_image_attrs, ImageMarkdownAttrs};
use marksi_core::security::is_unc_or_device_path;

pub use crate::editor::footnotes_parse::{
    scan_footnote_definitions, FootnoteDefBlock, FootnoteIndex,
};

/// Upper bounds matching `main:src/lib/{mathSpans,mermaidBlocks,tables}.ts`.
pub const LIVE_PREVIEW_MAX_CHARS: usize = 300_000;
pub const LIVE_MERMAID_MAX_DIAGRAMS: usize = 20;
pub const LIVE_TABLE_MAX_COUNT: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Note => "Note",
            Self::Tip => "Tip",
            Self::Important => "Important",
            Self::Warning => "Warning",
            Self::Caution => "Caution",
        }
    }
}

/// Parses a GitHub alert marker on the first line of a top-level blockquote:
/// `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]`.
/// Rejects nested quotes (`> > [!NOTE]`) and missing whitespace (`[!NOTE]text`).
pub fn parse_alert_marker(line: &str) -> Option<(AlertKind, usize, usize)> {
    let trimmed = line.trim_end_matches('\r');
    let leading_spaces = trimmed.bytes().take_while(|&b| b == b' ').count();
    if leading_spaces > 3 {
        return None;
    }
    let after_spaces = &trimmed[leading_spaces..];
    let after_gt = after_spaces.strip_prefix('>')?;
    let space_after_gt = usize::from(after_gt.starts_with(' ') || after_gt.starts_with('\t'));
    let rest = &after_gt[space_after_gt..];
    let marker_start = leading_spaces + 1 + space_after_gt;
    let upper = rest.to_ascii_uppercase();
    let pairs = [
        ("[!NOTE]", AlertKind::Note),
        ("[!TIP]", AlertKind::Tip),
        ("[!IMPORTANT]", AlertKind::Important),
        ("[!WARNING]", AlertKind::Warning),
        ("[!CAUTION]", AlertKind::Caution),
    ];
    for (prefix, kind) in pairs {
        if upper.starts_with(prefix) {
            let after = rest.get(prefix.len()..).unwrap_or("");
            if after.is_empty() || after.starts_with(' ') || after.starts_with('\t') {
                return Some((kind, marker_start, marker_start + prefix.len()));
            }
        }
    }
    None
}

/// Normalizes a fenced-code info string into a short badge label
/// (matches `main:src/lib/blocks.ts` `fenceLanguageLabel`).
pub fn fence_language_label(info: &str) -> String {
    let token = info.split_whitespace().next().unwrap_or("");
    let cleaned = token
        .trim_start_matches('{')
        .trim_start_matches('.')
        .trim_end_matches('}');
    let label = if cleaned.is_empty() { "code" } else { cleaned };
    label.chars().take(24).collect()
}

pub fn is_mermaid_fence(info: &str) -> bool {
    fence_language_label(info).eq_ignore_ascii_case("mermaid")
}

/// Computes the 1-based inclusive line range `[start, end]` of the blank-line-delimited
/// block containing `active_line` (matches `main:src/editor/viewModes.ts` `currentBlock`).
pub fn current_focus_block_lines(lines: &[&str], active_line: usize) -> (usize, usize) {
    if lines.is_empty() {
        return (1, 1);
    }
    let idx = active_line.saturating_sub(1).min(lines.len() - 1);
    if lines[idx].trim().is_empty() {
        return (idx + 1, idx + 1);
    }
    let mut start = idx;
    while start > 0 && !lines[start - 1].trim().is_empty() {
        start -= 1;
    }
    let mut end = idx;
    while end + 1 < lines.len() && !lines[end + 1].trim().is_empty() {
        end += 1;
    }
    (start + 1, end + 1)
}

pub fn parse_opening_fence(line: &str) -> Option<(char, usize)> {
    let spaces = line.bytes().take_while(|&b| b == b' ').count();
    if spaces > 3 {
        return None;
    }
    let rest = &line[spaces..];
    let first = rest.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = rest.chars().take_while(|&c| c == first).count();
    if count >= 3 {
        Some((first, count))
    } else {
        None
    }
}

pub fn is_closing_fence(line: &str, ch: char, min_len: usize) -> bool {
    let spaces = line.bytes().take_while(|&b| b == b' ').count();
    if spaces > 3 {
        return false;
    }
    let rest = &line[spaces..];
    let count = rest.chars().take_while(|&c| c == ch).count();
    count >= min_len && rest[count..].trim().is_empty()
}

pub fn is_horizontal_rule(trimmed: &str) -> bool {
    let stripped: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if stripped.len() < 3 {
        return false;
    }
    let first = stripped.chars().next().unwrap_or(' ');
    matches!(first, '-' | '*' | '_') && stripped.chars().all(|c| c == first)
}

/// Parses an ATX heading line (strict or lax mode), returning `(level, marker_bytes, title)`.
pub fn parse_atx_heading(raw: &str, strict_mode: bool) -> Option<(usize, usize, &str)> {
    let trimmed = raw.trim_end_matches('\r');
    let spaces = trimmed.bytes().take_while(|&b| b == b' ').count();
    if spaces > 3 {
        return None;
    }
    let rest = &trimmed[spaces..];
    let hashes = rest.bytes().take_while(|&b| b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let after = &rest[hashes..];
    if after.is_empty() {
        return Some((hashes, spaces + hashes, ""));
    }
    if after.starts_with(' ') || after.starts_with('\t') {
        let title = after.trim().trim_end_matches('#').trim();
        return Some((hashes, spaces + hashes + 1, title));
    }
    if !strict_mode && !after.starts_with('#') {
        let title = after.trim().trim_end_matches('#').trim();
        return Some((hashes, spaces + hashes, title));
    }
    None
}

/// Parses a Setext underline (`===` -> H1, `---` -> H2).
pub fn parse_setext_underline(line: &str) -> Option<usize> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().all(|c| c == '=') {
        return Some(1);
    }
    if trimmed.chars().all(|c| c == '-') {
        return Some(2);
    }
    None
}

/// Parses a GFM task line: `- [ ] text`, `* [x] text`, `+ [X] text` with indent.
pub fn parse_task_item(raw: &str) -> Option<(usize, bool, &str)> {
    let trimmed_end = raw.trim_end_matches('\r');
    let indent = trimmed_end
        .bytes()
        .take_while(|&b| b == b' ' || b == b'\t')
        .count();
    let rest = &trimmed_end[indent..];
    let after_bullet = rest
        .strip_prefix("- ")
        .or_else(|| rest.strip_prefix("* "))
        .or_else(|| rest.strip_prefix("+ "))?;
    if let Some(body) = after_bullet.strip_prefix("[ ] ") {
        return Some((indent, false, body));
    }
    if let Some(body) = after_bullet
        .strip_prefix("[x] ")
        .or_else(|| after_bullet.strip_prefix("[X] "))
    {
        return Some((indent, true, body));
    }
    if after_bullet == "[ ]" {
        return Some((indent, false, ""));
    }
    if after_bullet == "[x]" || after_bullet == "[X]" {
        return Some((indent, true, ""));
    }
    None
}

/// Parses an unordered list item (`- `, `* `, `+ `) that is not a task item.
pub fn parse_unordered_item(raw: &str) -> Option<(usize, &str)> {
    let trimmed_end = raw.trim_end_matches('\r');
    let indent = trimmed_end
        .bytes()
        .take_while(|&b| b == b' ' || b == b'\t')
        .count();
    let rest = &trimmed_end[indent..];
    let after = rest
        .strip_prefix("- ")
        .or_else(|| rest.strip_prefix("* "))
        .or_else(|| rest.strip_prefix("+ "))?;
    Some((indent, after))
}

/// Parses an ordered list prefix such as `1. text` or `3) text`.
/// Returns `(indent, number, delimiter_char, body)`.
pub fn parse_ordered_list_prefix(raw: &str) -> Option<(usize, usize, char, &str)> {
    let trimmed_end = raw.trim_end_matches('\r');
    let indent = trimmed_end
        .bytes()
        .take_while(|&b| b == b' ' || b == b'\t')
        .count();
    let rest = &trimmed_end[indent..];
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let delim = rest.as_bytes().get(digits).copied()? as char;
    if delim != '.' && delim != ')' {
        return None;
    }
    let after = &rest[digits + 1..];
    let body = after
        .strip_prefix(' ')
        .or_else(|| after.strip_prefix('\t'))?;
    let num = rest[..digits].parse::<usize>().ok()?;
    Some((indent, num, delim, body))
}

/// Parses a standalone Markdown image line `![alt](src){width=... height=... fit=...}`.
pub fn parse_standalone_image(trimmed: &str) -> Option<(String, String, ImageMarkdownAttrs)> {
    let rest = trimmed.strip_prefix("![")?;
    let (alt, after_alt) = rest.split_once("](")?;
    let (src_part, tail) = after_alt.split_once(')')?;
    let tail_trim = tail.trim();
    if !tail_trim.is_empty() && !(tail_trim.starts_with('{') && tail_trim.ends_with('}')) {
        return None;
    }
    let src_clean = src_part
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_string();
    let attrs = parse_image_attrs(tail_trim);
    Some((alt.trim().to_string(), src_clean, attrs))
}

/// Returns `(quote_depth, inner_text)` for a blockquote line (clamped to depth 3).
pub fn parse_blockquote_line(raw: &str) -> Option<(usize, &str)> {
    let mut rest = raw.trim_end_matches('\r');
    let mut depth = 0usize;
    loop {
        let spaces = rest.bytes().take_while(|&b| b == b' ').count();
        if spaces > 3 {
            break;
        }
        let after_sp = &rest[spaces..];
        let Some(after_gt) = after_sp.strip_prefix('>') else {
            break;
        };
        depth += 1;
        rest = after_gt
            .strip_prefix(' ')
            .or_else(|| after_gt.strip_prefix('\t'))
            .unwrap_or(after_gt);
    }
    if depth == 0 {
        None
    } else {
        Some((depth.min(3), rest))
    }
}

/// Computes `1`-based `(start_byte, end_byte)` ranges for every line in `source`.
pub fn compute_line_ranges(source: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0usize;
    for raw in source.split('\n') {
        let end = start + raw.len();
        ranges.push(start..end);
        start = (end + 1).min(source.len());
    }
    ranges
}

/// Builds a map of link-reference definitions `[label]: url` outside code fences.
pub fn collect_link_references(source: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut in_fence: Option<(char, usize)> = None;
    for raw in source.split('\n') {
        let line = raw.trim_end_matches('\r');
        if let Some((ch, n)) = in_fence {
            if is_closing_fence(line, ch, n) {
                in_fence = None;
            }
            continue;
        }
        if let Some(f) = parse_opening_fence(line) {
            in_fence = Some(f);
            continue;
        }
        let trimmed = line.trim_start_matches(' ');
        if line.len() - trimmed.len() <= 3 && trimmed.starts_with('[') && !trimmed.starts_with("[^")
        {
            if let Some((label, dest)) = trimmed[1..].split_once("]:") {
                let key = label
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_ascii_lowercase();
                let url = dest
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches(|c| c == '<' || c == '>');
                if !key.is_empty() && !url.is_empty() {
                    map.entry(key).or_insert_with(|| url.to_string());
                }
            }
        }
    }
    map
}

/// Checks if a line is a `[TOC]` placeholder paragraph.
pub fn is_toc_line(trimmed: &str) -> bool {
    trimmed.eq_ignore_ascii_case("[toc]")
}

/// Image source classification matching `main:src/lib/images.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSourceKind {
    Local,
    Remote,
    Data,
    Unsafe,
}

pub fn classify_image_source(raw: &str) -> ImageSourceKind {
    let v = raw.trim();
    if v.is_empty() {
        return ImageSourceKind::Unsafe;
    }
    let lower = v.to_ascii_lowercase();
    if lower.starts_with("data:image/") {
        return ImageSourceKind::Data;
    }
    if lower.starts_with("http://") || lower.starts_with("https://") || v.starts_with("//") {
        return ImageSourceKind::Remote;
    }
    // Defense in depth: `\\server\share`, `/\server`, device namespaces, and
    // remote `file://host/...` URLs are rejected before any path resolution.
    if is_unc_or_device_path(v) {
        return ImageSourceKind::Unsafe;
    }
    if lower.starts_with("file://") {
        return ImageSourceKind::Local;
    }
    let is_win_drive = v.len() >= 3
        && v.as_bytes()[0].is_ascii_alphabetic()
        && v.as_bytes()[1] == b':'
        && (v.as_bytes()[2] == b'\\' || v.as_bytes()[2] == b'/');
    if !is_win_drive {
        if let Some(colon) = v.find(':') {
            let prefix = &v[..colon];
            if !prefix.is_empty()
                && prefix.as_bytes()[0].is_ascii_alphabetic()
                && prefix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
            {
                return ImageSourceKind::Unsafe;
            }
        }
    }
    ImageSourceKind::Local
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_source_classification_rejects_unc_and_remote_file_urls() {
        for raw in [
            r"\\server\share\image.png",
            r"/\server\share\image.png",
            r"\/server/share/image.png",
            r"\\?\C:\image.png",
            "file://server/share/image.png",
            "javascript:alert(1)",
            "data:text/html,boom",
            "",
        ] {
            assert_eq!(
                classify_image_source(raw),
                ImageSourceKind::Unsafe,
                "expected unsafe for {raw:?}"
            );
        }
        assert_eq!(
            classify_image_source(r"C:\notes\image.png"),
            ImageSourceKind::Local
        );
        assert_eq!(
            classify_image_source("images/pic.png"),
            ImageSourceKind::Local
        );
        assert_eq!(
            classify_image_source("file:///C:/notes/pic.png"),
            ImageSourceKind::Local
        );
        assert_eq!(
            classify_image_source("https://example.com/pic.png"),
            ImageSourceKind::Remote
        );
        assert_eq!(
            classify_image_source("//cdn.example.com/pic.png"),
            ImageSourceKind::Remote
        );
        assert_eq!(
            classify_image_source("data:image/png;base64,AAAA"),
            ImageSourceKind::Data
        );
    }
}
