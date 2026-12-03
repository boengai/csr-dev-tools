//! What `main`'s `MarkdownTableGenerator.tsx` and its journeys do with the
//! grid. The table is `logic-markdown-table`'s, held to `main`'s there; what is
//! held here is what the Tool draws, saves and builds from the grid.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use logic_markdown_table::Align;
use ui::shells::generator::Edit;

use super::*;

/// What the grid drew: each attribute and text set, as `(name, text)`, in the
/// order the edits come, which is not the page's. A text node is `("#text", …)`.
fn drawn(table: Table) -> Vec<(String, String)> {
    let mut dom = VirtualDom::new_with_props(
        |table: Table| {
            let set = use_callback(|_: Edit<Table>| {});
            let typed = use_callback(|_: Edit<Table>| {});
            draw(&table, set, typed)
        },
        table,
    );
    dom.rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(text),
                ..
            } => Some((name.to_owned(), text)),
            Mutation::CreateTextNode { value, .. } => Some(("#text".to_owned(), value)),
            Mutation::NewEventListener { name, .. } => Some(("#listener".to_owned(), name.clone())),
            _ => None,
        })
        .collect()
}

/// The values set for `name`, least first.
fn values<'a>(drawn: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    let set = drawn.iter().filter(|(attribute, _)| attribute == name);
    let mut values: Vec<&str> = set.map(|(_, value)| value.as_str()).collect();
    values.sort_unstable();
    values
}

/// The journey: the table is on screen as soon as the Tool opens.
#[test]
fn it_builds_the_table_from_the_grid() {
    assert_eq!(
        Table::default().markdown().unwrap(),
        "| Header 1 | Header 2 | Header 3 |\n| :------- | :------- | :------- |\n|          |          |          |\n|          |          |          |"
    );
}

/// The journey types into a cell and the table has it.
#[test]
fn a_typed_cell_is_in_the_table() {
    let mut table = Table::default();
    table.set_cell(1, 0, "apple".to_owned());
    assert!(table.markdown().unwrap().contains("| apple "));
}

/// The persistence golden, as `main` wrote it.
#[test]
fn what_main_saved_is_read_back_and_written_the_same() {
    let saved = r#"{"alignments":["left","left","left"],"cols":3,"data":[["Header 1Name","Header 2","Header 3"],["Ada","",""],["","",""]],"rows":3}"#;
    let table: Table = serde_json::from_str(saved).unwrap();
    assert!(table.is_grid());
    assert_eq!(table.data[1][0], "Ada");
    assert_eq!(serde_json::to_string(&table).unwrap(), saved);
}

/// The layout fixture: `data` that is no grid is an alert for the status slot,
/// as the React suite's `dom` spec has it, and the editor shows a new grid.
#[test]
fn a_saved_table_that_is_no_grid_is_an_error_and_the_editor_shows_a_new_grid() {
    let table = Table {
        alignments: vec![Align::Left],
        ..Table::default()
    };
    assert_eq!(
        Table::markdown(&table),
        Err("The saved table is damaged — change any cell to start a new one".to_owned())
    );
    let shown = drawn(table);
    assert_eq!(
        values(&shown, "aria-label")
            .iter()
            .filter(|label| label.starts_with("Header column"))
            .count(),
        3
    );
}

/// The journeys find the boxes by these names: the header cells by "Header
/// column n", the others by "Row r, column n", the alignment buttons, and the
/// number boxes by their labels.
#[test]
fn the_grid_has_the_names_the_journeys_read() {
    let shown = drawn(Table::default());
    let labels = values(&shown, "aria-label");
    for label in [
        "Column 1 alignment: left",
        "Column 3 alignment: left",
        "Header column 1",
        "Header column 3",
    ] {
        assert!(labels.contains(&label), "{label}: {labels:?}");
    }
    assert!(labels.contains(&"Row 1, column 1"));
    assert!(labels.contains(&"Row 2, column 3"));
    assert_eq!(labels.len(), 3 + 9);
    let names = values(&shown, "name");
    assert!(names.contains(&"table-rows") && names.contains(&"table-cols"));
    assert!(names.contains(&"cell-0-0") && names.contains(&"cell-2-2"));
    assert_eq!(
        values(&shown, "placeholder"),
        ["", "", "", "", "", "", "Header 1", "Header 2", "Header 3"]
    );
    assert_eq!(
        values(&shown, "data-state")
            .iter()
            .filter(|s| **s == "header")
            .count(),
        3
    );
    assert_eq!(
        values(&shown, "data-state")
            .iter()
            .filter(|s| **s == "body")
            .count(),
        6
    );
}

/// The number boxes run 2 to 20 rows and 2 to 10 columns, as the grid does.
#[test]
fn the_number_boxes_have_the_ranges_and_values_the_grid_holds() {
    let shown = drawn(Table::default());
    assert_eq!(values(&shown, "min"), ["2", "2"]);
    assert_eq!(values(&shown, "max"), ["10", "20"]);
    let mut table = Table::default();
    table.change_rows("12");
    table.change_cols("5");
    let shown = drawn(table);
    let numbers = values(&shown, "value");
    assert!(
        numbers.contains(&"12") && numbers.contains(&"5"),
        "{numbers:?}"
    );
}

/// An alignment's button names it and shows its icon.
#[test]
fn an_alignment_button_names_the_alignment_and_shows_its_icon() {
    let mut table = Table::default();
    table.toggle_align(1);
    table.toggle_align(2);
    table.toggle_align(2);
    let shown = drawn(table);
    assert_eq!(
        values(&shown, "title"),
        ["Align: center", "Align: left", "Align: right"]
    );
    let texts = values(&shown, "#text");
    for icon in ["≡←", "≡", "→≡"] {
        assert!(texts.contains(&icon), "{icon}: {texts:?}");
    }
}

/// A cell is typed in and takes each key; a count is taken when its box is
/// committed, not on each key, or the first digit of `15` would cut the table
/// to 2 rows and lose the cells (Devin's finding on `main`'s own behaviour).
#[test]
fn a_cell_takes_each_key_and_a_count_is_taken_when_its_box_is_committed() {
    let shown = drawn(Table::default());
    let listeners = values(&shown, "#listener");
    let count = |name: &str| listeners.iter().filter(|heard| **heard == name).count();
    assert_eq!(count("input"), 9, "each cell, and nothing else");
    assert_eq!(count("change"), 2, "the two number boxes");
    assert_eq!(count("blur"), 2, "the two number boxes redraw on blur");
    assert_eq!(count("click"), 3, "an alignment button for each column");
}
