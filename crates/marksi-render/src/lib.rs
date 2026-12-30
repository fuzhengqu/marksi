pub mod export_html;
pub mod export_pdf;
pub mod export_png;
pub mod highlight;
pub mod math;
pub mod mermaid;
pub mod pandoc;
mod pdf_font;
mod pdf_font_subset;
#[cfg(test)]
mod pdf_font_tests;
mod pdf_font_write;

pub fn version() -> &'static str {
    marksi_core::APP_VERSION
}
