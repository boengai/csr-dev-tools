//! The side-by-side rows, case for case from `main`'s `src/utils/diff.spec.ts`
//! (`computeSideBySideDiff`), and the rows' own contract.

use logic_diff::{Cell, Kind, Row, Span, SpanKind, compare};

fn rows(original: &str, modified: &str) -> Vec<Row> {
    match compare(original, modified) {
        Ok(compared) => compared.rows,
        Err(too_large) => unreachable!("{too_large:?}"),
    }
}

fn kinds(row: &Row) -> (Kind, Kind) {
    (row.left.kind, row.right.kind)
}

fn plain(number: usize, text: &str, kind: Kind) -> Cell {
    Cell {
        number: Some(number),
        text: text.to_owned(),
        spans: None,
        kind,
    }
}

fn empty() -> Cell {
    Cell {
        number: None,
        text: String::new(),
        spans: None,
        kind: Kind::Empty,
    }
}

fn span(text: &str, kind: SpanKind) -> Span {
    Span {
        text: text.to_owned(),
        kind,
    }
}

/// `should return empty array for both empty inputs`
#[test]
fn two_empty_texts_have_no_rows() {
    let none = compare("", "").unwrap();
    assert_eq!(none.rows, Vec::<Row>::new());
    assert_eq!((none.total_rows, none.unified.as_str()), (0, ""));
    assert!(none.minimal);
}

/// `should return all unchanged rows for identical texts`
#[test]
fn identical_texts_are_unchanged_rows_numbered_alike() {
    let rows = rows("alpha\nbeta\ngamma\n", "alpha\nbeta\ngamma\n");
    assert_eq!(
        rows,
        [
            Row {
                left: plain(1, "alpha", Kind::Unchanged),
                right: plain(1, "alpha", Kind::Unchanged)
            },
            Row {
                left: plain(2, "beta", Kind::Unchanged),
                right: plain(2, "beta", Kind::Unchanged)
            },
            Row {
                left: plain(3, "gamma", Kind::Unchanged),
                right: plain(3, "gamma", Kind::Unchanged)
            },
        ]
    );
}

/// `should handle added-only lines`
#[test]
fn added_lines_have_an_empty_cell_on_the_left() {
    let rows = rows("a\n", "a\nb\nc\n");
    assert_eq!(
        rows,
        [
            Row {
                left: plain(1, "a", Kind::Unchanged),
                right: plain(1, "a", Kind::Unchanged)
            },
            Row {
                left: empty(),
                right: plain(2, "b", Kind::Added)
            },
            Row {
                left: empty(),
                right: plain(3, "c", Kind::Added)
            },
        ]
    );
}

/// `should handle removed-only lines`
#[test]
fn removed_lines_have_an_empty_cell_on_the_right() {
    let rows = rows("a\nb\nc\n", "a\n");
    assert_eq!(
        rows,
        [
            Row {
                left: plain(1, "a", Kind::Unchanged),
                right: plain(1, "a", Kind::Unchanged)
            },
            Row {
                left: plain(2, "b", Kind::Removed),
                right: empty()
            },
            Row {
                left: plain(3, "c", Kind::Removed),
                right: empty()
            },
        ]
    );
}

/// `should produce inline spans for paired modified lines`
#[test]
fn a_removed_line_beside_an_added_one_marks_the_words_that_changed() {
    let rows = rows("hello world\n", "hello earth\n");
    assert_eq!(
        rows,
        [Row {
            left: Cell {
                number: Some(1),
                text: "hello world".to_owned(),
                spans: Some(vec![
                    span("hello ", SpanKind::Equal),
                    span("world", SpanKind::Removed)
                ]),
                kind: Kind::Removed,
            },
            right: Cell {
                number: Some(1),
                text: "hello earth".to_owned(),
                spans: Some(vec![
                    span("hello ", SpanKind::Equal),
                    span("earth", SpanKind::Added)
                ]),
                kind: Kind::Added,
            },
        }]
    );
}

/// `should handle more removed than added lines`
#[test]
fn the_first_removed_line_pairs_and_the_rest_stand_alone() {
    let rows = rows("a\nb\nc\n", "x\n");
    assert_eq!(rows.len(), 3);
    assert_eq!(kinds(&rows[0]), (Kind::Removed, Kind::Added));
    assert_eq!(kinds(&rows[1]), (Kind::Removed, Kind::Empty));
    assert_eq!(kinds(&rows[2]), (Kind::Removed, Kind::Empty));
    assert_eq!(rows[0].right.number, Some(1));
    assert_eq!(rows[2].left.number, Some(3));
    assert_eq!(rows[2].right.number, None);
    assert!(rows[1].left.spans.is_none());
}

