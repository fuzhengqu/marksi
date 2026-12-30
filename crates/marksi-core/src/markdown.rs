use std::collections::HashMap;

use comrak::nodes::NodeValue;
use comrak::{parse_document, Arena, Options};
use regex::Regex;
use ropey::Rope;
use serde::{Deserialize, Serialize};

pub use crate::markdown_blocks::{
    extract_code_fences, extract_math_spans, CodeFenceBlock, MathSpan,
};
use crate::strict_markdown::{extract_front_matter, normalize_lax_markdown};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineItem {
    pub level: u8,
    pub text: String,
    pub id: String,
    pub line: usize,
    pub word_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextStats {
    pub words: usize,
    pub chars: usize,
    pub lines: usize,
    pub reading_minutes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextDirection {
    Auto,
    Ltr,
    Rtl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    External(String),
    Anchor(String),
    WikiLink {
        target: String,
        heading: Option<String>,
    },
    Local {
        href: String,
        fragment: Option<String>,
    },
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageMarkdownAttrs {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fit: Option<String>,
}

pub fn comrak_options() -> Options<'static> {
    let mut options = Options::default();
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.superscript = true;
    options.extension.subscript = true;
    options.extension.footnotes = true;
    options.extension.alerts = true;
    options.extension.math_dollars = true;
    options.extension.front_matter_delimiter = Some("---".to_string());
    options.extension.wikilinks_title_after_pipe = true;
    options.extension.underline = false;
    options.extension.spoiler = false;
    options.parse.smart = false;
    options.render.r#unsafe = false;
    options.render.sourcepos = true;
    options
}

pub fn slugify_heading(value: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in value.trim().to_lowercase().chars() {
        if ch.is_alphanumeric() || ch == '_' {
            out.push(ch);
            last_dash = false;
        } else if (ch.is_whitespace() || ch == '-') && !out.is_empty() && !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "section".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Extracts document headings with unique anchor IDs, 1-based line numbers,
/// and per-section word counts.
pub fn extract_outline(source: &str, strict_mode: bool) -> Vec<OutlineItem> {
    let input = if strict_mode {
        source.to_string()
    } else {
        normalize_lax_markdown(source)
    };
    let arena = Arena::new();
    let root = parse_document(&arena, &input, &comrak_options());
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut raw_items: Vec<(u8, String, String, usize)> = Vec::new();

    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::Heading(heading) = &data.value {
            let text = collect_plain_text(node).trim().to_string();
            let base = slugify_heading(&text);
            let dup = seen.entry(base.clone()).or_insert(0);
            let id = if *dup == 0 {
                base
            } else {
                format!("{base}-{}", *dup)
            };
            *dup += 1;
            raw_items.push((heading.level, text, id, data.sourcepos.start.line.max(1)));
        }
    }

    let lines: Vec<&str> = source.lines().collect();
    let mut items = Vec::with_capacity(raw_items.len());
    for (idx, (level, text, id, line)) in raw_items.iter().enumerate() {
        let end_line = raw_items
            .get(idx + 1)
            .map(|next| next.3.saturating_sub(1))
            .unwrap_or(lines.len());
        let section_text = lines
            .get(line.saturating_sub(1)..end_line.min(lines.len()))
            .map(|slice| slice.join("\n"))
            .unwrap_or_default();
        items.push(OutlineItem {
            level: *level,
            text: text.clone(),
            id: id.clone(),
            line: *line,
            word_count: compute_text_stats(&section_text).words,
        });
    }
    items
}

fn collect_plain_text<'a>(node: &'a comrak::nodes::AstNode<'a>) -> String {
    let mut out = String::new();
    for child in node.descendants() {
        match &child.data.borrow().value {
            NodeValue::Text(t) => out.push_str(t),
            NodeValue::Code(c) => out.push_str(&c.literal),
            NodeValue::Math(m) => out.push_str(&m.literal),
            NodeValue::SoftBreak | NodeValue::LineBreak => out.push(' '),
            _ => {}
        }
    }
    out
}

fn count_words(chars: impl Iterator<Item = char>) -> usize {
    let mut words = 0usize;
    let mut in_latin_word = false;
    for ch in chars {
        if is_cjk_ideograph(ch) {
            words += 1;
            in_latin_word = false;
        } else if ch.is_alphanumeric() || ch == '\'' || ch == '-' {
            if !in_latin_word {
                words += 1;
                in_latin_word = true;
            }
        } else {
            in_latin_word = false;
        }
    }
    words
}

fn build_text_stats(words: usize, chars: usize, lines: usize) -> TextStats {
    let reading_minutes = if words == 0 {
        0
    } else {
        words.div_ceil(250).max(1)
    };
    TextStats {
        words,
        chars,
        lines,
        reading_minutes,
    }
}

/// Computes CJK-aware word count, character count, line count, and estimated
/// reading duration (250 words/min).
pub fn compute_text_stats(text: &str) -> TextStats {
    let words = count_words(text.chars());
    let chars = text.chars().count();
    let lines = if text.is_empty() {
        1
    } else {
        text.lines().count().max(1)
    };
    build_text_stats(words, chars, lines)
}

/// Same result as [`compute_text_stats`], computed directly from the Rope
/// chunks without allocating a full `String` copy (used by the status bar).
pub fn compute_rope_stats(rope: &Rope) -> TextStats {
    let words = count_words(rope.chars());
    let chars = rope.len_chars();
    let lines = if chars == 0 {
        1
    } else {
        let mut newlines = 0usize;
        let mut ends_with_newline = false;
        for chunk in rope.chunks() {
            newlines += chunk.bytes().filter(|&b| b == b'\n').count();
            if let Some(last) = chunk.chars().next_back() {
                ends_with_newline = last == '\n';
            }
        }
        if ends_with_newline {
            newlines.max(1)
        } else {
            newlines + 1
        }
    };
    build_text_stats(words, chars, lines)
}

fn is_cjk_ideograph(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
            | 0x3040..=0x30FF
            | 0xAC00..=0xD7AF
    )
}

pub fn resolve_text_direction(content: &str, pref: TextDirection) -> TextDirection {
    match pref {
        TextDirection::Ltr => TextDirection::Ltr,
        TextDirection::Rtl => TextDirection::Rtl,
        TextDirection::Auto => {
            let skip = extract_front_matter(content)
                .map(|f| f.block_len)
                .unwrap_or(0);
            for ch in content[skip..].chars() {
                let code = ch as u32;
                if matches!(
                    code,
                    0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF
                ) {
                    return TextDirection::Rtl;
                }
                if ch.is_alphabetic() {
                    return TextDirection::Ltr;
                }
            }
            TextDirection::Ltr
        }
    }
}

pub fn classify_link_target(href: &str) -> LinkTarget {
    let trimmed = href.trim();
    if trimmed.is_empty() {
        return LinkTarget::Unsupported(String::new());
    }
    if let Some(id) = trimmed.strip_prefix('#') {
        return LinkTarget::Anchor(id.to_string());
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        return LinkTarget::External(trimmed.to_string());
    }
    if Regex::new(r"^[a-z][a-z0-9+.-]*:")
        .expect("scheme re")
        .is_match(&lower)
    {
        return LinkTarget::Unsupported(trimmed.to_string());
    }
    let (path_part, fragment) = match trimmed.split_once('#') {
        Some((p, f)) => (
            p.trim(),
            Some(f.trim().to_string()).filter(|s| !s.is_empty()),
        ),
        None => (trimmed, None),
    };
    LinkTarget::Local {
        href: path_part.to_string(),
        fragment,
    }
}

pub fn parse_image_attrs(block: &str) -> ImageMarkdownAttrs {
    let mut attrs = ImageMarkdownAttrs {
        width: None,
        height: None,
        fit: None,
    };
    let trimmed = block.trim();
    let Some(inner) = trimmed.strip_prefix('{').and_then(|s| s.strip_suffix('}')) else {
        return attrs;
    };
    for token in inner.split_whitespace() {
        if let Some((key, val)) = token.split_once('=') {
            match key.to_ascii_lowercase().as_str() {
                "width" => {
                    if let Ok(px) = val.parse::<u32>() {
                        attrs.width = Some(px.clamp(24, 1600));
                    }
                }
                "height" => {
                    if let Ok(px) = val.parse::<u32>() {
                        attrs.height = Some(px.clamp(24, 1600));
                    }
                }
                "fit"
                    if val.eq_ignore_ascii_case("contain") || val.eq_ignore_ascii_case("cover") =>
                {
                    attrs.fit = Some(val.to_ascii_lowercase());
                }
                _ => {}
            }
        }
    }
    attrs
}

pub fn format_image_attrs(attrs: &ImageMarkdownAttrs) -> String {
    let mut parts = Vec::new();
    if let Some(w) = attrs.width {
        parts.push(format!("width={}", w.clamp(24, 1600)));
    }
    if let Some(h) = attrs.height {
        parts.push(format!("height={}", h.clamp(24, 1600)));
    }
    if let Some(ref fit) = attrs.fit {
        if fit == "contain" || fit == "cover" {
            parts.push(format!("fit={fit}"));
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{{{}}}", parts.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_outline_duplicate_ids_and_cjk_stats() {
        let md = "# 标题\n这是一段测试 hello world\n## 标题\n内容\n";
        let outline = extract_outline(md, true);
        assert_eq!(outline.len(), 2);
        assert_eq!(outline[0].id, "标题");
        assert_eq!(outline[1].id, "标题-1");
        let stats = compute_text_stats("你好世界 hello world");
        assert_eq!(stats.words, 6);
    }

    #[test]
    fn rope_stats_match_str_stats() {
        for sample in [
            "",
            "a",
            "a\n",
            "\n",
            "\n\n",
            "a\nb",
            "a\r\nb\r\n",
            "你好 world",
            "x\r",
            "a\n\n",
        ] {
            let rope = Rope::from_str(sample);
            assert_eq!(
                compute_rope_stats(&rope),
                compute_text_stats(sample),
                "sample {sample:?}"
            );
        }
    }

    #[test]
    fn skips_currency_and_code_in_math_spans() {
        let md = "Cost is $5 and $10.\nInline $E=mc^2$ works.\n```sh\necho $HOME $USER\n```\n$$\n\\frac{1}{2}\n$$\n";
        let spans = extract_math_spans(md);
        assert_eq!(spans.len(), 2);
        assert!(!spans[0].display);
        assert_eq!(spans[0].formula, "E=mc^2");
        assert!(spans[1].display);
    }
}
