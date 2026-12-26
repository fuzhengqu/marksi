use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement};
use marksi_core::table_model::{ColumnAlign, TableModel};

use crate::app_state::StudioApp;
use crate::theme::StudioPalette;

/// True WYSIWYG visual GFM table editor: click any cell to edit inline,
/// navigate with Tab/Shift+Tab/Enter, insert/delete rows and columns, and
/// toggle Left/Center/Right column alignment with CJK-width-aligned Markdown write-back.
pub fn render_visual_table(
    app: &StudioApp,
    table_idx: usize,
    table: &TableModel,
    pal: &StudioPalette,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let tab = app.active_tab();
    let is_active_table = tab.active_table == Some(table_idx);
    let editing_cell = if is_active_table {
        tab.editing_cell
    } else {
        None
    };
    let draft = tab.table_cell_draft.clone();
    let cols = table.col_count();
    let row_count = table.rows.len();

    div()
        .id(("visual-table", table_idx))
        .my(px(10.0))
        .rounded(px(8.0))
        .bg(pal.bg_elevated)
        .border_1()
        .border_color(if is_active_table {
            pal.accent
        } else {
            pal.border
        })
        .flex()
        .flex_col()
        .overflow_hidden()
        // Table toolbar: +Row / -Row / +Col / -Col / Align
        .child(
            div()
                .px(px(8.0))
                .py(px(5.0))
                .bg(pal.sidebar_bg)
                .border_b_1()
                .border_color(pal.border)
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.fg_muted)
                        .child(format!(
                            "{} ({}×{})",
                            app.t("Table"),
                            table.total_rows(),
                            cols
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(tbl_btn(
                            ("tbl-add-row", table_idx),
                            "+Row",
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
                        .child(tbl_btn(
                            ("tbl-del-row", table_idx),
                            "−Row",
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
                        .child(tbl_btn(
                            ("tbl-add-col", table_idx),
                            "+Col",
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
                        .child(tbl_btn(
                            ("tbl-del-col", table_idx),
                            "−Col",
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
                ),
        )
        // Header row with per-column alignment toggle
        .child(
            div()
                .w_full()
                .flex()
                .bg(pal.badge_bg)
                .border_b_1()
                .border_color(pal.border)
                .children((0..cols).map(|col| {
                    let text = table.cell(0, col).to_string();
                    let align = table
                        .alignments
                        .get(col)
                        .copied()
                        .unwrap_or(ColumnAlign::None);
                    let align_glyph = match align {
                        ColumnAlign::Left => "⇤",
                        ColumnAlign::Center => "⇔",
                        ColumnAlign::Right => "⇥",
                        ColumnAlign::None => "≡",
                    };
                    let is_ed = editing_cell == Some((0, col));
                    let display = if is_ed { draft.clone() } else { text.clone() };
                    let cell_id = table_idx * 10000 + col;
                    div()
                        .id(("tbl-hdr", cell_id))
                        .flex_1()
                        .px(px(10.0))
                        .py(px(6.0))
                        .border_r_1()
                        .border_color(pal.border)
                        .cursor_pointer()
                        .bg(if is_ed { pal.accent_soft } else { pal.badge_bg })
                        .flex()
                        .items_center()
                        .justify_between()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let tab = this.active_tab_mut();
                            tab.active_table = Some(table_idx);
                            tab.editing_cell = Some((0, col));
                            tab.table_cell_draft = text.clone();
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.fg)
                                .child(display),
                        )
                        .child(
                            div()
                                .id(("tbl-align", cell_id))
                                .px(px(4.0))
                                .rounded(px(3.0))
                                .text_xs()
                                .text_color(pal.accent)
                                .hover(|s| s.bg(pal.bg_elevated))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.active_tab_mut().cycle_table_align(table_idx, col);
                                    cx.notify();
                                }))
                                .child(align_glyph),
                        )
                })),
        )
        // Body rows
        .children((0..table.rows.len()).map(|r_idx| {
            let row_num = r_idx + 1;
            let row_bg = if r_idx % 2 == 1 {
                pal.bg
            } else {
                pal.bg_elevated
            };
            div()
                .w_full()
                .flex()
                .bg(row_bg)
                .border_b_1()
                .border_color(pal.border)
                .children((0..cols).map(|col| {
                    let text = table.cell(row_num, col).to_string();
                    let align = table
                        .alignments
                        .get(col)
                        .copied()
                        .unwrap_or(ColumnAlign::None);
                    let is_ed = editing_cell == Some((row_num, col));
                    let display = if is_ed { draft.clone() } else { text.clone() };
                    let cell_id = table_idx * 10000 + row_num * 100 + col;
                    let cell = div()
                        .id(("tbl-cell", cell_id))
                        .flex_1()
                        .px(px(10.0))
                        .py(px(6.0))
                        .border_r_1()
                        .border_color(pal.border)
                        .cursor_pointer()
                        .bg(if is_ed { pal.accent_soft } else { row_bg })
                        .flex()
                        .items_center()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let tab = this.active_tab_mut();
                            tab.active_table = Some(table_idx);
                            tab.editing_cell = Some((row_num, col));
                            tab.table_cell_draft = text.clone();
                            cx.notify();
                        }));
                    let cell = match align {
                        ColumnAlign::Center => cell.justify_center(),
                        ColumnAlign::Right => cell.justify_end(),
                        _ => cell.justify_start(),
                    };
                    cell.child(
                        div()
                            .text_xs()
                            .text_color(if display.is_empty() {
                                pal.fg_muted
                            } else {
                                pal.fg
                            })
                            .child(if display.is_empty() {
                                "·".to_string()
                            } else {
                                display
                            }),
                    )
                }))
        }))
}

fn tbl_btn(
    id: (&'static str, usize),
    label: &'static str,
    pal: &StudioPalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .bg(pal.badge_bg)
        .text_color(pal.fg)
        .hover(|s| s.bg(pal.accent_soft).text_color(pal.accent))
        .on_click(on_click)
        .child(label)
}
