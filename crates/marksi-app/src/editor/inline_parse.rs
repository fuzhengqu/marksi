use std::collections::HashMap;

/// A parsed inline Markdown segment for Live Preview and Reading View.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    Text(String),
    Strong(String),
    Emphasis(String),
    StrongEmphasis(String),
    Strike(String),
    Highlight(String),
    InlineCode(String),
    InlineMath(String),
    Link { label: String, href: String },
    FootnoteRef(String),
    Sub(String),
    Sup(String),
}

/// Parses inline Markdown syntax (`**bold**`, `*italic*`, `~~strike~~`,
/// `==highlight==`, `` `code` ``, `$math$`, `[label](url)`, `[label][ref]`,
/// `[^fn]`, `~sub~`, `^sup^`) deterministically without panicking on UTF-8.
pub fn parse_inline_spans(input: &str, link_refs: &HashMap<String, String>) -> Vec<InlineSpan> {
    let mut out = Vec::new();
    let mut plain = String::new();
    let bytes = input.as_bytes();
    let mut i = 0usize;

    let flush_plain = |buf: &mut String, out: &mut Vec<InlineSpan>| {
        if !buf.is_empty() {
            out.push(InlineSpan::Text(std::mem::take(buf)));
        }
    };

    while i < bytes.len() {
        // Backslash escape
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next_ch = input[i + 1..].chars().next().unwrap_or('\\');
            if "\\`*_{}[]()#+-.!~^=$|".contains(next_ch) {
                plain.push(next_ch);
                i += 1 + next_ch.len_utf8();
                continue;
            }
        }

        // Inline code `` `...` ``
        if bytes[i] == b'`' {
            let tick_count = bytes[i..].iter().take_while(|&&b| b == b'`').count();
            let delim = &input[i..i + tick_count];
            if let Some(rel_end) = input[i + tick_count..].find(delim) {
                let code_body = &input[i + tick_count..i + tick_count + rel_end];
                if !code_body.is_empty() {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::InlineCode(code_body.trim().to_string()));
                    i = i + tick_count + rel_end + tick_count;
                    continue;
                }
            }
        }

        // Inline math `$...$` (not `$$`, no leading/trailing space, not currency `$5`)
        if bytes[i] == b'$' && bytes.get(i + 1) != Some(&b'$') {
            if let Some(rel_end) = find_inline_math_close(&input[i + 1..]) {
                let formula = &input[i + 1..i + 1 + rel_end];
                let after = input.as_bytes().get(i + 1 + rel_end + 1).copied();
                let valid = !formula.is_empty()
                    && !formula.starts_with(' ')
                    && !formula.ends_with(' ')
                    && !after.is_some_and(|b| b.is_ascii_digit())
                    && !formula
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '.' || c == ',');
                if valid {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::InlineMath(formula.to_string()));
                    i = i + 1 + rel_end + 1;
                    continue;
                }
            }
        }

        // Footnote ref `[^label]`
        if input[i..].starts_with("[^") {
            if let Some(rel_end) = input[i + 2..].find(']') {
                let label = &input[i + 2..i + 2 + rel_end];
                if !label.is_empty() && !label.contains('\n') && !label.contains('[') {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::FootnoteRef(label.trim().to_string()));
                    i = i + 2 + rel_end + 1;
                    continue;
                }
            }
        }

        // Inline link `[label](url)` or reference link `[label][ref]`
        if bytes[i] == b'[' {
            if let Some((label, href, consumed)) = parse_link_at(&input[i..], link_refs) {
                flush_plain(&mut plain, &mut out);
                out.push(InlineSpan::Link { label, href });
                i += consumed;
                continue;
            }
        }

        // Strong+Emphasis `***...***`
        if input[i..].starts_with("***") {
            if let Some(rel_end) = input[i + 3..].find("***") {
                if rel_end > 0 {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::StrongEmphasis(
                        input[i + 3..i + 3 + rel_end].to_string(),
                    ));
                    i += 6 + rel_end;
                    continue;
                }
            }
        }

        // Strong `**...**` or `__...__`
        if input[i..].starts_with("**") || input[i..].starts_with("__") {
            let delim = &input[i..i + 2];
            if let Some(rel_end) = input[i + 2..].find(delim) {
                if rel_end > 0 {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::Strong(
                        input[i + 2..i + 2 + rel_end].to_string(),
                    ));
                    i += 4 + rel_end;
                    continue;
                }
            }
        }

        // Strikethrough `~~...~~`
        if input[i..].starts_with("~~") {
            if let Some(rel_end) = input[i + 2..].find("~~") {
                if rel_end > 0 {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::Strike(
                        input[i + 2..i + 2 + rel_end].to_string(),
                    ));
                    i += 4 + rel_end;
                    continue;
                }
            }
        }

        // Highlight `==...==`
        if input[i..].starts_with("==") {
            if let Some(rel_end) = input[i + 2..].find("==") {
                if rel_end > 0 {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::Highlight(
                        input[i + 2..i + 2 + rel_end].to_string(),
                    ));
                    i += 4 + rel_end;
                    continue;
                }
            }
        }

        // Emphasis `*...*` or `_..._`
        if (bytes[i] == b'*' && bytes.get(i + 1) != Some(&b'*') && bytes.get(i + 1) != Some(&b' '))
            || (bytes[i] == b'_'
                && bytes.get(i + 1) != Some(&b'_')
                && (i == 0
                    || !input[..i]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_alphanumeric)))
        {
            let delim = bytes[i] as char;
            if let Some(rel_end) = input[i + 1..].find(delim) {
                if rel_end > 0 {
                    let inner = &input[i + 1..i + 1 + rel_end];
                    if !inner.ends_with(' ') {
                        flush_plain(&mut plain, &mut out);
                        out.push(InlineSpan::Emphasis(inner.to_string()));
                        i += 2 + rel_end;
                        continue;
                    }
                }
            }
        }

        // Subscript `~text~`
        if bytes[i] == b'~' && bytes.get(i + 1) != Some(&b'~') {
            if let Some(rel_end) = input[i + 1..].find('~') {
                let inner = &input[i + 1..i + 1 + rel_end];
                if !inner.is_empty() && !inner.contains(' ') {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::Sub(inner.to_string()));
                    i += 2 + rel_end;
                    continue;
                }
            }
        }

        // Superscript `^text^`
        if bytes[i] == b'^' {
            if let Some(rel_end) = input[i + 1..].find('^') {
                let inner = &input[i + 1..i + 1 + rel_end];
                if !inner.is_empty() && !inner.contains(' ') {
                    flush_plain(&mut plain, &mut out);
                    out.push(InlineSpan::Sup(inner.to_string()));
                    i += 2 + rel_end;
                    continue;
                }
            }
        }

        let ch = input[i..].chars().next().unwrap();
        plain.push(ch);
        i += ch.len_utf8();
    }

    flush_plain(&mut plain, &mut out);
    out
}

