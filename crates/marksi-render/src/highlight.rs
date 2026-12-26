use std::sync::OnceLock;

use marksi_core::settings::ResolvedTheme;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Color, Style, Theme, ThemeSet};
use syntect::parsing::{SyntaxReference, SyntaxSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightedSpan {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub bold: bool,
    pub italic: bool,
    pub text: String,
}

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
static THEME_SET: OnceLock<ThemeSet> = OnceLock::new();

fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn theme_for(resolved: ResolvedTheme) -> &'static Theme {
    let themes = THEME_SET.get_or_init(ThemeSet::load_defaults);
    let key = match resolved {
        ResolvedTheme::Light | ResolvedTheme::Sepia => "InspiredGitHub",
        ResolvedTheme::Dark | ResolvedTheme::Contrast => "base16-ocean.dark",
    };
    themes
        .themes
        .get(key)
        .or_else(|| themes.themes.values().next())
        .expect("default syntect themes")
}

fn find_syntax(language: &str) -> &'static SyntaxReference {
    let set = syntax_set();
    let lowered = language.trim().to_ascii_lowercase();
    let norm = match lowered.as_str() {
        "ts" | "tsx" => "js",
        "jsx" => "js",
        "sh" | "zsh" | "shell" => "bash",
        "py" => "python",
        "rs" => "rust",
        "yml" => "yaml",
        "md" => "markdown",
        "dockerfile" => "sh",
        other => other,
    };
    set.find_syntax_by_token(norm)
        .or_else(|| set.find_syntax_by_extension(norm))
        .unwrap_or_else(|| set.find_syntax_plain_text())
}

/// Highlights code lines into pure-Rust RGB spans suitable for direct GPUI
/// rendering or standalone HTML emission.
pub fn highlight_code(
    code: &str,
    language: &str,
    resolved_theme: ResolvedTheme,
) -> Vec<Vec<HighlightedSpan>> {
    let set = syntax_set();
    let syntax = find_syntax(language);
    let theme = theme_for(resolved_theme);
    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut result = Vec::new();

    for line in code.split_inclusive('\n') {
        let mut line_spans = Vec::new();
        match highlighter.highlight_line(line, set) {
            Ok(ranges) => {
                for (style, text) in ranges {
                    let clean = text.trim_end_matches(['\r', '\n']);
                    if clean.is_empty() {
                        continue;
                    }
                    line_spans.push(span_from_style(style, clean));
                }
            }
            Err(_) => {
                line_spans.push(HighlightedSpan {
                    r: 220,
                    g: 224,
                    b: 230,
                    bold: false,
                    italic: false,
                    text: line.trim_end_matches(['\r', '\n']).to_string(),
                });
            }
        }
        result.push(line_spans);
    }

    if code.is_empty() {
        result.push(Vec::new());
    }
    result
}

/// Renders highlighted code as static HTML `<span>` markup with all text escaped.
pub fn highlight_code_html(code: &str, language: &str, resolved_theme: ResolvedTheme) -> String {
    let lines = highlight_code(code, language, resolved_theme);
    let mut html = String::with_capacity(code.len() * 2);
    for (idx, spans) in lines.iter().enumerate() {
        if idx > 0 {
            html.push('\n');
        }
        for span in spans {
            let escaped = escape_html(&span.text);
            html.push_str(&format!(
                "<span style=\"color:#{:02x}{:02x}{:02x}\">{escaped}</span>",
                span.r, span.g, span.b
            ));
        }
    }
    html
}

pub fn supported_languages() -> &'static [&'static str] {
    &[
        "text",
        "rust",
        "typescript",
        "javascript",
        "python",
        "go",
        "c",
        "cpp",
        "csharp",
        "java",
        "bash",
        "powershell",
        "sql",
        "json",
        "yaml",
        "toml",
        "html",
        "css",
        "xml",
        "diff",
        "markdown",
        "mermaid",
    ]
}

fn span_from_style(style: Style, text: &str) -> HighlightedSpan {
    let Color { r, g, b, .. } = style.foreground;
    HighlightedSpan {
        r,
        g,
        b,
        bold: style
            .font_style
            .contains(syntect::highlighting::FontStyle::BOLD),
        italic: style
            .font_style
            .contains(syntect::highlighting::FontStyle::ITALIC),
        text: text.to_string(),
    }
}

pub fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_rust_and_escapes_html_entities() {
        let html = highlight_code_html(
            "fn main() { let x = 1 < 2; }\n",
            "rust",
            ResolvedTheme::Dark,
        );
        assert!(html.contains("&lt;"));
        assert!(!html.contains(" 1 < 2"));
        assert!(html.contains("<span style=\"color:#"));
    }
}
