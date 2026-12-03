//! The grid the editor keeps: its size, its validity and its edits.

use super::*;

/// A grid of `rows` and `cols` made of `Header n` and empty cells.
fn blank(rows: u32, cols: u32) -> Table {
    let mut table = Table::default();
    table.change_cols(&cols.to_string());
    table.change_rows(&rows.to_string());
    table
}

fn cell(table: &Table, row: usize, col: usize) -> &str {
    &table.data[row][col]
}

#[test]
fn a_new_table_is_three_by_three_with_headers_and_left_alignments() {
    let table = Table::default();
    assert_eq!((table.rows, table.cols), (3, 3));
    assert_eq!(table.alignments, [Align::Left; 3]);
    assert_eq!(table.data[0], ["Header 1", "Header 2", "Header 3"]);
    assert_eq!(table.data[1], ["", "", ""]);
    assert_eq!(table.data[2], ["", "", ""]);
    assert!(table.is_grid());
}

#[test]
fn it_saves_what_main_saves_in_main_s_order() {
    let json = serde_json::to_string(&Table::default()).unwrap();
    assert_eq!(
        json,
        r#"{"alignments":["left","left","left"],"cols":3,"data":[["Header 1","Header 2","Header 3"],["","",""],["","",""]],"rows":3}"#
    );
}

#[test]
fn a_table_is_a_grid_when_its_parts_agree_and_it_is_a_size_the_editor_offers() {
    let table = Table::default();
    let broken = [
        Table {
            rows: 2,
            ..table.clone()
        },
        Table {
            rows: 4,
            ..table.clone()
        },
        Table {
            cols: 2,
            ..table.clone()
        },
        Table {
            cols: 4,
            ..table.clone()
        },
        Table {
            alignments: vec![LEFT; 2],
            ..table.clone()
        },
        Table {
            alignments: vec![LEFT; 4],
            ..table.clone()
        },
        Table {
            data: vec![vec![String::new(); 3]; 2],
            ..table.clone()
        },
        Table {
            data: vec![
                vec![String::new(); 3],
                vec![String::new(); 3],
                vec![String::new(); 2],
            ],
            ..table.clone()
        },
        Table {
            data: vec![
                vec![String::new(); 3],
                vec![String::new(); 4],
                vec![String::new(); 3],
            ],
            ..table.clone()
        },
    ];
    for table in broken {
        assert!(!table.is_grid(), "{table:?}");
    }
    // The size: the least and the greatest are grids, one more or less is not,
    // even where the parts agree (a saved table the editor could not draw).
    for (rows, cols) in [(2, 2), (20, 10), (2, 10), (20, 2)] {
        assert!(blank(rows, cols).is_grid(), "{rows}x{cols}");
    }
    for (rows, cols) in [(1, 3), (21, 3), (3, 1), (3, 11), (0, 0), (1000, 1000)] {
        let big = Table {
            alignments: vec![LEFT; cols as usize],
            cols,
            data: vec![vec![String::new(); cols as usize]; rows as usize],
            rows,
        };
        assert!(!big.is_grid(), "{rows}x{cols}");
    }
}

#[test]
fn a_damaged_table_shows_a_new_grid_and_is_an_error_to_build() {
    let damaged = Table {
        rows: 9,
        ..Table::default()
    };
    assert_eq!(damaged.shown(), Table::default());
    assert_eq!(
        damaged.markdown().unwrap_err(),
        "The saved table is damaged — change any cell to start a new one"
    );
    let mut table = Table::default();
    table.set_cell(1, 0, "ok".to_owned());
    assert_eq!(table.shown(), table);
    assert!(table.markdown().unwrap().contains("| ok "));
}

#[test]
fn an_edit_of_a_damaged_table_starts_from_a_new_grid() {
    let mut table = Table {
        data: vec![vec!["x".to_owned()]],
        ..Table::default()
    };
    table.set_cell(1, 1, "ok".to_owned());
    assert_eq!(cell(&table, 1, 1), "ok");
    assert_eq!(cell(&table, 0, 0), "Header 1");
    assert!(table.is_grid());
    for edit in [
        |t: &mut Table| t.toggle_align(0),
        |t: &mut Table| t.change_rows("4"),
        |t: &mut Table| t.change_cols("4"),
    ] {
        let mut table = Table {
            rows: 9,
            ..Table::default()
        };
        edit(&mut table);
        assert!(table.is_grid());
    }
}

