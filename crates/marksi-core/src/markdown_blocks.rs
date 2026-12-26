use std::ops::Range;

use regex::Regex;

use crate::strict_markdown::extract_front_matter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeFenceBlock {
    pub language: String,
    pub code: String,
    pub start_line: usize,
    pub end_line: usize,
    pub byte_range: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathSpan {
    pub formula: String,
    pub display: bool,
    pub line: usize,
    pub byte_range: Range<usize>,
}

pub fn extract_code_fences(source: &str) -> Vec<CodeFenceBlock> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = source.split('\n').collect();
    let mut line_starts = Vec::with_capacity(lines.len() + 1);
    let mut off = 0usize;
    for line in &lines {
        line_starts.push(off);
        off += line.len() + 1;
    }
    line_starts.push(source.len());

    let skip_lines = extract_front_matter(source)
        .map(|f| f.line_count)
        .unwrap_or(0);
    let mut idx = skip_lines;
    while idx < lines.len() {
        let line = lines[idx].trim_end_matches('\r');
        let spaces = line.chars().take_while(|&c| c == ' ').count();
        if spaces <= 3 {
            let rest = &line[spaces..];
            if let Some(ch) = rest.chars().next().filter(|&c| c == '`' || c == '~') {
                let count = rest.chars().take_while(|&c| c == ch).count();
                if count >= 3 {
                    let info = rest[count..].trim();
                    let language = info.split_whitespace().next().unwrap_or("").to_lowercase();
                    let start_idx = idx;
                    let mut end_idx = lines.len().saturating_sub(1);
                    let mut body_lines = Vec::new();
                    idx += 1;
                    while idx < lines.len() {
                        let cand = lines[idx].trim_end_matches('\r');
                        let c_spaces = cand.chars().take_while(|&c| c == ' ').count();
                        let c_rest = &cand[c_spaces..];
                        if c_spaces <= 3
                            && c_rest.chars().take_while(|&c| c == ch).count() >= count
                            && c_rest.trim_start_matches(ch).trim().is_empty()
                        {
                            end_idx = idx;
                            break;
                        }
                        body_lines.push(cand);
                        idx += 1;
                    }
                    let byte_start = line_starts[start_idx];
                    let byte_end = (line_starts[end_idx] + lines[end_idx].len()).min(source.len());
                    blocks.push(CodeFenceBlock {
                        language,
                        code: body_lines.join("\n"),
                        start_line: start_idx + 1,
                        end_line: end_idx + 1,
                        byte_range: byte_start..byte_end,
                    });
                    idx += 1;
                    continue;
                }
            }
        }
        idx += 1;
    }
    blocks
}

pub fn extract_math_spans(source: &str) -> Vec<MathSpan> {
    let mut spans = Vec::new();
    let fences = extract_code_fences(source);
    let fm_end = extract_front_matter(source)
        .map(|f| f.block_len)
        .unwrap_or(0);
    let display_re = Regex::new(r"(?s)\$\$(.+?)\$\$").expect("display math re");

    for mat in display_re.captures_iter(source) {
        let full = mat.get(0).expect("full");
        if full.start() < fm_end || fences.iter().any(|f| f.byte_range.contains(&full.start())) {
            continue;
        }
        let formula = mat[1].trim().to_string();
        if !formula.is_empty() {
            let line = source[..full.start()].matches('\n').count() + 1;
            spans.push(MathSpan {
                formula,
                display: true,
                line,
                byte_range: full.start()..full.end(),
            });
        }
    }

    // Simple safe inline `$...$` scan without regex look-behind.
    let bytes = source.as_bytes();
    let mut i = fm_end;
    let mut in_inline_code = false;
    while i < bytes.len() {
        if fences.iter().any(|f| f.byte_range.contains(&i))
            || spans.iter().any(|s| s.byte_range.contains(&i))
        {
            i += 1;
            continue;
        }
        if bytes[i] == b'`' {
            in_inline_code = !in_inline_code;
            i += 1;
            continue;
        }
        if !in_inline_code && bytes[i] == b'$' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            let is_double = i + 1 < bytes.len() && bytes[i + 1] == b'$';
            if !escaped && !is_double {
                if let Some(close_rel) = source[i + 1..].find('$') {
                    let end = i + 1 + close_rel;
                    let inner = &source[i + 1..end];
                    let valid = !inner.is_empty()
                        && !inner.contains('\n')
                        && !inner.starts_with(' ')
                        && !inner.ends_with(' ')
                        && !(inner
                            .chars()
                            .all(|c| c.is_ascii_digit() || c == '.' || c == ','));
                    if valid {
                        let line = source[..i].matches('\n').count() + 1;
                        spans.push(MathSpan {
                            formula: inner.to_string(),
                            display: false,
                            line,
                            byte_range: i..(end + 1),
                        });
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }

    spans.sort_by_key(|s| s.byte_range.start);
    spans
}
