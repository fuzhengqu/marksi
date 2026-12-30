use std::io::Write;

use flate2::write::ZlibEncoder;
use flate2::Compression;
use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, TextRenderingMode, UnicodeCmap};
use pdf_writer::{Content, Filter, Name, Pdf, Rect, Ref, Str};

use crate::pdf_font::EmbeddedFont;

const FONT_NAME: Name<'static> = Name(b"MARKSU+MarkSICJK");

/// Writes the Type0/CIDFontType2 font objects and returns the font reference.
pub(crate) fn write_embedded_font(
    pdf: &mut Pdf,
    font: &EmbeddedFont,
    alloc: &mut dyn FnMut() -> Ref,
) -> Ref {
    let type0_id = alloc();
    let cid_font_id = alloc();
    let descriptor_id = alloc();
    let font_file_id = alloc();
    let to_unicode_id = alloc();
    let cid_map_id = alloc();

    let compressed = deflate(&font.data);
    {
        let (payload, filtered): (&[u8], bool) = match &compressed {
            Some(bytes) => (bytes.as_slice(), true),
            None => (font.data.as_slice(), false),
        };
        let mut file = pdf.stream(font_file_id, payload);
        if filtered {
            file.filter(Filter::FlateDecode);
        }
        file.pair(
            Name(b"Length1"),
            i32::try_from(font.data.len()).unwrap_or(i32::MAX),
        );
    }

    let mut cid_map = Vec::with_capacity(font.cid_to_gid().len() * 2);
    for gid in font.cid_to_gid() {
        cid_map.extend_from_slice(&gid.to_be_bytes());
    }
    pdf.stream(cid_map_id, &cid_map);

    let mut cmap = UnicodeCmap::<u16>::new(
        Name(b"MarkSICJK"),
        SystemInfo {
            registry: Str(b"Adobe"),
            ordering: Str(b"UCS"),
            supplement: 0,
        },
    );
    for (index, ch) in font.chars_by_cid().iter().enumerate() {
        if let Ok(cid) = u16::try_from(index + 1) {
            cmap.pair(cid, *ch);
        }
    }
    let cmap_bytes = cmap.finish();
    pdf.stream(to_unicode_id, cmap_bytes.as_slice());

    {
        let mut type0 = pdf.type0_font(type0_id);
        type0.base_font(FONT_NAME);
        type0.encoding_predefined(Name(b"Identity-H"));
        type0.descendant_font(cid_font_id);
        type0.to_unicode(to_unicode_id);
    }
    {
        let mut cid = pdf.cid_font(cid_font_id);
        cid.subtype(CidFontType::Type2);
        cid.base_font(FONT_NAME);
        cid.system_info(SystemInfo {
            registry: Str(b"Adobe"),
            ordering: Str(b"Identity"),
            supplement: 0,
        });
        cid.font_descriptor(descriptor_id);
        cid.default_width(1000.0);
        cid.cid_to_gid_map_stream(cid_map_id);
        let mut widths = cid.widths();
        widths.consecutive(1, font.widths().iter().copied());
    }
    {
        let mut desc = pdf.font_descriptor(descriptor_id);
        desc.name(FONT_NAME);
        desc.flags(FontFlags::SYMBOLIC);
        desc.bbox(Rect::new(
            font.bbox[0],
            font.bbox[1],
            font.bbox[2],
            font.bbox[3],
        ));
        desc.italic_angle(0.0);
        desc.ascent(font.ascender);
        desc.descent(font.descender);
        desc.cap_height(font.cap_height);
        desc.stem_v(80.0);
        desc.font_file2(font_file_id);
    }
    type0_id
}

/// Shows text with the embedded CJK font when available, otherwise with the
/// built-in Type 1 font after sanitizing non-ASCII characters.
pub(crate) fn show_pdf_text(
    stream: &mut Content,
    font: Option<&EmbeddedFont>,
    text: &str,
    bold: bool,
    fill_rgb: (f32, f32, f32),
) {
    match font {
        Some(font) => {
            if bold {
                stream.set_text_rendering_mode(TextRenderingMode::FillStroke);
                stream.set_line_width(0.35);
                stream.set_stroke_rgb(fill_rgb.0, fill_rgb.1, fill_rgb.2);
            } else {
                stream.set_text_rendering_mode(TextRenderingMode::Fill);
            }
            let encoded = font.encode(text);
            stream.show(Str(&encoded));
        }
        None => {
            stream.show(Str(&pdf_ascii_safe(text)));
        }
    }
}

fn deflate(data: &[u8]) -> Option<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::new(6));
    encoder.write_all(data).ok()?;
    encoder.finish().ok()
}

fn pdf_ascii_safe(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| {
            if c.is_ascii() && !c.is_control() {
                c as u8
            } else if c.is_whitespace() {
                b' '
            } else {
                b'?'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::pdf_ascii_safe;

    #[test]
    fn sanitizes_non_ascii_when_no_true_type_font_is_used() {
        assert_eq!(pdf_ascii_safe("A中\tB"), b"A? B");
    }
}
