use marksi_core::markdown::{format_image_attrs, parse_image_attrs};

/// Pure source-level image attribute mutator matching `main:src/lib/imageSize.ts`
/// (`setImageFit`, `clearImageSize`, `setImageSize`) so right-click image context
/// actions ("Fit: contain", "Fit: cover", "Original size") rewrite the nth image's
/// `{width=... height=... fit=...}` block as a single undoable edit without
/// touching images inside front matter, fenced code, or inline code.
pub fn set_image_fit_in_markdown(
    source: &str,
    image_index: usize,
    fit: &str,
    fallback_width: u32,
    fallback_height: u32,
) -> Option<(std::ops::Range<usize>, String)> {
    let occ = find_nth_image_occurrence(source, image_index)?;
    let existing = occ
        .attrs_range
        .as_ref()
        .map(|r| parse_image_attrs(&source[r.clone()]))
        .unwrap_or(marksi_core::markdown::ImageMarkdownAttrs {
            width: None,
            height: None,
            fit: None,
        });
    let mut updated = existing;
    if updated.width.is_none() {
        updated.width = Some(fallback_width.clamp(24, 1600));
    }
    if updated.height.is_none() {
        updated.height = Some(fallback_height.clamp(24, 1600));
    }
    updated.fit = Some(fit.to_string());
    let replace_end = occ
        .attrs_range
        .as_ref()
        .map(|r| r.end)
        .unwrap_or(occ.img_end);
    Some((occ.img_end..replace_end, format_image_attrs(&updated)))
}

pub fn clear_image_size_in_markdown(
    source: &str,
    image_index: usize,
) -> Option<(std::ops::Range<usize>, String)> {
    let occ = find_nth_image_occurrence(source, image_index)?;
    let attrs_range = occ.attrs_range?;
    Some((occ.img_end..attrs_range.end, String::new()))
}

struct ImageSpanOcc {
    img_end: usize,
    attrs_range: Option<std::ops::Range<usize>>,
}

fn find_nth_image_occurrence(source: &str, target_index: usize) -> Option<ImageSpanOcc> {
    let bytes = source.as_bytes();
    let mut i = 0usize;
    let mut seen = 0usize;
    let mut in_fence = false;
    let mut at_line_start = true;

    while i < bytes.len() {
        if at_line_start {
            let line_rest = &source[i..];
            let trimmed = line_rest.trim_start_matches(' ');
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                if let Some(nl) = line_rest.find('\n') {
                    i += nl + 1;
                    continue;
                } else {
                    break;
                }
            }
            at_line_start = false;
        }
        if bytes[i] == b'\n' {
            at_line_start = true;
            i += 1;
            continue;
        }
        if in_fence {
            i += 1;
            continue;
        }
        if bytes[i] == b'`' {
            if let Some(close) = source[i + 1..].find('`') {
                i += close + 2;
                continue;
            }
        }
        if source[i..].starts_with("![") {
            if let Some(alt_end_rel) = source[i + 2..].find("](") {
                let dest_start = i + 2 + alt_end_rel + 2;
                if let Some(paren_rel) = source[dest_start..].find(')') {
                    let img_end = dest_start + paren_rel + 1;
                    let mut cursor = img_end;
                    while matches!(bytes.get(cursor), Some(b' ' | b'\t')) {
                        cursor += 1;
                    }
                    let attrs_range = if bytes.get(cursor) == Some(&b'{') {
                        source[cursor + 1..].find('}').and_then(|end_rel| {
                            let slice = &source[cursor..=cursor + 1 + end_rel];
                            (!slice.contains('\n')).then_some(cursor..(cursor + 2 + end_rel))
                        })
                    } else {
                        None
                    };
                    if seen == target_index {
                        return Some(ImageSpanOcc {
                            img_end,
                            attrs_range,
                        });
                    }
                    seen += 1;
                    i = attrs_range.as_ref().map(|r| r.end).unwrap_or(img_end);
                    continue;
                }
            }
        }
        i += source[i..].chars().next().map(char::len_utf8).unwrap_or(1);
    }
    None
}