/// `should handle more added than removed lines`
#[test]
fn the_first_added_line_pairs_and_the_rest_stand_alone() {
    let rows = rows("a\n", "x\ny\nz\n");
    assert_eq!(rows.len(), 3);
    assert_eq!(kinds(&rows[0]), (Kind::Removed, Kind::Added));
    assert_eq!(kinds(&rows[1]), (Kind::Empty, Kind::Added));
    assert_eq!(kinds(&rows[2]), (Kind::Empty, Kind::Added));
    assert_eq!(rows[2].right.number, Some(3));
    assert_eq!(rows[2].left.number, None);
    assert!(rows[2].right.spans.is_none());
}

/// `should maintain continuous line numbers across mixed changes`
#[test]
fn line_numbers_run_on_through_mixed_changes() {
    let rows = rows("a\nb\nc\nd\n", "a\nx\nc\ny\nz\n");
    let left: Vec<usize> = rows.iter().filter_map(|row| row.left.number).collect();
    let right: Vec<usize> = rows.iter().filter_map(|row| row.right.number).collect();
    assert_eq!(left, [1, 2, 3, 4]);
    assert_eq!(right, [1, 2, 3, 4, 5]);
}

/// `should handle large texts without error`
#[test]
fn a_thousand_lines_with_one_changed_pair_a_row_each() {
    let lines: Vec<String> = (0..1000).map(|i| format!("line {i}")).collect();
    let original = lines.join("\n") + "\n";
    let modified = lines
        .iter()
        .enumerate()
        .map(|(i, line)| if i == 500 { "changed line" } else { line })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let rows = rows(&original, &modified);
    assert_eq!(rows.len(), 1000);
    let paired: Vec<&Row> = rows
        .iter()
        .filter(|row| kinds(row) == (Kind::Removed, Kind::Added))
        .collect();
    assert_eq!(paired.len(), 1);
    assert!(paired[0].left.spans.is_some());
    assert_eq!(paired[0].left.number, Some(501));
}

/// A run of removed lines waits for the run of added ones after it, and not
/// for any other: two changes with a line between them pair apart.
#[test]
fn each_run_of_removed_lines_pairs_with_the_added_lines_after_it() {
    let rows = rows("a\nb\nm\nc\nd\n", "x\nm\ny\nz\n");
    let shape: Vec<(Kind, Kind)> = rows.iter().map(kinds).collect();
    assert_eq!(
        shape,
        [
            (Kind::Removed, Kind::Added),
            (Kind::Removed, Kind::Empty),
            (Kind::Unchanged, Kind::Unchanged),
            (Kind::Removed, Kind::Added),
            (Kind::Removed, Kind::Added),
        ]
    );
    assert_eq!(rows[1].left.text, "b");
    assert_eq!(rows[4].right.text, "z");
}

/// Lines are split on `\n` alone, as `value.split('\n')` does, so a carriage
/// return stays in its line. A last line with no newline is a line.
#[test]
fn lines_split_at_newlines_alone() {
    let rows = rows("a\r\nb", "a\r\nc");
    assert_eq!(rows[0].left, plain(1, "a\r", Kind::Unchanged));
    assert_eq!(rows[1].left.text, "b");
    assert_eq!(rows[1].right.text, "c");
    // A blank line is a line.
    let rows = rows_of_blank();
    assert_eq!(rows[0].left, plain(1, "", Kind::Unchanged));
    assert_eq!(rows[1].left, plain(2, "", Kind::Removed));
}

fn rows_of_blank() -> Vec<Row> {
    rows("\n\n", "\n")
}

/// `should detect trailing newline difference`: `hello\n` against `hello` is a
/// removed line and an added one that differ in no word.
#[test]
fn a_missing_final_newline_pairs_the_two_lines() {
    let rows = rows("hello\n", "hello");
    assert_eq!(rows.len(), 1);
    assert_eq!(kinds(&rows[0]), (Kind::Removed, Kind::Added));
    assert_eq!(
        rows[0].left.spans,
        Some(vec![span("hello", SpanKind::Equal)])
    );
}

/// The words of a pair are diffed as `diffWords` does: whitespace is a token.
#[test]
fn spans_keep_the_whitespace_between_words() {
    let rows = rows("a  b c\n", "a b  c\n");
    let spans = |cell: &Cell| -> Vec<(String, SpanKind)> {
        cell.spans
            .as_ref()
            .unwrap()
            .iter()
            .map(|span| (span.text.clone(), span.kind))
            .collect()
    };
    let (left, right) = (spans(&rows[0].left), spans(&rows[0].right));
    let joined =
        |parts: &[(String, SpanKind)]| parts.iter().map(|p| p.0.as_str()).collect::<String>();
    assert_eq!(joined(&left), "a  b c");
    assert_eq!(joined(&right), "a b  c");
    assert!(left.iter().any(|part| part.1 == SpanKind::Removed));
    assert!(right.iter().any(|part| part.1 == SpanKind::Added));
}
