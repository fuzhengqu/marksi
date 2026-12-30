use gpui::{div, prelude::*, px, AnyElement, FontWeight, Hsla};
use marksi_core::settings::ResolvedTheme;
use marksi_render::highlight::highlight_code;

use crate::theme::{hex, StudioPalette, FONT_MONO};

/// Renders a single source code line inside a fenced code block (Source or Live Preview)
/// using exact `tokens.css` syntax colors (or dark-card `hljs` palette in Reading view).
pub fn render_highlighted_code_line(
    line: &str,
    lang: &str,
    font_px: f32,
    reading_dark_card: bool,
    pal: &StudioPalette,
) -> AnyElement {
    if line.is_empty() {
        return div()
            .min_h(px(font_px * 1.65))
            .font_family(FONT_MONO)
            .text_size(px(font_px))
            .child(" ")
            .into_any_element();
    }

    let tokens = tokenize_code_line(line, lang, reading_dark_card, pal);
    div()
        .w_full()
        .min_h(px(font_px * 1.65))
        .flex()
        .flex_wrap()
        .font_family(FONT_MONO)
        .text_size(px(font_px))
        .children(tokens.into_iter().map(|(text, color, bold, italic)| {
            let mut el = div().text_color(color).child(text);
            if bold {
                el = el.font_weight(FontWeight::BOLD);
            }
            if italic {
                el = el.italic();
            }
            el
        }))
        .into_any_element()
}

/// Renders all lines of a fenced code block for Live Preview (light/dark card
/// using `tokens.css` syntax colors) or Reading View (dark `#20252a` card with `hljs` colors).
pub fn render_highlighted_code_block(
    code: &str,
    lang: &str,
    font_px: f32,
    reading_dark_card: bool,
    pal: &StudioPalette,
) -> Vec<AnyElement> {
    if code.is_empty() {
        return vec![div().min_h(px(font_px * 1.5)).child(" ").into_any_element()];
    }
    let lines: Vec<&str> = code.split('\n').collect();
    if is_common_js_like(lang) || lang.is_empty() {
        return lines
            .into_iter()
            .map(|l| render_highlighted_code_line(l, lang, font_px, reading_dark_card, pal))
            .collect();
    }
    let theme_for_syntect = if reading_dark_card {
        ResolvedTheme::Dark
    } else {
        pal.resolved
    };
    let hl_lines = highlight_code(code, lang, theme_for_syntect);
    hl_lines
        .into_iter()
        .map(|spans| {
            if spans.is_empty() {
                return div()
                    .min_h(px(font_px * 1.65))
                    .font_family(FONT_MONO)
                    .text_size(px(font_px))
                    .child(" ")
                    .into_any_element();
            }
            div()
                .w_full()
                .min_h(px(font_px * 1.65))
                .flex()
                .flex_wrap()
                .font_family(FONT_MONO)
                .text_size(px(font_px))
                .children(spans.into_iter().map(|s| {
                    let color = map_rgb_to_token(s.r, s.g, s.b, reading_dark_card, pal);
                    let mut d = div().text_color(color).child(s.text);
                    if s.bold {
                        d = d.font_weight(FontWeight::BOLD);
                    }
                    if s.italic {
                        d = d.italic();
                    }
                    d
                }))
                .into_any_element()
        })
        .collect()
}

fn is_common_js_like(lang: &str) -> bool {
    matches!(
        lang.to_ascii_lowercase().as_str(),
        "ts" | "tsx"
            | "typescript"
            | "js"
            | "jsx"
            | "javascript"
            | "rust"
            | "rs"
            | "python"
            | "py"
            | "go"
    )
}

struct CodeColors {
    default_fg: Hsla,
    keyword: Hsla,
    string: Hsla,
    number: Hsla,
    function: Hsla,
    variable: Hsla,
    comment: Hsla,
    type_name: Hsla,
}