#[test]
fn a_cell_is_set_and_one_that_is_not_there_is_left() {
    let mut table = Table::default();
    table.set_cell(0, 2, "Name".to_owned());
    table.set_cell(2, 1, " a|b ".to_owned());
    assert_eq!(cell(&table, 0, 2), "Name");
    assert_eq!(
        cell(&table, 2, 1),
        " a|b ",
        "what is typed is kept as typed"
    );
    let before = table.clone();
    table.set_cell(3, 0, "x".to_owned());
    table.set_cell(0, 3, "x".to_owned());
    assert_eq!(table, before);
}

#[test]
fn an_alignment_is_toggled_for_its_column_alone() {
    let mut table = Table::default();
    table.toggle_align(1);
    assert_eq!(table.alignments, [LEFT, Align::Center, LEFT]);
    table.toggle_align(1);
    table.toggle_align(2);
    assert_eq!(table.alignments, [LEFT, Align::Right, Align::Center]);
    let before = table.clone();
    table.toggle_align(3);
    assert_eq!(table, before, "a column that is not there is left");
}

#[test]
fn rows_are_added_empty_and_taken_from_the_end() {
    let mut table = Table::default();
    table.set_cell(1, 0, "keep".to_owned());
    table.set_cell(2, 0, "drop".to_owned());
    table.change_rows("5");
    assert_eq!((table.rows, table.data.len()), (5, 5));
    assert_eq!(table.data[3], ["", "", ""]);
    assert_eq!(table.data[4], ["", "", ""]);
    assert_eq!(cell(&table, 2, 0), "drop");
    table.change_rows("2");
    assert_eq!((table.rows, table.data.len()), (2, 2));
    assert_eq!(cell(&table, 1, 0), "keep");
}

#[test]
fn columns_are_added_empty_and_left_aligned_and_taken_from_the_right() {
    let mut table = Table::default();
    table.toggle_align(2);
    table.set_cell(1, 2, "gone".to_owned());
    table.change_cols("4");
    assert_eq!((table.cols, table.data[0].len()), (4, 4));
    assert_eq!(table.data[0][3], "");
    assert_eq!(table.data[2][3], "");
    assert_eq!(table.alignments, [LEFT, LEFT, Align::Center, LEFT]);
    table.change_cols("2");
    assert_eq!(table.cols, 2);
    assert!(table.data.iter().all(|row| row.len() == 2));
    assert_eq!(table.alignments, [LEFT, LEFT]);
    assert_eq!(table.data[0], ["Header 1", "Header 2"]);
}

/// `Number(text)` held to the range: an empty box is 0, so the least; a
/// fraction is held to the whole number below it.
#[test]
fn a_count_is_held_to_its_range_as_a_number() {
    for (text, rows, cols) in [
        ("", 2, 2),
        ("0", 2, 2),
        ("-5", 2, 2),
        ("1", 2, 2),
        ("2", 2, 2),
        ("7", 7, 7),
        ("10", 10, 10),
        ("11", 11, 10),
        ("20", 20, 10),
        ("21", 20, 10),
        ("1e1", 10, 10),
        (".5e1", 5, 5),
        ("4.9", 4, 4),
        ("2.9999", 2, 2),
        ("1e400", 20, 10),
        ("nan", 2, 2),
        (" 6 ", 6, 6),
    ] {
        let mut table = Table::default();
        table.change_rows(text);
        assert_eq!(
            (table.rows, table.data.len()),
            (rows, rows as usize),
            "rows {text:?}"
        );
        table.change_cols(text);
        assert_eq!(
            (table.cols, table.data[0].len()),
            (cols, cols as usize),
            "cols {text:?}"
        );
        assert!(table.is_grid());
    }
}
