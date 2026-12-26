use std::collections::BTreeMap;

use regex::Regex;
use serde::{Deserialize, Serialize};

const MAX_STEM_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrontMatter {
    pub raw: String,
    pub block_len: usize,
    pub line_count: usize,
    pub entries: Vec<(String, String)>,
    pub metadata: BTreeMap<String, String>,
}

/// Extracts leading YAML front matter delimited by `---` on line 1.
pub fn extract_front_matter(source: &str) -> Option<FrontMatter> {
    let lines: Vec<&str> = source.split('\n').collect();
    let first = lines.first()?.trim_end_matches('\r');
    if first != "---" {
        return None;
    }

    let mut close_idx = None;
    for (idx, raw) in lines.iter().enumerate().skip(1) {
        let line = raw.trim_end_matches('\r');
        if line == "---" || line == "..." {
            close_idx = Some(idx);
            break;
        }
    }
    let close_idx = close_idx?;

    let mut byte_len = 0usize;
    for (i, line) in lines.iter().take(close_idx + 1).enumerate() {
        byte_len += line.len();
        if i + 1 < lines.len() {
            byte_len += 1; // '\n'
        }
    }

    let raw_lines = &lines[1..close_idx];
    let raw = raw_lines
        .iter()
        .map(|l| l.trim_end_matches('\r'))
        .collect::<Vec<_>>()
        .join("\n");

    let mut entries = Vec::new();
    let mut metadata = BTreeMap::new();
    let mut current_key: Option<String> = None;

    for raw_line in raw_lines {
        let line = raw_line.trim_end_matches('\r');
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("  ").or_else(|| line.strip_prefix('\t')) {
            if let Some(key) = &current_key {
                let item = rest.trim().trim_start_matches("- ").trim();
                let cleaned = unquote_yaml(item);
                if !cleaned.is_empty() {
                    if let Some(last) = entries.last_mut() {
                        let (_, val): &mut (String, String) = last;
                        if !val.is_empty() {
                            val.push_str(", ");
                        }
                        val.push_str(&cleaned);
                    }
                    let entry: &mut String = metadata.entry(key.to_lowercase()).or_default();
                    if !entry.is_empty() {
                        entry.push_str(", ");
                    }
                    entry.push_str(&cleaned);
                }
            }
            continue;
        }
        if let Some((key_raw, val_raw)) = line.split_once(':') {
            let key = key_raw.trim();
            if key.is_empty() {
                continue;
            }
            let val = clean_yaml_value(val_raw.trim());
            current_key = Some(key.to_string());
            entries.push((key.to_string(), val.clone()));
            metadata.insert(key.to_lowercase(), val);
        }
    }

    Some(FrontMatter {
        raw,
        block_len: byte_len,
        line_count: close_idx + 1,
        entries,
        metadata,
    })
}

fn clean_yaml_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2 {
        return trimmed[1..trimmed.len() - 1]
            .split(',')
            .map(|s| unquote_yaml(s.trim()))
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
    }
    unquote_yaml(trimmed)
}

fn unquote_yaml(raw: &str) -> String {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        raw[1..raw.len() - 1].to_string()
    } else {
        raw.to_string()
    }
}

pub fn front_matter_title(source: &str) -> Option<String> {
    extract_front_matter(source)?
        .metadata
        .get("title")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Normalizes compact ATX headings (`###Title` -> `### Title`) for lax mode
/// without rewriting fenced code or front matter.
pub fn normalize_lax_headings(source: &str) -> String {
    let fm = extract_front_matter(source);
    let prefix_len = fm.as_ref().map(|f| f.block_len).unwrap_or(0);
    let body = &source[prefix_len..];
    let mut lines: Vec<String> = body.split('\n').map(str::to_string).collect();
    let mut fence: Option<(char, usize)> = None;

    for line in &mut lines {
        let has_cr = line.ends_with('\r');
        let body_line = if has_cr {
            &line[..line.len() - 1]
        } else {
            line.as_str()
        };
        if let Some((ch, len)) = fence {
            let trimmed = body_line.trim_start_matches(' ');
            let leading_spaces = body_line.len() - trimmed.len();
            if leading_spaces <= 3
                && trimmed.chars().take_while(|&c| c == ch).count() >= len
                && trimmed.trim_start_matches(ch).trim().is_empty()
            {
                fence = None;
            }
            continue;
        }
        if let Some((ch, len)) = detect_fence_open(body_line) {
            fence = Some((ch, len));
            continue;
        }
        let spaces = body_line.chars().take_while(|&c| c == ' ').count();
        if spaces <= 3 {
            let rest = &body_line[spaces..];
            let hashes = rest.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&hashes) {
                let after = &rest[hashes..];
                if let Some(first_ch) = after.chars().next() {
                    if first_ch != '#' && !first_ch.is_whitespace() {
                        *line = format!(
                            "{}{} {}{}",
                            &body_line[..spaces],
                            &rest[..hashes],
                            after,
                            if has_cr { "\r" } else { "" }
                        );
                    }
                }
            }
        }
    }

    let mut out = String::with_capacity(source.len() + 16);
    out.push_str(&source[..prefix_len]);
    out.push_str(&lines.join("\n"));
    out
}

