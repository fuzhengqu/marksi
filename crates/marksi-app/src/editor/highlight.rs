use std::ops::Range;

use gpui::{div, prelude::*, px, AnyElement};

use crate::theme::StudioPalette;

/// Returns `(has_any_hit, is_active_hit)` for a byte range of a block.
pub fn find_hit_flags(
    matches: &[Range<usize>],
    active_match: usize,
    start: usize,
    end: usize,
) -> (bool, bool) {
    if matches.is_empty() || start >= end {
        return (false, false);
    }
    let hit = matches.iter().any(|r| r.start < end && r.end > start);
    let active = matches
        .get(active_match)
        .is_some_and(|r| r.start < end && r.end > start);
    (hit, active)
}

/// Byte span covering 1-based inclusive line numbers using computed line ranges.
pub fn block_byte_range(
    line_ranges: &[Range<usize>],
    start_line: usize,
    end_line: usize,
    source_len: usize,
) -> (usize, usize) {
    let start_idx = start_line.saturating_sub(1);
    let end_idx = end_line.saturating_sub(1);
    let start = line_ranges
        .get(start_idx)
        .map(|r| r.start)
        .unwrap_or(0)
        .min(source_len);
    let end = line_ranges
        .get(end_idx)
        .map(|r| r.end)
        .unwrap_or(source_len)
        .min(source_len);
    (start, end)
}

/// Find-match flags for a block covering 1-based inclusive line numbers.
pub fn block_hit_flags(
    matches: &[Range<usize>],
    active_match: usize,
    line_ranges: &[Range<usize>],
    start_line: usize,
    end_line: usize,
    source_len: usize,
) -> (bool, bool) {
    let (start, end) = block_byte_range(line_ranges, start_line, end_line, source_len);
    find_hit_flags(matches, active_match, start, end)
}

/// Wraps a rendered Live Preview block with focus dimming and find-match
/// highlighting (whole-block background, matching Source view's line tint).
pub fn wrap_live_block(
    el: AnyElement,
    dimmed: bool,
    has_hit: bool,
    is_active_hit: bool,
    pal: &StudioPalette,
) -> AnyElement {
    if !has_hit && !is_active_hit {
        return wrap_focus(el, dimmed);
    }
    let mut wrapper = div().w_full();
    if is_active_hit {
        wrapper = wrapper.bg(pal.search_match_selected).rounded(px(3.0));
    } else {
        wrapper = wrapper.bg(pal.search_match).rounded(px(3.0));
    }
    if dimmed {
        wrapper = wrapper.opacity(0.28);
    }
    wrapper.child(el).into_any_element()
}

/// Shared context for highlighting Live Preview blocks by source line span.
pub struct LiveHighlight<'a> {
    matches: &'a [Range<usize>],
    active_match: usize,
    line_ranges: &'a [Range<usize>],
    source_len: usize,
    pal: &'a StudioPalette,
}

impl<'a> LiveHighlight<'a> {
    pub fn new(
        matches: &'a [Range<usize>],
        active_match: usize,
        line_ranges: &'a [Range<usize>],
        source_len: usize,
        pal: &'a StudioPalette,
    ) -> Self {
        Self {
            matches,
            active_match,
            line_ranges,
            source_len,
            pal,
        }
    }

    /// Wraps a block spanning 1-based inclusive source lines.
    pub fn wrap(
        &self,
        el: AnyElement,
        dimmed: bool,
        start_line: usize,
        end_line: usize,
    ) -> AnyElement {
        let (has_hit, active) = block_hit_flags(
            self.matches,
            self.active_match,
            self.line_ranges,
            start_line,
            end_line,
            self.source_len,
        );
        wrap_live_block(el, dimmed, has_hit, active, self.pal)
    }
}

pub fn wrap_focus(el: AnyElement, dimmed: bool) -> AnyElement {
    if dimmed {
        div().w_full().opacity(0.28).child(el).into_any_element()
    } else {
        el
    }
}
