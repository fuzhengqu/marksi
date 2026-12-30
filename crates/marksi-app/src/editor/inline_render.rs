use std::collections::HashMap;

use gpui::{div, img, prelude::*, px, AnyElement, Context, FontWeight, Hsla, ObjectFit};
use marksi_core::markdown::{classify_link_target, LinkTarget};
use marksi_core::settings::ResolvedTheme;

use crate::app_state::StudioApp;
use crate::editor::inline_parse::{parse_inline_spans, InlineSpan};
use crate::editor::markdown_parse::FootnoteIndex;
use crate::tab_state::ToastTone;
use crate::theme::{hex, StudioPalette, FONT_MONO};

pub struct InlineRenderOpts<'a> {
    pub font_px: f32,
    pub base_color: Hsla,
    pub line_no: usize,
    pub is_reading: bool,
    pub allow_math: bool,
    pub footnotes: &'a FootnoteIndex,
    pub link_refs: &'a HashMap<String, String>,
}

/// Renders parsed inline Markdown spans into GPUI elements with exact `main`
/// typography: accent underline links, inline STIX math bitmaps, subtle
/// highlight pills, accent-soft inline code, and superscript footnote badges.
pub fn render_inline_spans(
    app: &mut StudioApp,
    input: &str,
    opts: &InlineRenderOpts<'_>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> Vec<AnyElement> {
    let spans = parse_inline_spans(input, opts.link_refs);
    let mut elements = Vec::with_capacity(spans.len());

    for (idx, span) in spans.into_iter().enumerate() {
        let el: AnyElement = match span {
            InlineSpan::Text(t) => div()
                .text_size(px(opts.font_px))
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
            InlineSpan::Strong(t) => div()
                .text_size(px(opts.font_px))
                .font_weight(FontWeight::BOLD)
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
            InlineSpan::Emphasis(t) => div()
                .text_size(px(opts.font_px))
                .italic()
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
            InlineSpan::StrongEmphasis(t) => div()
                .text_size(px(opts.font_px))
                .font_weight(FontWeight::BOLD)
                .italic()
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
            InlineSpan::Strike(t) => div()
                .text_size(px(opts.font_px))
                .line_through()
                .text_color(pal.fg_muted)
                .child(t)
                .into_any_element(),
            InlineSpan::Highlight(t) => div()
                .px(px(3.0))
                .py(px(1.0))
                .rounded(px(3.0))
                .bg(highlight_bg_for(pal.resolved))
                .text_size(px(opts.font_px))
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
            InlineSpan::InlineCode(code) => div()
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(pal.accent_soft)
                .font_family(FONT_MONO)
                .text_size(px(opts.font_px * 0.88))
                .text_color(pal.accent_strong)
                .child(code)
                .into_any_element(),
            InlineSpan::InlineMath(formula) => {
                if opts.allow_math {
                    match app.cached_math_image(&formula, false, pal.resolved) {
                        Ok(rimg) => div()
                            .px(px(2.0))
                            .flex()
                            .items_center()
                            .child(
                                img(rimg)
                                    .h(px((opts.font_px * 1.38).clamp(18.0, 34.0)))
                                    .object_fit(ObjectFit::Contain),
                            )
                            .into_any_element(),
                        Err(_) => div()
                            .font_family(FONT_MONO)
                            .text_size(px(opts.font_px * 0.9))
                            .text_color(pal.danger)
                            .child(formula)
                            .into_any_element(),
                    }
                } else {
                    div()
                        .text_size(px(opts.font_px))
                        .text_color(opts.base_color)
                        .child(format!("${formula}$"))
                        .into_any_element()
                }
            }
            InlineSpan::Link { label, href } => {
                let href_click = href.clone();
                let is_reading = opts.is_reading;
                let line_no = opts.line_no;
                div()
                    .id(("inline-link", opts.line_no * 1000 + idx))
                    .text_size(px(opts.font_px))
                    .text_color(pal.accent)
                    .underline()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                        let mods = ev.modifiers();
                        if is_reading || mods.control || mods.platform {
                            activate_markdown_link(this, &href_click, cx);
                        } else {
                            crate::editor::scroll::jump_to_line_and_scroll(this, line_no);
                        }
                        cx.notify();
                    }))
                    .child(label)
                    .into_any_element()
            }
            InlineSpan::FootnoteRef(label) => {
                let norm = label.to_ascii_lowercase();
                let def_line = opts.footnotes.def_line_by_label.get(&norm).copied();
                let is_reading = opts.is_reading;
                let src_line = opts.line_no;
                let badge_text = if is_reading {
                    format!("[{label}]")
                } else {
                    label.clone()
                };
                div()
                    .id(("inline-fn", opts.line_no * 1000 + idx))
                    .mb(px(opts.font_px * 0.35))
                    .mx(px(1.5))
                    .px(px(if is_reading { 2.0 } else { 4.0 }))
                    .rounded(px(3.0))
                    .when(!is_reading, |d| d.bg(pal.accent_soft))
                    .text_size(px(opts.font_px * 0.72))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pal.accent)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                        let mods = ev.modifiers();
                        if let Some(target_line) = def_line {
                            if is_reading || mods.control || mods.platform {
                                crate::editor::scroll::jump_to_line_and_scroll(this, target_line);
                                cx.notify();
                                return;
                            }
                        }
                        if !is_reading {
                            crate::editor::scroll::jump_to_line_and_scroll(this, src_line);
                            cx.notify();
                        }
                    }))
                    .child(badge_text)
                    .into_any_element()
            }
            InlineSpan::Sub(t) => div()
                .mt(px(opts.font_px * 0.25))
                .text_size(px(opts.font_px * 0.75))
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
            InlineSpan::Sup(t) => div()
                .mb(px(opts.font_px * 0.35))
                .text_size(px(opts.font_px * 0.75))
                .text_color(opts.base_color)
                .child(t)
                .into_any_element(),
        };
        elements.push(el);
    }

    elements
}

