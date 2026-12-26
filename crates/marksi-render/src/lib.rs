pub mod export_html;
pub mod export_pdf;
pub mod export_png;
pub mod highlight;
pub mod math;
pub mod mermaid;
pub mod pandoc;

pub fn version() -> &'static str {
    marksi_core::APP_VERSION
}
