use std::ops::Range;

use crate::document::{DocumentBuffer, Selection};
use crate::markdown::extract_code_fences;
pub use crate::smart_typing_catalog::*;
use crate::strict_markdown::extract_front_matter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatCommand {
    Bold,
    Italic,
    Strikethrough,
    Highlight,
    InlineCode,
    InlineMath,
    Link,
    WikiLink,
    Heading(u8),
    Blockquote,
    BulletList,
    OrderedList,
    TaskList,
    CodeBlock,
    MathBlock,
    MermaidBlock,
    Table,
    AlertNote,
    AlertTip,
    AlertWarning,
    Divider,
    Toc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionTrigger {
    Slash { range: Range<usize>, query: String },
    WikiLink { range: Range<usize>, query: String },
    Tag { range: Range<usize>, query: String },
    Emoji { range: Range<usize>, query: String },
}

/// Inspects text before `caret_byte` to determine whether `/` slash commands,
/// `[[` wikilink autocomplete, `#` tag autocomplete, or `:` emoji autocomplete
/// should open. Always returns `None` inside code fences, inline code, or front matter.
pub fn detect_completion_trigger(source: &str, caret_byte: usize) -> Option<CompletionTrigger> {
    if caret_byte > source.len() || !source.is_char_boundary(caret_byte) {
        return None;
    }
    if is_in_literal_context(source, caret_byte) {
        return None;
    }
    let line_start = source[..caret_byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let prefix = &source[line_start..caret_byte];

    // 1. Slash command at line start or after whitespace.
    if let Some(slash_rel) = prefix.rfind('/') {
        let before = &prefix[..slash_rel];
        let query = &prefix[slash_rel + 1..];
        if (before.trim().is_empty()) && !query.contains(char::is_whitespace) && query.len() <= 24 {
            return Some(CompletionTrigger::Slash {
                range: (line_start + slash_rel)..caret_byte,
                query: query.to_string(),
            });
        }
    }

    // 2. `[[` WikiLink completion.
    if let Some(wiki_rel) = prefix.rfind("[[") {
        let query = &prefix[wiki_rel + 2..];
        if !query.contains("]]") && query.len() <= 80 {
            return Some(CompletionTrigger::WikiLink {
                range: (line_start + wiki_rel)..caret_byte,
                query: query.to_string(),
            });
        }
    }

    // 3. `#tag` completion (must not be ATX heading `# ` at line start).
    if let Some(hash_rel) = prefix.rfind('#') {
        let before = &prefix[..hash_rel];
        let query = &prefix[hash_rel + 1..];
        let after_boundary = before.is_empty()
            || before
                .chars()
                .last()
                .is_some_and(|c| c.is_whitespace() || matches!(c, '(' | '（' | '[' | '【'));
        let not_heading = !before.trim().is_empty() || !query.is_empty();
        if after_boundary
            && not_heading
            && !query.is_empty()
            && !query.starts_with('#')
            && !query.contains(char::is_whitespace)
            && query.len() <= 40
        {
            return Some(CompletionTrigger::Tag {
                range: (line_start + hash_rel)..caret_byte,
                query: query.to_string(),
            });
        }
    }

    // 4. `:emoji` completion.
    if let Some(colon_rel) = prefix.rfind(':') {
        let before = &prefix[..colon_rel];
        let query = &prefix[colon_rel + 1..];
        let after_boundary =
            before.is_empty() || before.chars().last().is_some_and(char::is_whitespace);
        if after_boundary
            && query.len() >= 2
            && query.len() <= 24
            && query
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '+')
        {
            return Some(CompletionTrigger::Emoji {
                range: (line_start + colon_rel)..caret_byte,
                query: query.to_string(),
            });
        }
    }

    None
}

pub fn is_in_literal_context(source: &str, byte_offset: usize) -> bool {
    if let Some(fm) = extract_front_matter(source) {
        if byte_offset < fm.block_len {
            return true;
        }
    }
    if extract_code_fences(source)
        .iter()
        .any(|f| f.byte_range.contains(&byte_offset))
    {
        return true;
    }
    let line_start = source[..byte_offset]
        .rfind('\n')
        .map(|i| i + 1)
        .unwrap_or(0);
    let backticks_before = source[line_start..byte_offset]
        .chars()
        .filter(|&c| c == '`')
        .count();
    backticks_before % 2 == 1
}

/// Computes CJK-aware smart quote replacement (`"` -> `“` or `”`) fixing the
/// legacy bug where typing `"` right after a Chinese character emitted `”`.
pub fn smart_quote_for_context(source: &str, caret_byte: usize, ch: char) -> char {
    let (open_q, close_q) = if ch == '"' {
        ('“', '”')
    } else {
        ('‘', '’')
    };
    let para_start = source[..caret_byte]
        .rfind("\n\n")
        .map(|i| i + 2)
        .unwrap_or(0);
    let prior = &source[para_start..caret_byte];
    let open_count = prior.chars().filter(|&c| c == open_q).count();
    let close_count = prior.chars().filter(|&c| c == close_q).count();
    if open_count > close_count {
        close_q
    } else {
        open_q
    }
}

/// Plans smart typing insertion for a single character across all cursors,
/// respecting IME composition suppression and literal code blocks.
pub fn apply_typed_char(
    buffer: &mut DocumentBuffer,
    ch: char,
    auto_pair: bool,
    smart_punctuation: bool,
    ime_composing: bool,
) {
    if ime_composing {
        buffer.insert_at_all_cursors(&ch.to_string());
        return;
    }

    let snapshot = buffer.text();
    let selections: Vec<Selection> = buffer.selections().to_vec();

    // Smart dashes (`--` -> `–`, `---` -> `—`) skipping CLI flags like `--opt`.
    if smart_punctuation && ch == '-' && selections.len() == 1 && selections[0].is_empty() {
        let pos = selections[0].head;
        if !is_in_literal_context(&snapshot, pos) {
            let line_start = snapshot[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let before = &snapshot[line_start..pos];
            let trimmed_before = before.trim_start();
            let is_line_leading = trimmed_before.chars().all(|c| c == '-' || c == '–');
            if !is_line_leading {
                if before.ends_with('–') {
                    buffer.replace_byte_range((pos - '–'.len_utf8())..pos, "—");
                    return;
                }
                if before.ends_with('-') && !before.ends_with(" -") && before.len() >= 2 {
                    let prev_char = before[..before.len() - 1].chars().last();
                    if prev_char.is_some_and(|c| !c.is_whitespace() && c != '-') {
                        buffer.replace_byte_range((pos - 1)..pos, "–");
                        return;
                    }
                }
            }
        }
    }

    // Smart quotes (CJK-safe parity tracking).
    if smart_punctuation && (ch == '"' || ch == '\'') {
        let mut edits = Vec::with_capacity(selections.len());
        for sel in &selections {
            let range = sel.range();
            if is_in_literal_context(&snapshot, range.start) {
                edits.push((range, ch.to_string()));
            } else if !sel.is_empty() {
                let (o, c) = if ch == '"' {
                    ('“', '”')
                } else {
                    ('‘', '’')
                };
                edits.push((range.clone(), format!("{o}{}{c}", &snapshot[range])));
            } else {
                let q = smart_quote_for_context(&snapshot, range.start, ch);
                edits.push((range, q.to_string()));
            }
        }
        buffer.apply_multi_edits(&edits);
        return;
    }

    // Multi-cursor auto-pair.
    if auto_pair {
        if let Some(closing) = pair_closing(ch) {
            let mut edits = Vec::with_capacity(selections.len());
            let mut all_empty_paired = true;
            for sel in &selections {
                let range = sel.range();
                if is_in_literal_context(&snapshot, range.start) {
                    edits.push((range, ch.to_string()));
                    all_empty_paired = false;
                } else if !sel.is_empty() {
                    edits.push((range.clone(), format!("{ch}{}{closing}", &snapshot[range])));
                    all_empty_paired = false;
                } else {
                    edits.push((range, format!("{ch}{closing}")));
                }
            }
            buffer.apply_multi_edits(&edits);
            if all_empty_paired {
                let adjusted: Vec<Selection> = buffer
                    .selections()
                    .iter()
                    .map(|s| Selection::caret(s.head.saturating_sub(closing.len_utf8())))
                    .collect();
                buffer.set_selections(adjusted);
            }
            return;
        }
    }

    buffer.insert_at_all_cursors(&ch.to_string());
}

fn pair_closing(ch: char) -> Option<char> {
    match ch {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '*' => Some('*'),
        '_' => Some('_'),
        '~' => Some('~'),
        '`' => Some('`'),
        '$' => Some('$'),
        _ => None,
    }
}

/// Applies a Markdown formatting command across ALL active selections while
/// refusing to corrupt text inside fenced/inline code blocks.
pub fn apply_format_command(buffer: &mut DocumentBuffer, cmd: FormatCommand) {
    let snapshot = buffer.text();
    let selections: Vec<Selection> = buffer.selections().to_vec();

    match cmd {
        FormatCommand::Bold
        | FormatCommand::Italic
        | FormatCommand::Strikethrough
        | FormatCommand::Highlight
        | FormatCommand::InlineCode
        | FormatCommand::InlineMath => {
            let (open, close) = match cmd {
                FormatCommand::Bold => ("**", "**"),
                FormatCommand::Italic => ("*", "*"),
                FormatCommand::Strikethrough => ("~~", "~~"),
                FormatCommand::Highlight => ("==", "=="),
                FormatCommand::InlineCode => ("`", "`"),
                FormatCommand::InlineMath => ("$", "$"),
                _ => unreachable!(),
            };
            let mut edits = Vec::new();
            for sel in &selections {
                let range = sel.range();
                if is_in_literal_context(&snapshot, range.start) {
                    continue;
                }
                let inner = &snapshot[range.clone()];
                if inner.starts_with(open)
                    && inner.ends_with(close)
                    && inner.len() >= open.len() + close.len()
                {
                    let unwrapped = &inner[open.len()..inner.len() - close.len()];
                    edits.push((range, unwrapped.to_string()));
                } else {
                    edits.push((range, format!("{open}{inner}{close}")));
                }
            }
            buffer.apply_multi_edits(&edits);
        }
        FormatCommand::Link => {
            let mut edits = Vec::new();
            for sel in &selections {
                let range = sel.range();
                let inner = &snapshot[range.clone()];
                let label = if inner.is_empty() { "link" } else { inner };
                edits.push((range, format!("[{label}](https://)")));
            }
            buffer.apply_multi_edits(&edits);
        }
        FormatCommand::WikiLink => {
            let mut edits = Vec::new();
            for sel in &selections {
                let range = sel.range();
                let inner = &snapshot[range.clone()];
                edits.push((range, format!("[[{inner}]]")));
            }
            buffer.apply_multi_edits(&edits);
        }
        FormatCommand::Heading(level) => {
            let prefix = format!("{} ", "#".repeat(level.clamp(1, 6) as usize));
            toggle_line_prefix(buffer, &prefix);
        }
        FormatCommand::Blockquote => toggle_line_prefix(buffer, "> "),
        FormatCommand::BulletList => toggle_line_prefix(buffer, "- "),
        FormatCommand::OrderedList => toggle_line_prefix(buffer, "1. "),
        FormatCommand::TaskList => toggle_line_prefix(buffer, "- [ ] "),
        FormatCommand::CodeBlock => buffer.insert_at_all_cursors("\n```rust\n\n```\n"),
        FormatCommand::MathBlock => buffer.insert_at_all_cursors("\n$$\n\n$$\n"),
        FormatCommand::MermaidBlock => buffer
            .insert_at_all_cursors("\n```mermaid\nflowchart LR\n    A[Start] --> B[End]\n```\n"),
        FormatCommand::Table => buffer.insert_at_all_cursors(
            "\n| Col 1 | Col 2 | Col 3 |\n| --- | --- | --- |\n|  |  |  |\n",
        ),
        FormatCommand::AlertNote => buffer.insert_at_all_cursors("\n> [!NOTE]\n> "),
        FormatCommand::AlertTip => buffer.insert_at_all_cursors("\n> [!TIP]\n> "),
        FormatCommand::AlertWarning => buffer.insert_at_all_cursors("\n> [!WARNING]\n> "),
        FormatCommand::Divider => buffer.insert_at_all_cursors("\n---\n"),
        FormatCommand::Toc => buffer.insert_at_all_cursors("\n[TOC]\n"),
    }
}

fn toggle_line_prefix(buffer: &mut DocumentBuffer, prefix: &str) {
    let snapshot = buffer.text();
    let mut line_starts: Vec<usize> = buffer
        .selections()
        .iter()
        .map(|sel| {
            let start = sel.range().start;
            snapshot[..start].rfind('\n').map(|i| i + 1).unwrap_or(0)
        })
        .collect();
    line_starts.sort_unstable();
    line_starts.dedup();
    let edits: Vec<(Range<usize>, String)> = line_starts
        .into_iter()
        .filter(|&start| !is_in_literal_context(&snapshot, start))
        .map(|start| {
            let rest = &snapshot[start..];
            if rest.starts_with(prefix) {
                (start..(start + prefix.len()), String::new())
            } else {
                (start..start, prefix.to_string())
            }
        })
        .collect();
    buffer.apply_multi_edits(&edits);
}