fn detect_fence_open(line: &str) -> Option<(char, usize)> {
    let spaces = line.chars().take_while(|&c| c == ' ').count();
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

pub fn normalize_lax_markdown(source: &str) -> String {
    normalize_lax_headings(source)
}

/// Extracts the first level-one heading (ATX `# Title` or Setext `===`) while
/// skipping front matter and fenced code blocks.
pub fn first_level_heading(markdown: &str) -> Option<String> {
    let source = markdown.strip_prefix('\u{FEFF}').unwrap_or(markdown);
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let fm = extract_front_matter(&normalized);
    let body = &normalized[fm.map(|f| f.block_len).unwrap_or(0)..];
    let lines: Vec<&str> = body.split('\n').collect();
    let mut fence: Option<(char, usize)> = None;

    for (idx, &line) in lines.iter().enumerate() {
        if let Some((ch, len)) = fence {
            let trimmed = line.trim_start_matches(' ');
            if line.len() - trimmed.len() <= 3
                && trimmed.chars().take_while(|&c| c == ch).count() >= len
                && trimmed.trim_start_matches(ch).trim().is_empty()
            {
                fence = None;
            }
            continue;
        }
        if let Some((ch, len)) = detect_fence_open(line) {
            fence = Some((ch, len));
            continue;
        }
        let spaces = line.chars().take_while(|&c| c == ' ').count();
        if spaces <= 3 {
            let rest = &line[spaces..];
            if let Some(after) = rest.strip_prefix("# ") {
                let cleaned = strip_inline_markdown(after.trim().trim_end_matches('#').trim());
                if !cleaned.is_empty() {
                    return Some(cleaned);
                }
            }
            if idx + 1 < lines.len() {
                let next = lines[idx + 1].trim();
                if !next.is_empty()
                    && next.chars().all(|c| c == '=')
                    && !rest.trim().is_empty()
                    && !rest.starts_with('>')
                    && !rest.starts_with('#')
                {
                    let cleaned = strip_inline_markdown(rest.trim());
                    if !cleaned.is_empty() {
                        return Some(cleaned);
                    }
                }
            }
        }
    }
    None
}

pub fn strip_inline_markdown(raw: &str) -> String {
    let link_re = Regex::new(r"!?\[([^\]]*)\]\([^)]*\)").expect("link regex");
    let without_links = link_re.replace_all(raw, "$1");
    without_links
        .replace(['`', '*', '_', '~'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn sanitize_file_stem(title: &str) -> String {
    let mut cleaned = String::new();
    for ch in title.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            cleaned.push(' ');
        } else {
            cleaned.push(ch);
        }
    }
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches(|c| c == '.' || c == ' ');
    let bounded: String = trimmed.chars().take(MAX_STEM_CHARS).collect();
    let bounded = bounded.trim();
    if bounded.is_empty() {
        return String::new();
    }
    let stem = bounded
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(bounded)
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        format!("_{bounded}")
    } else {
        bounded.to_string()
    }
}

pub fn resolve_save_name(markdown: &str, current_name: &str, has_path: bool) -> String {
    if has_path {
        return current_name.to_string();
    }
    let Some(heading) = first_level_heading(markdown) else {
        return current_name.to_string();
    };
    let stem = sanitize_file_stem(&heading);
    if stem.is_empty() {
        return current_name.to_string();
    }
    let lower = stem.to_ascii_lowercase();
    if [
        ".md",
        ".markdown",
        ".mdown",
        ".mkd",
        ".mdwn",
        ".mmd",
        ".txt",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
    {
        stem
    } else {
        format!("{stem}.md")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_front_matter_and_lax_headings() {
        let doc =
            "---\ntitle: \"Hello\"\ntags: [rust, gpui]\n---\n###Compact\n```\n###Inside\n```\n";
        let fm = extract_front_matter(doc).expect("fm");
        assert_eq!(fm.metadata.get("title").map(String::as_str), Some("Hello"));
        assert_eq!(
            fm.metadata.get("tags").map(String::as_str),
            Some("rust, gpui")
        );
        let lax = normalize_lax_headings(doc);
        assert!(lax.contains("### Compact"));
        assert!(lax.contains("###Inside"));
    }

    #[test]
    fn derives_safe_save_name_from_first_h1() {
        assert_eq!(
            resolve_save_name("# My: **Great** Note?\n", "Untitled.md", false),
            "My Great Note.md"
        );
        assert_eq!(
            resolve_save_name("# CON\n", "Untitled.md", false),
            "_CON.md"
        );
    }
}
