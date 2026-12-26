use std::collections::HashSet;

use ammonia::Builder;
use comrak::{markdown_to_html, Options};
use marksi_core::i18n::{tr, Language};
use marksi_core::markdown::{comrak_options, extract_code_fences, extract_math_spans};
use marksi_core::settings::{ExportOptions, ResolvedTheme};
use marksi_core::strict_markdown::{extract_front_matter, normalize_lax_markdown};

use crate::highlight::{escape_html, highlight_code_html};
use crate::math::render_math_svg;
use crate::mermaid::render_mermaid_svg;

#[derive(Debug, Clone)]
pub struct HtmlExportRequest<'a> {
    pub title: &'a str,
    pub content: &'a str,
    pub language: Language,
    pub strict_mode: bool,
    pub raw_html: bool,
    pub export_options: &'a ExportOptions,
}

const STANDALONE_STYLES: &str = r#"
:root { color-scheme: light; }
* { box-sizing: border-box; }
html { background: #fbfbfa; }
body {
  margin: 0;
  padding: 56px 24px 88px;
  background: #fbfbfa;
  color: #26282b;
  font-family: "Segoe UI Variable Text", "Segoe UI", "Microsoft YaHei", "Noto Sans CJK SC", system-ui, sans-serif;
  font-size: 16px;
  line-height: 1.75;
}
.markdown-body { max-width: 820px; margin: 0 auto; }
h1, h2, h3, h4, h5, h6 { margin: 1.75em 0 0.6em; color: #202326; line-height: 1.28; }
h1 { margin-top: 0.2em; padding-bottom: 0.3em; border-bottom: 1px solid #e4e2dd; font-family: Georgia, "Noto Serif CJK SC", serif; font-size: 2.2em; font-weight: 600; }
h2 { font-size: 1.55em; font-weight: 680; }
h3 { font-size: 1.28em; font-weight: 650; }
a { color: #2f6f62; text-decoration: underline; text-underline-offset: 2px; }
blockquote { margin: 1.2em 0; padding: 0.15em 1.2em; border-left: 3px solid #2f6f62; color: #5f646a; }
code { padding: 0.12em 0.35em; border-radius: 4px; background: #eaf1ef; color: #2f5d55; font-family: "Cascadia Code", "JetBrains Mono", Consolas, monospace; font-size: 0.88em; }
pre { overflow: auto; margin: 1.2em 0; padding: 16px 18px; border-radius: 10px; background: #1e2228; color: #e6edf3; line-height: 1.6; }
pre code { padding: 0; background: transparent; color: inherit; }
table { width: 100%; border-collapse: collapse; margin: 1.25em 0; font-size: 0.94em; }
th, td { padding: 8px 11px; border: 1px solid #e4e2dd; text-align: left; vertical-align: top; }
th { background: #f3f2ef; font-weight: 650; }
tr:nth-child(even) td { background: #faf9f7; }
img { max-width: 100%; border-radius: 8px; }
.document-info { margin: 0 0 2em; padding: 14px 18px; border: 1px solid #e4e2dd; border-radius: 9px; background: #f5f3ef; font-size: 0.9em; }
.document-info dl { display: grid; gap: 6px; margin: 0; }
.document-info div { display: grid; grid-template-columns: 7em minmax(0, 1fr); gap: 12px; }
.document-info dt { color: #6f7378; font-weight: 650; }
.document-info dd { margin: 0; }
.marksi-svg-block { display: flex; justify-content: center; margin: 1.3em 0; padding: 14px; border: 1px solid #e4e2dd; border-radius: 10px; background: #ffffff; overflow-x: auto; }
.marksi-math-inline { display: inline-flex; vertical-align: middle; }
@media print {
  body { padding: 0; background: #fff; }
  .markdown-body { max-width: none; }
  pre, blockquote, table, .document-info, .marksi-svg-block { break-inside: avoid; }
}
"#;

/// Sanitizes optional raw HTML using Servo's `ammonia` strict allowlist:
/// strips scripts, styles, forms, iframes, objects, embeds, event handlers,
/// ids, classes, and unsafe URL schemes.
pub fn sanitize_user_html(raw: &str) -> String {
    let tags: HashSet<&str> = [
        "a",
        "abbr",
        "b",
        "blockquote",
        "br",
        "caption",
        "cite",
        "code",
        "col",
        "colgroup",
        "dd",
        "del",
        "details",
        "dfn",
        "div",
        "dl",
        "dt",
        "em",
        "figcaption",
        "figure",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "hr",
        "i",
        "ins",
        "kbd",
        "li",
        "mark",
        "ol",
        "p",
        "pre",
        "q",
        "rp",
        "rt",
        "ruby",
        "s",
        "samp",
        "section",
        "small",
        "span",
        "strong",
        "sub",
        "summary",
        "sup",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "time",
        "tr",
        "u",
        "ul",
        "var",
        "wbr",
    ]
    .into_iter()
    .collect();
    let generic_attrs: HashSet<&str> = ["dir", "lang", "title"].into_iter().collect();
    let url_schemes: HashSet<&str> = ["http", "https", "mailto"].into_iter().collect();

    Builder::empty()
        .tags(tags)
        .generic_attributes(generic_attrs)
        .add_tag_attributes("a", &["href"])
        .add_tag_attributes("code", &["class"])
        .add_tag_attributes("pre", &["lang"])
        .add_tag_attributes("span", &["data-math-style"])
        .add_tag_attributes("td", &["colspan", "rowspan"])
        .add_tag_attributes("th", &["colspan", "rowspan", "scope"])
        .add_tag_attributes("ol", &["start", "reversed"])
        .add_tag_attributes("details", &["open"])
        .url_schemes(url_schemes)
        .link_rel(Some("noopener noreferrer"))
        .clean(raw)
        .to_string()
}

pub fn build_standalone_html(req: &HtmlExportRequest<'_>) -> String {
    let front_matter = extract_front_matter(req.content);
    let doc_title = if req.export_options.use_front_matter {
        front_matter
            .as_ref()
            .and_then(|fm| fm.metadata.get("title").cloned())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| req.title.to_string())
    } else {
        req.title.to_string()
    };

    let meta_tags =
        if req.export_options.use_front_matter && req.export_options.include_metadata_tags {
            build_meta_tags(front_matter.as_ref().map(|f| &f.metadata))
        } else {
            String::new()
        };

    let info_panel =
        if req.export_options.use_front_matter && req.export_options.include_document_info {
            build_info_panel(front_matter.as_ref().map(|f| &f.metadata), req.language)
        } else {
            String::new()
        };

    let body_source = match &front_matter {
        Some(fm) => &req.content[fm.block_len..],
        None => req.content,
    };
    let normalized = if req.strict_mode {
        body_source.to_string()
    } else {
        normalize_lax_markdown(body_source)
    };

    let mut options: Options<'static> = comrak_options();
    options.render.r#unsafe = req.raw_html;
    let raw_body = markdown_to_html(&normalized, &options);
    let mut body = if req.raw_html {
        sanitize_user_html(&raw_body)
    } else {
        raw_body
    };

    // Hydrate fenced code blocks with pure-Rust highlighted HTML and Mermaid blocks with pure-Rust SVG.
    for fence in extract_code_fences(&normalized) {
        let escaped_code = escape_html(&fence.code);
        let escaped_with_nl = format!("{escaped_code}\n");
        if fence.language == "mermaid" {
            if let Ok(svg) = render_mermaid_svg(&fence.code, ResolvedTheme::Light) {
                let replacement = format!("<div class=\"marksi-svg-block\">{svg}</div>");
                for needle in [
                    format!("<pre lang=\"mermaid\"><code>{escaped_code}</code></pre>"),
                    format!("<pre lang=\"mermaid\"><code>{escaped_with_nl}</code></pre>"),
                    format!("<pre><code class=\"language-mermaid\">{escaped_code}</code></pre>"),
                    format!("<pre><code class=\"language-mermaid\">{escaped_with_nl}</code></pre>"),
                ] {
                    if body.contains(&needle) {
                        body = body.replacen(&needle, &replacement, 1);
                        break;
                    }
                }
            }
        } else if !fence.language.is_empty() {
            let highlighted =
                highlight_code_html(&fence.code, &fence.language, ResolvedTheme::Dark);
            let replacement = format!("<code>{highlighted}</code>");
            for needle in [
                format!("<code>{escaped_code}</code>"),
                format!("<code>{escaped_with_nl}</code>"),
            ] {
                if body.contains(&needle) {
                    body = body.replacen(&needle, &replacement, 1);
                    break;
                }
            }
        }
    }

    // Hydrate math spans with pure-Rust TeX SVG where applicable.
    for span in extract_math_spans(&normalized) {
        if let Ok(svg) = render_math_svg(&span.formula, span.display, ResolvedTheme::Light) {
            let escaped = escape_html(&span.formula);
            let style = if span.display { "display" } else { "inline" };
            let replacement = if span.display {
                format!("<div class=\"marksi-svg-block\">{svg}</div>")
            } else {
                format!("<span class=\"marksi-math-inline\">{svg}</span>")
            };
            for target in [
                format!("<span data-math-style=\"{style}\">{escaped}</span>"),
                format!("<code data-math-style=\"{style}\">{escaped}</code>"),
            ] {
                if body.contains(&target) {
                    body = body.replacen(&target, &replacement, 1);
                    break;
                }
            }
        }
    }

    let page_css = req.export_options.page_css(&doc_title);
    format!(
        "<!doctype html>\n\
<html lang=\"{lang}\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline';\">\n\
<meta name=\"generator\" content=\"MarkSI\">\n\
<title>{title}</title>\n\
{meta_tags}\
<style>{STANDALONE_STYLES}\n{page_css}</style>\n\
</head>\n\
<body>\n\
<article class=\"markdown-body\">\n\
{info_panel}{body}\n\
</article>\n\
</body>\n\
</html>\n",
        lang = req.language.code(),
        title = escape_html(&doc_title),
    )
}

fn build_meta_tags(metadata: Option<&std::collections::BTreeMap<String, String>>) -> String {
    let Some(meta) = metadata else {
        return String::new();
    };
    let mut tags = String::new();
    if let Some(author) = meta.get("author").filter(|v| !v.is_empty()) {
        tags.push_str(&format!(
            "<meta name=\"author\" content=\"{}\">\n",
            escape_html(author)
        ));
    }
    if let Some(desc) = meta
        .get("description")
        .or_else(|| meta.get("summary"))
        .filter(|v| !v.is_empty())
    {
        tags.push_str(&format!(
            "<meta name=\"description\" content=\"{}\">\n",
            escape_html(desc)
        ));
    }
    if let Some(kw) = meta
        .get("keywords")
        .or_else(|| meta.get("tags"))
        .filter(|v| !v.is_empty())
    {
        tags.push_str(&format!(
            "<meta name=\"keywords\" content=\"{}\">\n",
            escape_html(kw)
        ));
    }
    tags
}

fn build_info_panel(
    metadata: Option<&std::collections::BTreeMap<String, String>>,
    language: Language,
) -> String {
    let Some(meta) = metadata else {
        return String::new();
    };
    let fields = [
        ("Author", meta.get("author")),
        ("Date", meta.get("date")),
        (
            "Summary",
            meta.get("description").or_else(|| meta.get("summary")),
        ),
        ("Tags", meta.get("tags")),
        ("Keywords", meta.get("keywords")),
    ];
    let rows: Vec<String> = fields
        .into_iter()
        .filter_map(|(label, val)| {
            let v = val?.trim();
            if v.is_empty() {
                return None;
            }
            Some(format!(
                "<div><dt>{}</dt><dd>{}</dd></div>",
                escape_html(&tr(language, label)),
                escape_html(v)
            ))
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let aria = escape_html(&tr(language, "Document information"));
    format!(
        "<section class=\"document-info\" aria-label=\"{aria}\"><dl>\n{}\n</dl></section>\n",
        rows.join("\n")
    )
}