fn find_inline_math_close(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'$' {
            if bytes.get(i + 1) == Some(&b'$') {
                i += 2;
                continue;
            }
            return Some(i);
        }
        i += 1;
    }
    None
}

fn parse_link_at(
    slice: &str,
    link_refs: &HashMap<String, String>,
) -> Option<(String, String, usize)> {
    let close_bracket = slice[1..].find(']')?;
    let label = &slice[1..1 + close_bracket];
    if label.is_empty() || label.contains('\n') {
        return None;
    }
    let after = &slice[2 + close_bracket..];
    if let Some(rest) = after.strip_prefix('(') {
        let mut depth = 0usize;
        for (idx, ch) in rest.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    if depth == 0 {
                        let dest = rest[..idx]
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .trim_matches(|c| c == '<' || c == '>');
                        return Some((
                            label.to_string(),
                            dest.to_string(),
                            2 + close_bracket + 1 + idx + 1,
                        ));
                    }
                    depth -= 1;
                }
                '\n' => return None,
                _ => {}
            }
        }
    } else if let Some(rest) = after.strip_prefix('[') {
        if let Some(end_ref) = rest.find(']') {
            let ref_key = if end_ref == 0 {
                label.trim().to_ascii_lowercase()
            } else {
                rest[..end_ref].trim().to_ascii_lowercase()
            };
            if let Some(url) = link_refs.get(&ref_key) {
                return Some((
                    label.to_string(),
                    url.clone(),
                    2 + close_bracket + 1 + end_ref + 1,
                ));
            }
        }
    }
    None
}
