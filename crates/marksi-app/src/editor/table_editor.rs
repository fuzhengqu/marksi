use std::collections::HashMap;

use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, IntoElement};
use marksi_core::document::Selection;
use marksi_core::table_model::{ColumnAlign, TableModel};

use crate::app_state::StudioApp;
use crate::editor::inline_render::{render_inline_spans, InlineRenderOpts};
use crate::editor::markdown_parse::FootnoteIndex;
use crate::theme::StudioPalette;

/// Renders a GFM table 1:1 with `main:assets/readme/{zh,en}/reading.webp` and
/// `main:src/styles/app.css` (`.cm-live-table` and `.markdown-body table`):
/// - Clean full-width bordered grid (`1px solid --border`, `padding: 8px 11px`)
/// - Header row in `--sidebar-bg` with bold text and alignment (`left`/`center`/`right`)
/// - Even body rows striped with `--table-stripe`, odd rows transparent (`--bg`)
/// - No permanent `Table (3x3) +Row -Row` chrome bar cluttering the document!
/// - In Live Preview: clicking any cell/row selects the table's Markdown source or
///   enters inline cell editing while keeping `TableModel` mutations & undo intact.
#[allow(clippy::too_many_arguments)]
pub fn render_table_block(
    app: &mut StudioApp,
    table_idx: usize,
    table: &TableModel,
    base_px: f32,
    reading_only: bool,
    footnotes: &FootnoteIndex,
    link_refs: &HashMap<String, String>,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let (active_table, tab_editing_cell, draft) = {
        let tab = app.active_tab();
        (
            tab.active_table,
            tab.editing_cell,
            tab.table_cell_draft.clone(),
        )
    };
    let is_editing_table = !reading_only && active_table == Some(table_idx);
    let editing_cell = if is_editing_table {
        tab_editing_cell
    } else {
        None
    };
    let cols = table.col_count();
    let row_count = table.rows.len();
    let cell_px = base_px * 0.94;
    let table_start_byte = table.source_range.start;
    let table_start_line = table.start_line;

    // Header cells
    let mut header_cells: Vec<AnyElement> = Vec::with_capacity(cols);
    for col in 0..cols {
        let raw_text = table.cell(0, col).to_string();
        let align = table
            .alignments
            .get(col)
            .copied()
            .unwrap_or(ColumnAlign::None);
        let is_ed = editing_cell == Some((0, col));
        let cell_id = table_idx * 10_000 + col;

        let inner: AnyElement = if is_ed {
            div()
                .text_size(px(cell_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.fg)
                .child(draft.clone())
                .into_any_element()
        } else {
            let opts = InlineRenderOpts {
                font_px: cell_px,
                base_color: pal.fg,
                line_no: table_start_line,
                is_reading: reading_only,
                allow_math: true,
                footnotes,
                link_refs,
            };
            let spans = render_inline_spans(app, &raw_text, &opts, pal, cx);
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .font_weight(FontWeight::SEMIBOLD)
                .children(spans)
                .into_any_element()
        };

        let mut cell = div()
            .id(("tbl-hdr", cell_id))
            .flex_1()
            .px(px(11.0))
            .py(px(8.0))
            .when(col + 1 < cols, |c| c.border_r_1().border_color(pal.border))
            .bg(if is_ed {
                pal.accent_soft
            } else {
                pal.sidebar_bg
            })
            .flex()
            .items_start()
            .child(inner);

        cell = apply_col_align(cell, align);
        if !reading_only {
            let text_clone = raw_text.clone();
            cell = cell
                .cursor_text()
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.settings.read_only_mode {
                        return;
                    }
                    let t = this.active_tab_mut();
                    t.active_table = Some(table_idx);
                    t.editing_cell = Some((0, col));
                    t.table_cell_draft = text_clone.clone();
                    t.scroll_anchor_line = table_start_line;
                    this.editor_focus.focus(window, cx);
                    cx.notify();
                }));
        }
        header_cells.push(cell.into_any_element());
    }

    // Body rows
    let mut body_rows: Vec<AnyElement> = Vec::with_capacity(row_count);
    for r_idx in 0..row_count {
        let row_num = r_idx + 1;
        // CSS `tr:nth-child(even) td { background: var(--table-stripe); }`
        // In CSS tbody, 1st body row is odd (transparent), 2nd is even (`--table-stripe`).
        let row_bg = if r_idx % 2 == 1 {
            pal.table_stripe
        } else {
            pal.bg
        };
        let mut row_cells: Vec<AnyElement> = Vec::with_capacity(cols);
        for col in 0..cols {
            let raw_text = table.cell(row_num, col).to_string();
            let align = table
                .alignments
                .get(col)
                .copied()
                .unwrap_or(ColumnAlign::None);
            let is_ed = editing_cell == Some((row_num, col));
            let cell_id = table_idx * 10_000 + row_num * 100 + col;

            let inner: AnyElement = if is_ed {
                div()
                    .text_size(px(cell_px))
                    .text_color(pal.fg)
                    .child(draft.clone())
                    .into_any_element()
            } else if raw_text.is_empty() {
                div().text_size(px(cell_px)).child(" ").into_any_element()
            } else {
                let opts = InlineRenderOpts {
                    font_px: cell_px,
                    base_color: pal.fg,
                    line_no: table_start_line + row_num + 1,
                    is_reading: reading_only,
                    allow_math: true,
                    footnotes,
                    link_refs,
                };
                let spans = render_inline_spans(app, &raw_text, &opts, pal, cx);
                div()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .children(spans)
                    .into_any_element()
            };

            let mut cell = div()
                .id(("tbl-cell", cell_id))
                .flex_1()
                .px(px(11.0))
                .py(px(8.0))
                .when(col + 1 < cols, |c| c.border_r_1().border_color(pal.border))
                .bg(if is_ed { pal.accent_soft } else { row_bg })
                .flex()
                .items_start()
                .child(inner);

            cell = apply_col_align(cell, align);
            if !reading_only {
                let text_clone = raw_text.clone();
                cell = cell
                    .cursor_text()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.settings.read_only_mode {
                            return;
                        }
                        let t = this.active_tab_mut();
                        t.active_table = Some(table_idx);
                        t.editing_cell = Some((row_num, col));
                        t.table_cell_draft = text_clone.clone();
                        t.scroll_anchor_line = table_start_line + row_num + 1;
                        this.editor_focus.focus(window, cx);
                        cx.notify();
                    }));
            }
            row_cells.push(cell.into_any_element());
        }

        body_rows.push(
            div()
                .w_full()
                .flex()
                .bg(row_bg)
                .when(r_idx + 1 < row_count, |r| {
                    r.border_b_1().border_color(pal.border)
                })
                .children(row_cells)
                .into_any_element(),
        );
    }

    // Compact table action bar ONLY when actively editing a cell in Live Preview
    let edit_bar = if is_editing_table && editing_cell.is_some() {
        let add_row_lbl = app.t("Add row");
        let del_row_lbl = app.t("Delete row");
        let add_col_lbl = app.t("Add column");
        let del_col_lbl = app.t("Delete column");
        let src_lbl = app.t("Source");
        Some(
            div()
                .w_full()
                .px(px(8.0))
                .py(px(4.0))
                .bg(pal.sidebar_bg)
                .border_b_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(11.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(tbl_mini_btn(
                            ("tbl-add-row", table_idx),
                            format!("+ {add_row_lbl}"),
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                let after = this
                                    .active_tab()
                                    .editing_cell
                                    .map(|(r, _)| r)
                                    .unwrap_or(row_count);
                                this.active_tab_mut().insert_table_row(table_idx, after);
                                cx.notify();
                            }),
                        ))
                        .child(tbl_mini_btn(
                            ("tbl-del-row", table_idx),
                            format!("− {del_row_lbl}"),
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                let row = this
                                    .active_tab()
                                    .editing_cell
                                    .map(|(r, _)| r)
                                    .unwrap_or(row_count);
                                this.active_tab_mut().delete_table_row(table_idx, row);
                                cx.notify();
                            }),
                        ))
                        .child(tbl_mini_btn(
                            ("tbl-add-col", table_idx),
                            format!("+ {add_col_lbl}"),
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                let after = this
                                    .active_tab()
                                    .editing_cell
                                    .map(|(_, c)| c)
                                    .unwrap_or(cols.saturating_sub(1));
                                this.active_tab_mut().insert_table_col(table_idx, after);
                                cx.notify();
                            }),
                        ))
                        .child(tbl_mini_btn(
                            ("tbl-del-col", table_idx),
                            format!("− {del_col_lbl}"),
                            pal,
                            cx.listener(move |this, _, _, cx| {
                                let col = this
                                    .active_tab()
                                    .editing_cell
                                    .map(|(_, c)| c)
                                    .unwrap_or(cols.saturating_sub(1));
                                this.active_tab_mut().delete_table_col(table_idx, col);
                                cx.notify();
                            }),
                        )),
                )
                .child(tbl_mini_btn(
                    ("tbl-src", table_idx),
                    src_lbl,
                    pal,
                    cx.listener(move |this, _, window, cx| {
                        let t = this.active_tab_mut();
                        t.active_table = None;
                        t.editing_cell = None;
                        t.buffer.set_selection(Selection::caret(table_start_byte));
                        t.scroll_anchor_line = table_start_line;
                        this.editor_focus.focus(window, cx);
                        cx.notify();
                    }),
                )),
        )
    } else {
        None
    };

    div()
        .id(("md-table", table_idx))
        .my(px(if reading_only { 20.0 } else { 8.0 }))
        .w_full()
        .border_1()
        .border_color(pal.border)
        .flex()
        .flex_col()
        .when_some(edit_bar, |el, bar| el.child(bar))
        .child(
            div()
                .w_full()
                .flex()
                .bg(pal.sidebar_bg)
                .border_b_1()
                .border_color(pal.border)
                .children(header_cells),
        )
        .children(body_rows)
}

fn apply_col_align(
    cell: gpui::Stateful<gpui::Div>,
    align: ColumnAlign,
) -> gpui::Stateful<gpui::Div> {
    match align {
        ColumnAlign::Center => cell.justify_center(),
        ColumnAlign::Right => cell.justify_end(),
        ColumnAlign::Left | ColumnAlign::None => cell.justify_start(),
    }
}

fn tbl_mini_btn(
    id: (&'static str, usize),
    label: String,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .text_color(pal.fg_muted)
        .hover(|s| s.bg(pal.hover).text_color(pal.fg))
        .on_click(on_click)
        .child(label)
}