fn code_colors(reading_dark_card: bool, pal: &StudioPalette) -> CodeColors {
    if reading_dark_card {
        CodeColors {
            default_fg: hex("#e6edf3"),
            keyword: hex("#d3a2df"),
            string: hex("#a8d08d"),
            number: hex("#e0b07f"),
            function: hex("#78c6b5"),
            variable: hex("#d8dee4"),
            comment: hex("#7f8c9b"),
            type_name: hex("#8fc7e8"),
        }
    } else {
        CodeColors {
            default_fg: pal.fg,
            keyword: pal.syntax_keyword,
            string: pal.syntax_string,
            number: pal.syntax_number,
            function: pal.syntax_function,
            variable: pal.syntax_variable,
            comment: pal.fg_faint,
            type_name: pal.syntax_type,
        }
    }
}

/// Lightweight tokenizer producing exact `tokens.css` colors for TS/JS/Rust/Py/Go
/// matching the `assets/readme/{zh,en}/{live-preview,source}.webp` screenshots
/// (`const`/`await`/`for`/`of` purple, identifiers/calls teal, strings green).
fn tokenize_code_line(
    line: &str,
    _lang: &str,
    reading_dark_card: bool,
    pal: &StudioPalette,
) -> Vec<(String, Hsla, bool, bool)> {
    let c = code_colors(reading_dark_card, pal);
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        // Line comment `//` or `#`
        if line[i..].starts_with("//") {
            out.push((line[i..].to_string(), c.comment, false, true));
            break;
        }
        // Quoted string
        if bytes[i] == b'"' || bytes[i] == b'\'' || bytes[i] == b'`' {
            let quote = bytes[i];
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push((line[start..i].to_string(), c.string, false, false));
            continue;
        }
        // Numbers
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            out.push((line[start..i].to_string(), c.number, false, false));
            continue;
        }
        // Identifiers / keywords
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' || bytes[i] == b'$' {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
            {
                i += 1;
            }
            let word = &line[start..i];
            let prev_is_dot = start > 0 && bytes[start - 1] == b'.';
            let next_is_paren = bytes.get(i) == Some(&b'(');
            let color = if is_keyword(word) {
                c.keyword
            } else if prev_is_dot {
                c.default_fg
            } else if next_is_paren
                || word
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_uppercase())
            {
                if word
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_uppercase())
                    && !next_is_paren
                {
                    c.type_name
                } else {
                    c.function
                }
            } else if is_binding_decl_before(line, start) {
                c.function
            } else {
                c.variable
            };
            out.push((word.to_string(), color, false, false));
            continue;
        }
        // Operators vs punctuation
        let ch = line[i..].chars().next().unwrap();
        let color = if matches!(
            ch,
            '=' | '+' | '-' | '*' | '/' | '!' | '<' | '>' | '&' | '|'
        ) {
            c.keyword
        } else {
            c.default_fg
        };
        let end = i + ch.len_utf8();
        out.push((line[i..end].to_string(), color, false, false));
        i = end;
    }

    out
}

fn is_binding_decl_before(line: &str, word_start: usize) -> bool {
    let before = line[..word_start].trim_end();
    before.ends_with("const")
        || before.ends_with("let")
        || before.ends_with("var")
        || before.ends_with("fn")
        || before.ends_with("function")
        || before.ends_with("def")
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "const"
            | "let"
            | "var"
            | "function"
            | "return"
            | "async"
            | "await"
            | "for"
            | "of"
            | "in"
            | "while"
            | "if"
            | "else"
            | "switch"
            | "case"
            | "break"
            | "continue"
            | "import"
            | "export"
            | "from"
            | "default"
            | "new"
            | "try"
            | "catch"
            | "throw"
            | "class"
            | "interface"
            | "type"
            | "enum"
            | "pub"
            | "fn"
            | "struct"
            | "impl"
            | "trait"
            | "match"
            | "use"
            | "mod"
            | "mut"
            | "ref"
            | "def"
            | "lambda"
            | "true"
            | "false"
            | "null"
            | "undefined"
            | "None"
            | "Some"
            | "Ok"
            | "Err"
    )
}

fn map_rgb_to_token(r: u8, g: u8, b: u8, _reading_dark_card: bool, _pal: &StudioPalette) -> Hsla {
    let val = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF;
    gpui::rgba(val).into()
}