/// Activates a Markdown link following `main:src/lib/links.ts` rules.
pub fn activate_markdown_link(app: &mut StudioApp, href: &str, cx: &mut Context<StudioApp>) {
    match classify_link_target(href) {
        LinkTarget::Anchor(id) => {
            let wanted = id.trim().to_ascii_lowercase();
            let outline = app.active_tab().outline_arc(app.settings.strict_mode);
            let target_line = outline
                .iter()
                .find(|h| h.id.to_ascii_lowercase() == wanted)
                .map(|h| h.line);
            if let Some(line) = target_line {
                crate::editor::scroll::jump_to_line_and_scroll(app, line);
            }
        }
        LinkTarget::External(url) => {
            if let Err(err) = app.open_external_link(&url) {
                let msg = app.t_args("Could not open link: {error}", &[("error", err)]);
                app.show_toast(msg, ToastTone::Error, cx);
            }
        }
        LinkTarget::Local {
            href: rel,
            fragment,
        } => {
            if let Err(err) = app.open_local_link(&rel, fragment.as_deref()) {
                app.show_toast(err, ToastTone::Info, cx);
            }
        }
        LinkTarget::WikiLink { target, heading } => {
            let _ = app.open_local_link(&format!("{target}.md"), heading.as_deref());
        }
        LinkTarget::Unsupported(_) => {
            let msg =
                app.t("Local links must point to a Markdown or text file in a saved document.");
            app.show_toast(msg, ToastTone::Info, cx);
        }
    }
}

fn highlight_bg_for(theme: ResolvedTheme) -> Hsla {
    match theme {
        ResolvedTheme::Light => hex("#f7e7b2"),
        ResolvedTheme::Sepia => hex("#f0dc9b"),
        ResolvedTheme::Dark => hex("#4f4423"),
        ResolvedTheme::Contrast => hex("#6b5b00"),
    }
}
