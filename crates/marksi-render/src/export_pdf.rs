use std::collections::BTreeSet;

use marksi_core::markdown::extract_outline;
use marksi_core::settings::ExportOptions;
use marksi_core::strict_markdown::extract_front_matter;
use pdf_writer::{Content, Name, Pdf, Rect, Ref, TextStr};

use crate::export_png::wrap_text_chars;
use crate::pdf_font::EmbeddedFont;
use crate::pdf_font_write::{show_pdf_text, write_embedded_font};

struct PageLayout {
    width: f32,
    height: f32,
    margin_x: f32,
    margin_y: f32,
}

impl PageLayout {
    fn from_options(opts: &ExportOptions) -> Self {
        let (mut w, mut h) = match opts.page_size.to_ascii_lowercase().as_str() {
            "letter" => (612.0_f32, 792.0_f32),
            "legal" => (612.0_f32, 1008.0_f32),
            _ => (595.28_f32, 841.89_f32), // A4
        };
        if opts.orientation.eq_ignore_ascii_case("landscape") {
            std::mem::swap(&mut w, &mut h);
        }
        let (margin_y, margin_x) = match opts.margin.to_ascii_lowercase().as_str() {
            "narrow" => (28.35, 34.0),
            "wide" => (73.7, 68.0),
            _ => (51.0, 45.35),
        };
        Self {
            width: w,
            height: h,
            margin_x,
            margin_y,
        }
    }
}

#[derive(Clone)]
enum PdfLineKind {
    Heading,
    Paragraph,
    Code,
    Quote,
    Rule,
    Blank,
}

#[derive(Clone)]
struct PdfLine {
    kind: PdfLineKind,
    text: String,
    font_size: f32,
    line_height: f32,
}

