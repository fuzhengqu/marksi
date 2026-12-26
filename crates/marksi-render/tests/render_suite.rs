use marksi_core::i18n::Language;
use marksi_core::settings::{ExportOptions, ExportProfile, ResolvedTheme};
use marksi_render::export_html::{build_standalone_html, sanitize_user_html, HtmlExportRequest};
use marksi_render::export_pdf::export_markdown_pdf;
use marksi_render::export_png::{export_markdown_png, PngExportOptions};
use marksi_render::highlight::highlight_code_html;
use marksi_render::math::{render_math_rgba, render_math_svg};
use marksi_render::mermaid::{render_mermaid_rgba, render_mermaid_svg};

#[test]
fn highlights_rust_and_sanitizes_html_export_with_csp_and_hydrated_svgs() {
    let highlighted = highlight_code_html(
        "fn main() { println!(\"ok\"); }",
        "rust",
        ResolvedTheme::Dark,
    );
    assert!(highlighted.contains("<span"));
    assert!(highlighted.contains("main"));

    let clean =
        sanitize_user_html("<p>ok</p><script>alert(1)</script><img src=x onerror=alert(1)>");
    assert!(clean.contains("<p>ok</p>"));
    assert!(!clean.contains("<script"));
    assert!(!clean.contains("onerror"));

    let doc = "---\ntitle: Spec \"Alpha\" <1>\nauthor: Team\n---\n\n# Heading\n\n$$\\frac{a}{b}$$\n\n```mermaid\nflowchart LR\n    A[Start] --> B[Done]\n```\n";
    let mut opts = ExportOptions::preset(ExportProfile::Print);
    opts.include_document_info = true;
    let html = build_standalone_html(&HtmlExportRequest {
        title: "Fallback",
        content: doc,
        language: Language::En,
        strict_mode: false,
        raw_html: true,
        export_options: &opts,
    });
    assert!(html.contains("Content-Security-Policy"));
    assert!(html.contains("Spec &quot;Alpha&quot; &lt;1&gt;"));
    assert!(
        html.contains("<svg"),
        "expected hydrated math/mermaid SVG in HTML export"
    );
    assert!(!html.contains("<script"));
}

#[test]
fn renders_math_and_mermaid_svgs_and_bitmaps_with_graceful_errors() {
    let svg = render_math_svg(r"\int_0^1 x^2 \, dx", true, ResolvedTheme::Light).expect("math svg");
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));

    let bmp = render_math_rgba(r"\frac{1}{2}", false, ResolvedTheme::Dark, 2.0).expect("math rgba");
    assert!(bmp.width > 0 && bmp.height > 0);
    assert_eq!(bmp.rgba.len(), (bmp.width * bmp.height * 4) as usize);

    // Invalid TeX returns Err cleanly instead of panicking.
    assert!(render_math_svg(r"\frac{1", false, ResolvedTheme::Light).is_err());

    let m_svg = render_mermaid_svg(
        "flowchart LR\n  A[Edit] --> B[Preview]",
        ResolvedTheme::Dark,
    )
    .expect("mermaid svg");
    assert!(m_svg.contains("<svg"));
    let m_bmp = render_mermaid_rgba("flowchart TD\n  X --> Y", ResolvedTheme::Light, 1.5)
        .expect("mermaid rgba");
    assert!(m_bmp.width > 0 && m_bmp.height > 0);
    assert!(render_mermaid_svg("", ResolvedTheme::Light).is_err());
}

#[test]
fn exports_valid_multipage_pdf_and_bounded_png() {
    let mut long_md = String::from("# MarkSI Release Notes\n\n");
    for i in 1..=90 {
        long_md.push_str(&format!(
            "## Section {i}\n\nParagraph {i} verifying paginated PDF and high-DPI PNG output.\n\n"
        ));
    }
    let pdf = export_markdown_pdf(
        "Release Notes",
        &long_md,
        &ExportOptions::preset(ExportProfile::Print),
    )
    .expect("pdf export");
    assert!(pdf.starts_with(b"%PDF-1."));
    let tail = String::from_utf8_lossy(&pdf[pdf.len().saturating_sub(32)..]);
    assert!(tail.contains("%%EOF"), "PDF should terminate with %%EOF");
    assert!(
        pdf.len() > 4000,
        "multi-page PDF should contain multiple streams"
    );

    let png = export_markdown_png(
        "Release Notes",
        "# Title\n\nHello MarkSI 中文预览\n\n```rust\nlet x = 1;\n```\n",
        &PngExportOptions::default(),
    )
    .expect("png export");
    assert!(png.bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(png.width > 0 && png.height > 0);
}
