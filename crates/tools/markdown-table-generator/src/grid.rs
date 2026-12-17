//! The options: the number of rows and columns, and the grid of cells under an
//! alignment button for each column. A cell is typed in, so it takes the typed
//! setter (a pause before the table is built); the sizes and the alignments are
//! pressed or stepped, so they take the immediate one.

use dioxus::prelude::*;
use logic_markdown_table::{Align, COLS, ROWS, Table};
use ui::shells::generator::Edit;

use crate::boxes::{Cell, NumberField};

/// What an alignment's button shows.
fn icon(align: Align) -> &'static str {
    match align {
        Align::Left => "≡←",
        Align::Center => "≡",
        Align::Right => "→≡",
    }
}

/// The rows and columns, then the grid. A saved table that is not a grid is
/// drawn as a new one, and the first edit replaces it.
pub(crate) fn draw(
    options: &Table,
    set: Callback<Edit<Table>>,
    typed: Callback<Edit<Table>>,
) -> Element {
    let table = options.shown();
    rsx! {
        div { class: "flex items-center gap-4",
            div { class: "w-24",
                NumberField {
                    label: "Rows",
                    name: "table-rows",
                    least: ROWS.0,
                    greatest: ROWS.1,
                    value: table.rows,
                    on_change: move |text: String| {
                        set.call(Box::new(move |table: &mut Table| table.change_rows(&text)));
                    },
                }
            }
            div { class: "w-24",
                NumberField {
                    label: "Cols",
                    name: "table-cols",
                    least: COLS.0,
                    greatest: COLS.1,
                    value: table.cols,
                    on_change: move |text: String| {
                        set.call(Box::new(move |table: &mut Table| table.change_cols(&text)));
                    },
                }
            }
        }
        div { class: "overflow-auto",
            table { class: "w-full border-collapse",
                thead {
                    tr {
                        for (col, align) in table.alignments.iter().copied().enumerate() {
                            th {
                                key: "{col}",
                                class: "border border-gray-800 p-1",
                                button {
                                    aria_label: "Column {col + 1} alignment: {align.name()}",
                                    class: "w-full rounded bg-gray-900 px-2 py-1 text-body-xs text-gray-400 hover:text-primary",
                                    onclick: move |_| {
                                        set.call(Box::new(move |table: &mut Table| table.toggle_align(col)));
                                    },
                                    title: "Align: {align.name()}",
                                    r#type: "button",
                                    "{icon(align)}"
                                }
                            }
                        }
                    }
                }
                tbody {
                    for (row, cells) in table.data.iter().enumerate() {
                        tr { key: "{row}",
                            for (col, cell) in cells.iter().enumerate() {
                                td {
                                    key: "{col}",
                                    class: "border border-gray-800 p-1 data-[state=header]:[&_input]:font-bold data-[state=header]:[&_input]:text-gray-100",
                                    "data-state": if row == 0 { "header" } else { "body" },
                                    Cell {
                                        label: if row == 0 { format!("Header column {}", col + 1) } else { format!("Row {row}, column {}", col + 1) },
                                        name: format!("cell-{row}-{col}"),
                                        placeholder: if row == 0 { format!("Header {}", col + 1) } else { String::new() },
                                        value: cell.clone(),
                                        on_input: move |text: String| {
                                            typed.call(Box::new(move |table: &mut Table| table.set_cell(row, col, text)));
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
