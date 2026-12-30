use gpui::{prelude::*, px, svg, Hsla, IntoElement};

/// Original line icons matching the pre-GPUI React sidebar's iconography.
/// Embedded as raw SVG so rendering does not depend on platform symbol fonts.
const FOLDER_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6.8A2.8 2.8 0 0 1 5.8 4h3.9c.8 0 1.6.4 2.1 1l1 1.3c.4.5.9.7 1.5.7h4A2.8 2.8 0 0 1 21 9.8v7.4a2.8 2.8 0 0 1-2.8 2.8H5.8A2.8 2.8 0 0 1 3 17.2z"/></svg>"##;

const LIST_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8.5 6h12M8.5 12h12M8.5 18h12"/><path d="M3.5 6h.01M3.5 12h.01M3.5 18h.01"/></svg>"##;

const SEARCH_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7.5"/><path d="m16.8 16.8 4.2 4.2"/></svg>"##;

pub fn icon(data: &'static [u8], color: Hsla, size: f32) -> impl IntoElement {
    svg()
        .data(data)
        .size(px(size))
        .text_color(color)
        .flex_none()
}

pub fn folder(color: Hsla, size: f32) -> impl IntoElement {
    icon(FOLDER_SVG, color, size)
}

pub fn list(color: Hsla, size: f32) -> impl IntoElement {
    icon(LIST_SVG, color, size)
}

pub fn search(color: Hsla, size: f32) -> impl IntoElement {
    icon(SEARCH_SVG, color, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_icons_are_valid_svg_documents() {
        for svg in [FOLDER_SVG, LIST_SVG, SEARCH_SVG] {
            let text = std::str::from_utf8(svg).expect("utf-8 svg");
            assert!(text.starts_with("<svg "));
            assert!(text.ends_with("</svg>"));
            assert!(text.contains("viewBox=\"0 0 24 24\""));
        }
        assert_ne!(FOLDER_SVG, LIST_SVG);
        assert_ne!(LIST_SVG, SEARCH_SVG);
    }
}
