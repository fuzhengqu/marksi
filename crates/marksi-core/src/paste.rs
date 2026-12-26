use regex::Regex;

use crate::table_model::{ColumnAlign, TableModel};

/// Smart paste transform for Markdown writing:
/// 1. Pasting an `http(s)://` URL while plain text is selected wraps `[selection](url)`.
/// 2. Pasting TSV data (from Excel / Sheets) converts into a GFM pipe table.
/// 3. Pasting HTML converts common rich-text structure to clean GFM Markdown.
pub fn transform_smart_paste(pasted_text: &str, selected_text: &str) -> String {
    let trimmed = pasted_text.trim();
    if !selected_text.trim().is_empty()
        && is_single_http_url(trimmed)
        && !is_single_http_url(selected_text.trim())
        && !selected_text.contains('\n')
    {
        return format!("[{selected_text}]({trimmed})");
    }

    if let Some(table_md) = try_tsv_to_markdown_table(pasted_text) {
        return table_md;
    }

    pasted_text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn is_single_http_url(text: &str) -> bool {
    (text.starts_with("https://") || text.starts_with("http://"))
        && !text.chars().any(char::is_whitespace)
        && url::Url::parse(text).is_ok()
}

pub fn try_tsv_to_markdown_table(raw: &str) -> Option<String> {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if lines.len() < 2 {
        return None;
    }
    let cols = lines[0].split('\t').count();
    if cols < 2 {
        return None;
    }
    if !lines.iter().all(|line| line.split('\t').count() == cols) {
        return None;
    }
    let headers: Vec<String> = lines[0].split('\t').map(|s| s.trim().to_string()).collect();
    let rows: Vec<Vec<String>> = lines[1..]
        .iter()
        .map(|line| line.split('\t').map(|s| s.trim().to_string()).collect())
        .collect();
    let table = TableModel {
        source_range: 0..0,
        start_line: 1,
        end_line: lines.len() + 1,
        headers,
        alignments: vec![ColumnAlign::None; cols],
        rows,
    };
    Some(table.to_markdown())
}

/// Converts basic HTML clipboard snippets (headings, strong, em, code, links,
/// paragraphs, lists) into clean GFM Markdown.
pub fn html_to_markdown(html: &str) -> String {
    let mut out = html.replace("\r\n", "\n");
    // Strip scripts and styles completely before conversion.
    let strip_re =
        Regex::new(r"(?is)<(?:script|style|head|meta|link)\b[^>]*>.*?</(?:script|style|head)>")
            .expect("strip re");
    out = strip_re.replace_all(&out, "").into_owned();

    let link_re =
        Regex::new(r#"(?is)<a\b[^>]*href\s*=\s*["']([^"']+)["'][^>]*>(.*?)</a>"#).expect("link re");
    out = link_re.replace_all(&out, "[$2]($1)").into_owned();

    for level in 1..=6 {
        let hashes = "#".repeat(level);
        let re = Regex::new(&format!(r"(?is)<h{level}\b[^>]*>(.*?)</h{level}>")).expect("h re");
        out = re
            .replace_all(&out, format!("\n\n{hashes} $1\n\n"))
            .into_owned();
    }

    let replacements = [
        (r"(?is)<(?:strong|b)\b[^>]*>(.*?)</(?:strong|b)>", "**$1**"),
        (r"(?is)<(?:em|i)\b[^>]*>(.*?)</(?:em|i)>", "*$1*"),
        (r"(?is)<(?:del|s)\b[^>]*>(.*?)</(?:del|s)>", "~~$1~~"),
        (r"(?is)<code\b[^>]*>(.*?)</code>", "`$1`"),
        (r"(?is)<li\b[^>]*>(.*?)</li>", "\n- $1"),
        (r"(?is)<br\s*/?>", "\n"),
        (r"(?is)</p>", "\n\n"),
        (r"(?is)<[^>]+>", ""),
    ];
    for (pat, rep) in replacements {
        let re = Regex::new(pat).expect("rep re");
        out = re.replace_all(&out, rep).into_owned();
    }

    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let multi_blank = Regex::new(r"\n{3,}").expect("blank re");
    multi_blank.replace_all(decoded.trim(), "\n\n").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_selected_text_with_pasted_url() {
        assert_eq!(
            transform_smart_paste("https://example.com/docs", "Read docs"),
            "[Read docs](https://example.com/docs)"
        );
    }

    #[test]
    fn converts_tsv_clipboard_to_gfm_table() {
        let tsv = "Item\tCount\nApple\t3\nPear\t5";
        let md = transform_smart_paste(tsv, "");
        assert!(md.contains("| Item"));
        assert!(md.contains("| Apple"));
    }

    #[test]
    fn converts_html_to_markdown_safely() {
        let html = "<script>alert(1)</script><h2>Title</h2><p>Hello <strong>world</strong> <a href=\"https://a.test\">link</a></p>";
        let md = html_to_markdown(html);
        assert!(!md.contains("alert"));
        assert!(md.contains("## Title"));
        assert!(md.contains("**world**"));
        assert!(md.contains("[link](https://a.test)"));
    }
}
