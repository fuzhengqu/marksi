use std::collections::BTreeSet;

use marksi_core::settings::{ExportOptions, ExportProfile};
use ttf_parser::Face;

use crate::export_pdf::export_markdown_pdf;
use crate::pdf_font::EmbeddedFont;

fn charset(text: &str) -> BTreeSet<char> {
    let mut set = BTreeSet::new();
    for ch in text.chars() {
        if ch == '\t' {
            set.insert(' ');
        } else if !ch.is_control() {
            set.insert(ch);
        }
    }
    set
}

#[test]
fn embeds_subset_cjk_truetype_font_when_available() {
    let text = "中文测试 MarkSI PDF 导出";
    let set = charset(text);
    let Some(font) = EmbeddedFont::load(&set) else {
        eprintln!("no system TrueType CJK font installed; skipping embedding assertions");
        return;
    };
    assert_eq!(font.encode("中文").len(), 4);
    let face = Face::parse(&font.data, 0).expect("subset parses");
    assert!(
        font.data.len() < 1_500_000,
        "subset should drop unused glyph outlines, got {} bytes",
        font.data.len()
    );
    for ch in "中文测试".chars() {
        let gid = face.glyph_index(ch).expect("cmap preserved for used glyph");
        assert!(face.glyph_bounding_box(gid).is_some());
    }
    assert!(font.widths().iter().all(|w| *w > 0.0 && *w <= 1000.0));
    assert_eq!(font.cid_to_gid().len(), font.chars_by_cid().len() + 1);
    assert_eq!(font.cid_to_gid()[0], 0);

    let mut opts = ExportOptions::preset(ExportProfile::Print);
    opts.header = "{title} {page}/{pages}".into();
    let pdf = export_markdown_pdf("中文标题", &format!("# 中文标题\n\n{text}\n"), &opts)
        .expect("cjk pdf");
    assert!(pdf.starts_with(b"%PDF-"));
    let hay = String::from_utf8_lossy(&pdf);
    assert!(hay.contains("Identity-H"), "Identity-H encoding present");
    assert!(
        hay.contains("CIDFontType2"),
        "CIDFontType2 descendant present"
    );
    assert!(hay.contains("FontFile2"), "embedded TrueType font present");
    assert!(hay.contains("ToUnicode"), "ToUnicode map present");
    assert!(hay.contains("4E2D"), "ToUnicode maps U+4E2D");
}

#[test]
fn ascii_documents_keep_type1_path_and_missing_fonts_are_rejected() {
    assert!(EmbeddedFont::load_from_paths(&charset("中文"), &[]).is_none());
    let pdf = export_markdown_pdf(
        "Plain",
        "# Plain\n\nASCII only.\n",
        &ExportOptions::preset(ExportProfile::Print),
    )
    .expect("ascii pdf");
    let hay = String::from_utf8_lossy(&pdf);
    assert!(hay.contains("Helvetica"));
    assert!(!hay.contains("Identity-H"));
}
