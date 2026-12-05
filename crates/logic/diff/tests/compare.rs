//! `compare` over every pair of small texts: its rows, its unified diff and
//! its changes agree with the functions each of them replaces.

use logic_diff::{Kind, Row, compare, create_unified_diff, diff_lines};

/// Every text of up to four lines over `a`, `b` and `c`, with and without a
/// newline after the last line.
fn texts() -> Vec<String> {
    let mut lists: Vec<Vec<&str>> = vec![Vec::new()];
    let mut last = lists.clone();
    for _ in 0..4 {
        last = last
            .iter()
            .flat_map(|list| ["a", "b", "c"].map(|line| [&list[..], &[line]].concat()))
            .collect();
        lists.extend(last.clone());
    }
    lists
        .into_iter()
        .flat_map(|list| {
            let joined = list.join("\n");
            let ended = if list.is_empty() {
                joined.clone()
            } else {
                joined.clone() + "\n"
            };
            [joined, ended]
        })
        .collect()
}

fn lines_of(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// The text of one side's cells that hold a line, and their numbers.
fn side<'a>(
    rows: &'a [Row],
    of: impl Fn(&'a Row) -> (Option<usize>, &'a str, Kind),
) -> (Vec<usize>, Vec<&'a str>) {
    rows.iter()
        .map(of)
        .filter(|(_, _, kind)| *kind != Kind::Empty)
        .filter_map(|(number, text, _)| number.map(|number| (number, text)))
        .unzip()
}

#[test]
fn the_rows_hold_every_line_of_both_texts_once_and_in_order() {
    let all = texts();
    for original in &all {
        for modified in &all {
            let compared = compare(original, modified).unwrap();
            assert!(compared.minimal);
            assert_eq!(compared.total_rows, compared.rows.len());
            let (numbers, lines) = side(&compared.rows, |row| {
                (row.left.number, &row.left.text, row.left.kind)
            });
            assert_eq!(lines, lines_of(original), "{original:?} {modified:?}");
            assert_eq!(numbers, (1..=lines.len()).collect::<Vec<_>>());
            let (numbers, lines) = side(&compared.rows, |row| {
                (row.right.number, &row.right.text, row.right.kind)
            });
            assert_eq!(lines, lines_of(modified), "{original:?} {modified:?}");
            assert_eq!(numbers, (1..=lines.len()).collect::<Vec<_>>());
        }
    }
}

#[test]
fn a_cell_is_empty_only_opposite_a_line_of_the_other_side() {
    let all = texts();
    for original in &all {
        for modified in &all {
            for row in compare(original, modified).unwrap().rows {
                let (left, right) = (row.left.kind, row.right.kind);
                assert!(
                    matches!(
                        (left, right),
                        (Kind::Unchanged, Kind::Unchanged)
                            | (Kind::Removed, Kind::Added | Kind::Empty)
                            | (Kind::Empty, Kind::Added)
                    ),
                    "{left:?} {right:?}"
                );
                // Only a pair of changed lines is marked with spans.
                let paired = (left, right) == (Kind::Removed, Kind::Added);
                assert_eq!(row.left.spans.is_some(), paired);
                assert_eq!(row.right.spans.is_some(), paired);
            }
        }
    }
}

#[test]
fn the_unified_diff_is_the_one_the_function_makes() {
    let all = texts();
    for original in &all {
        for modified in &all {
            assert_eq!(
                compare(original, modified).unwrap().unified,
                create_unified_diff(original, modified, 3),
                "{original:?} {modified:?}"
            );
        }
    }
}

/// The rows are made of the changes `diff_lines` gives: the lines that are
/// removed, in order, are the left cells that are removed.
#[test]
fn the_changed_rows_are_the_changes_of_diff_lines() {
    let all = texts();
    for original in &all {
        for modified in &all {
            let removed: Vec<String> = diff_lines(original, modified)
                .iter()
                .filter(|change| change.removed)
                .flat_map(|change| lines_of(&change.value).into_iter().map(str::to_owned))
                .collect();
            let rows = compare(original, modified).unwrap().rows;
            let cells: Vec<String> = rows
                .iter()
                .filter(|row| row.left.kind == Kind::Removed)
                .map(|row| row.left.text.clone())
                .collect();
            assert_eq!(cells, removed, "{original:?} {modified:?}");
        }
    }
}