/// Pure-Rust paginated PDF 1.7 exporter backed by `pdf-writer 0.16`.
/// Supports paper sizes (`A4`/`Letter`/`Legal`), orientation, margins, running
/// headers/footers (`{title}`, `{page}`, `{pages}`), and PDF outline bookmarks.
pub fn export_markdown_pdf(
    title: &str,
    content: &str,
    options: &ExportOptions,
) -> Result<Vec<u8>, String> {
    let layout = PageLayout::from_options(options);
    let front_matter = extract_front_matter(content);
    let doc_title = if options.use_front_matter {
        front_matter
            .as_ref()
            .and_then(|fm| fm.metadata.get("title").cloned())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| title.to_string())
    } else {
        title.to_string()
    };
    let body = match &front_matter {
        Some(fm) => &content[fm.block_len..],
        None => content,
    };

    let content_w = (layout.width - layout.margin_x * 2.0).max(160.0);
    let max_body_units = ((content_w / 5.7) as usize).max(36);
    let max_code_units = ((content_w / 5.4) as usize).max(36);

    let mut lines: Vec<PdfLine> = Vec::new();
    if !doc_title.trim().is_empty() && !body.trim_start().starts_with("# ") {
        lines.push(PdfLine {
            kind: PdfLineKind::Heading,
            text: doc_title.trim().to_string(),
            font_size: 20.0,
            line_height: 28.0,
        });
        lines.push(PdfLine {
            kind: PdfLineKind::Rule,
            text: String::new(),
            font_size: 10.0,
            line_height: 14.0,
        });
    }

    let mut in_fence = false;
    for raw in body.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            lines.push(PdfLine {
                kind: PdfLineKind::Blank,
                text: String::new(),
                font_size: 10.0,
                line_height: 6.0,
            });
            continue;
        }
        if in_fence {
            for wrapped in wrap_text_chars(raw, max_code_units) {
                lines.push(PdfLine {
                    kind: PdfLineKind::Code,
                    text: wrapped,
                    font_size: 9.0,
                    line_height: 13.5,
                });
            }
            continue;
        }
        if trimmed.is_empty() {
            lines.push(PdfLine {
                kind: PdfLineKind::Blank,
                text: String::new(),
                font_size: 10.0,
                line_height: 9.0,
            });
            continue;
        }
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            lines.push(PdfLine {
                kind: PdfLineKind::Rule,
                text: String::new(),
                font_size: 10.0,
                line_height: 14.0,
            });
            continue;
        }
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ') {
            let text = trimmed[hashes + 1..].trim();
            let (sz, lh) = match hashes {
                1 => (19.0, 26.0),
                2 => (15.5, 22.0),
                3 => (13.0, 19.0),
                _ => (11.5, 17.0),
            };
            for wrapped in wrap_text_chars(text, (max_body_units * 3) / 4) {
                lines.push(PdfLine {
                    kind: PdfLineKind::Heading,
                    text: wrapped,
                    font_size: sz,
                    line_height: lh,
                });
            }
            continue;
        }
        if let Some(q) = trimmed.strip_prefix('>') {
            for wrapped in wrap_text_chars(q.trim(), max_body_units.saturating_sub(4)) {
                lines.push(PdfLine {
                    kind: PdfLineKind::Quote,
                    text: wrapped,
                    font_size: 10.5,
                    line_height: 16.0,
                });
            }
            continue;
        }
        for wrapped in wrap_text_chars(trimmed, max_body_units) {
            lines.push(PdfLine {
                kind: PdfLineKind::Paragraph,
                text: wrapped,
                font_size: 10.5,
                line_height: 16.5,
            });
        }
    }

    // Paginate lines across pages.
    let top_y = layout.height - layout.margin_y - 14.0;
    let bottom_y = layout.margin_y + 18.0;
    let mut pages: Vec<Vec<(f32, PdfLine)>> = Vec::new();
    let mut current_page: Vec<(f32, PdfLine)> = Vec::new();
    let mut cursor_y = top_y;

    for line in lines {
        if cursor_y - line.line_height < bottom_y && !current_page.is_empty() {
            pages.push(std::mem::take(&mut current_page));
            cursor_y = top_y;
        }
        current_page.push((cursor_y, line.clone()));
        cursor_y -= line.line_height;
    }
    if !current_page.is_empty() || pages.is_empty() {
        pages.push(current_page);
    }

    let total_pages = pages.len();
    let header_texts: Vec<String> = if options.header.trim().is_empty() {
        Vec::new()
    } else {
        (1..=total_pages)
            .map(|page| format_header_footer(&options.header, &doc_title, page, total_pages))
            .collect()
    };
    let footer_texts: Vec<String> = if options.footer.trim().is_empty() {
        Vec::new()
    } else {
        (1..=total_pages)
            .map(|page| format_header_footer(&options.footer, &doc_title, page, total_pages))
            .collect()
    };
    let mut charset = BTreeSet::new();
    for (_, line) in pages.iter().flatten() {
        extend_chars(&mut charset, &line.text);
    }
    for text in header_texts.iter().chain(footer_texts.iter()) {
        extend_chars(&mut charset, text);
    }
    let embedded_font = if charset.iter().any(|c| !c.is_ascii()) {
        EmbeddedFont::load(&charset)
    } else {
        None
    };

    let mut pdf = Pdf::new();
    let mut next_id = 1i32;
    let mut alloc = || {
        let r = Ref::new(next_id);
        next_id += 1;
        r
    };

    let catalog_id = alloc();
    let page_tree_id = alloc();
    let info_id = alloc();
    let font_ids = if let Some(font) = &embedded_font {
        let id = write_embedded_font(&mut pdf, font, &mut alloc);
        [id, id, id]
    } else {
        let regular = alloc();
        let bold = alloc();
        let mono = alloc();
        pdf.type1_font(regular).base_font(Name(b"Helvetica"));
        pdf.type1_font(bold).base_font(Name(b"Helvetica-Bold"));
        pdf.type1_font(mono).base_font(Name(b"Courier"));
        [regular, bold, mono]
    };

    let outline_headings = extract_outline(content, false);
    let outline_root_id = if outline_headings.is_empty() {
        None
    } else {
        Some(alloc())
    };

    let page_ids: Vec<Ref> = (0..total_pages).map(|_| alloc()).collect();
    let content_ids: Vec<Ref> = (0..total_pages).map(|_| alloc()).collect();

    // Document Catalog & Info.
    {
        let mut catalog = pdf.catalog(catalog_id);
        catalog.pages(page_tree_id);
        if let Some(root) = outline_root_id {
            catalog.outlines(root);
        }
    }
    {
        let mut info = pdf.document_info(info_id);
        info.title(TextStr(&doc_title));
        info.creator(TextStr("MarkSI"));
        info.producer(TextStr("MarkSI Native Rust PDF Engine"));
    }

    // Page Tree.
    pdf.pages(page_tree_id)
        .kids(page_ids.iter().copied())
        .count(total_pages as i32);

    // Emit each page and its drawing content stream.
    for (idx, page_lines) in pages.iter().enumerate() {
        let page_id = page_ids[idx];
        let content_id = content_ids[idx];
        let mut stream = Content::new();

        // Optional running header & footer.
        if let Some(hdr) = header_texts.get(idx) {
            stream.set_fill_rgb(0.45, 0.45, 0.48);
            stream.begin_text();
            stream.set_font(Name(b"F1"), 8.5);
            stream.next_line(layout.margin_x, layout.height - layout.margin_y * 0.55);
            show_pdf_text(
                &mut stream,
                embedded_font.as_ref(),
                hdr,
                false,
                (0.45, 0.45, 0.48),
            );
            stream.end_text();
        }
        if let Some(ftr) = footer_texts.get(idx) {
            stream.set_fill_rgb(0.45, 0.45, 0.48);
            stream.begin_text();
            stream.set_font(Name(b"F1"), 8.5);
            stream.next_line(layout.margin_x, layout.margin_y * 0.45);
            show_pdf_text(
                &mut stream,
                embedded_font.as_ref(),
                ftr,
                false,
                (0.45, 0.45, 0.48),
            );
            stream.end_text();
        }

        for (y, line) in page_lines {
            match line.kind {
                PdfLineKind::Blank => {}
                PdfLineKind::Rule => {
                    stream.set_stroke_rgb(0.82, 0.80, 0.77);
                    stream.set_line_width(0.8);
                    stream.move_to(layout.margin_x, *y + 3.0);
                    stream.line_to(layout.width - layout.margin_x, *y + 3.0);
                    stream.stroke();
                }
                PdfLineKind::Heading => {
                    stream.set_fill_rgb(0.11, 0.11, 0.10);
                    stream.begin_text();
                    stream.set_font(Name(b"F2"), line.font_size);
                    stream.next_line(layout.margin_x, *y);
                    show_pdf_text(
                        &mut stream,
                        embedded_font.as_ref(),
                        &line.text,
                        true,
                        (0.11, 0.11, 0.10),
                    );
                    stream.end_text();
                }
                PdfLineKind::Code => {
                    stream.set_fill_rgb(0.95, 0.94, 0.92);
                    stream.rect(layout.margin_x, *y - 3.0, content_w, line.line_height);
                    stream.fill_nonzero();
                    stream.set_fill_rgb(0.16, 0.17, 0.19);
                    stream.begin_text();
                    stream.set_font(Name(b"F3"), line.font_size);
                    stream.next_line(layout.margin_x + 6.0, *y);
                    show_pdf_text(
                        &mut stream,
                        embedded_font.as_ref(),
                        &line.text,
                        false,
                        (0.16, 0.17, 0.19),
                    );
                    stream.end_text();
                }
                PdfLineKind::Quote => {
                    stream.set_fill_rgb(0.76, 0.37, 0.0);
                    stream.rect(layout.margin_x, *y - 3.0, 2.2, line.line_height);
                    stream.fill_nonzero();
                    stream.set_fill_rgb(0.38, 0.37, 0.35);
                    stream.begin_text();
                    stream.set_font(Name(b"F1"), line.font_size);
                    stream.next_line(layout.margin_x + 10.0, *y);
                    show_pdf_text(
                        &mut stream,
                        embedded_font.as_ref(),
                        &line.text,
                        false,
                        (0.38, 0.37, 0.35),
                    );
                    stream.end_text();
                }
                PdfLineKind::Paragraph => {
                    stream.set_fill_rgb(0.13, 0.13, 0.12);
                    stream.begin_text();
                    stream.set_font(Name(b"F1"), line.font_size);
                    stream.next_line(layout.margin_x, *y);
                    show_pdf_text(
                        &mut stream,
                        embedded_font.as_ref(),
                        &line.text,
                        false,
                        (0.13, 0.13, 0.12),
                    );
                    stream.end_text();
                }
            }
        }

        let stream_bytes = stream.finish();
        pdf.stream(content_id, &stream_bytes);

        let mut page = pdf.page(page_id);
        page.parent(page_tree_id);
        page.media_box(Rect::new(0.0, 0.0, layout.width, layout.height));
        page.contents(content_id);
        let mut resources = page.resources();
        let mut fonts = resources.fonts();
        fonts.pair(Name(b"F1"), font_ids[0]);
        fonts.pair(Name(b"F2"), font_ids[1]);
        fonts.pair(Name(b"F3"), font_ids[2]);
    }

    // PDF Outline bookmarks pointing to page 1 (or heading page estimate).
    if let Some(root_id) = outline_root_id {
        let item_ids: Vec<Ref> = (0..outline_headings.len()).map(|_| alloc()).collect();
        if let (Some(&first), Some(&last)) = (item_ids.first(), item_ids.last()) {
            pdf.outline(root_id)
                .first(first)
                .last(last)
                .count(item_ids.len() as i32);
            for (idx, heading) in outline_headings.iter().enumerate() {
                let mut item = pdf.outline_item(item_ids[idx]);
                item.parent(root_id);
                item.title(TextStr(&heading.text));
                if idx > 0 {
                    item.prev(item_ids[idx - 1]);
                }
                if idx + 1 < item_ids.len() {
                    item.next(item_ids[idx + 1]);
                }
                item.dest().page(page_ids[0]).fit();
            }
        }
    }

    Ok(pdf.finish())
}

fn format_header_footer(template: &str, title: &str, page: usize, pages: usize) -> String {
    template
        .replace("{title}", title)
        .replace("{page}", &page.to_string())
        .replace("{pages}", &pages.to_string())
}

fn extend_chars(set: &mut BTreeSet<char>, text: &str) {
    for ch in text.chars() {
        if ch == '\t' {
            set.insert(' ');
        } else if !ch.is_control() {
            set.insert(ch);
        }
    }
}
