//! What the shell draws under the two texts: the output region, and its rows.

use std::cell::RefCell;

use super::super::diff::{Change, DiffCell, DiffRow, DiffSpan, Mark};
use super::super::grid::{EMPTY, output};
use super::*;
use crate::test_support::templates::{Templates, templates};

thread_local! {
    static DRAWN: RefCell<Option<Rc<Diff>>> = const { RefCell::new(None) };
}

fn cell(number: usize, text: &str, mark: Mark) -> DiffCell {
    DiffCell {
        number: Some(number),
        text: text.to_owned(),
        spans: None,
        mark,
    }
}

fn empty() -> DiffCell {
    DiffCell {
        number: None,
        text: String::new(),
        spans: None,
        mark: Mark::Empty,
    }
}

fn draw(diff: Option<Diff>) -> Templates {
    DRAWN.with_borrow_mut(|drawn| *drawn = diff.map(Rc::new));
    templates(|| DRAWN.with_borrow(|drawn| output(drawn.as_ref())))
}

fn with_rows(rows: Vec<DiffRow>) -> Diff {
    Diff {
        rows,
        unified: "@@ unified".to_owned(),
        notices: Vec::new(),
    }
}

fn has(drawn: &Templates, name: &str, value: &str) -> bool {
    drawn
        .attributes
        .iter()
        .any(|&(n, v)| n == name && v == value)
        || drawn.set.iter().any(|(n, v)| *n == name && v == value)
}

/// The layout contract: the output is `tool-output`, and a Tool with no diff
/// says so in `empty-state`, with its Copy still there, disabled.
#[test]
fn no_diff_is_the_empty_state_with_a_disabled_copy() {
    let drawn = draw(None);
    assert!(has(&drawn, "data-slot", "tool-output"));
    assert!(has(&drawn, "data-slot", "empty-state"));
    assert!(has(&drawn, "aria-label", "Copy diff to clipboard"));
    assert!(has(&drawn, "disabled", "true"));
    assert!(drawn.written.iter().any(|text| text == EMPTY));
}

/// A diff of no rows (two texts that are the same) has none to draw.
#[test]
fn a_diff_with_no_rows_is_the_empty_state() {
    let drawn = draw(Some(with_rows(Vec::new())));
    assert!(has(&drawn, "data-slot", "empty-state"));
}

#[test]
fn a_diff_draws_its_rows_and_no_empty_state_and_an_enabled_copy() {
    let drawn = draw(Some(with_rows(vec![DiffRow {
        left: cell(1, "old", Mark::Removed),
        right: cell(1, "new", Mark::Added),
    }])));
    assert!(has(&drawn, "data-slot", "tool-output"));
    assert!(!has(&drawn, "data-slot", "empty-state"));
    assert!(has(&drawn, "disabled", "false"));
    assert!(has(&drawn, "role", "region"));
    assert!(has(&drawn, "aria-live", "polite"));
    assert!(drawn.texts.contains(&"Original"));
    assert!(drawn.texts.contains(&"Modified"));
    for text in ["old", "new", "1"] {
        assert!(
            drawn.written.iter().any(|written| written == text),
            "{text}"
        );
    }
}

/// Each cell, its bar and its text say what the line is, which the stylesheet
/// colours.
#[test]
fn each_mark_is_the_state_of_its_cell() {
    let drawn = draw(Some(with_rows(vec![
        DiffRow {
            left: cell(1, "same", Mark::Unchanged),
            right: cell(1, "same", Mark::Unchanged),
        },
        DiffRow {
            left: cell(2, "gone", Mark::Removed),
            right: empty(),
        },
        DiffRow {
            left: empty(),
            right: cell(2, "new", Mark::Added),
        },
    ])));
    let states: Vec<&str> = drawn
        .set
        .iter()
        .filter(|(name, _)| *name == "data-state")
        .map(|(_, state)| state.as_str())
        .collect();
    // Three parts to a cell, two cells to a row.
    assert_eq!(states.len(), 18);
    for state in ["unchanged", "removed", "added", "empty"] {
        assert_eq!(
            states.iter().filter(|&&s| s == state).count(),
            match state {
                "unchanged" | "empty" => 6,
                _ => 3,
            },
            "{state}"
        );
    }
}

/// The words that differ in a changed line are tinted by the side they are on.
#[test]
fn words_that_differ_are_tinted_by_their_side() {
    let spans = |change| {
        Some(vec![
            DiffSpan {
                text: "same ".to_owned(),
                change: Change::Equal,
            },
            DiffSpan {
                text: "odd".to_owned(),
                change,
            },
        ])
    };
    let drawn = draw(Some(with_rows(vec![DiffRow {
        left: DiffCell {
            spans: spans(Change::Removed),
            ..cell(1, "same odd", Mark::Removed)
        },
        right: DiffCell {
            spans: spans(Change::Added),
            ..cell(1, "same odd", Mark::Added)
        },
    }])));
    assert!(has(&drawn, "class", "bg-error/25"));
    assert!(has(&drawn, "class", "bg-success/25"));
    assert!(drawn.written.iter().any(|written| written == "odd"));
}

/// A line is drawn as text, whatever it holds: a user's text is never markup.
#[test]
fn a_line_that_looks_like_markup_is_text() {
    let line = "<img src=x onerror=alert(1)>";
    let drawn = draw(Some(with_rows(vec![DiffRow {
        left: cell(1, line, Mark::Removed),
        right: empty(),
    }])));
    assert!(drawn.written.iter().any(|written| written == line));
    assert!(!drawn.tags.contains(&"img"));
    assert!(!drawn.set.iter().any(|(name, _)| name.starts_with("on")));
}

/// A blank line is drawn as a space, as `main`'s `content || ' '` draws it.
#[test]
fn a_blank_line_is_drawn_as_a_space() {
    let drawn = draw(Some(with_rows(vec![DiffRow {
        left: cell(1, "", Mark::Unchanged),
        right: cell(1, "", Mark::Unchanged),
    }])));
    assert!(drawn.texts.contains(&" ") || drawn.written.iter().any(|text| text == " "));
}

/// A line's text is styled as `main`'s `DiffCell` styles it: under no
/// `white-space` class, so the browser collapses its indentation. A token too
/// long for its column still breaks.
#[test]
fn the_text_of_a_line_is_drawn_under_no_white_space_class() {
    let drawn = draw(Some(with_rows(vec![DiffRow {
        left: cell(1, "    four", Mark::Removed),
        right: cell(1, "  two", Mark::Added),
    }])));
    // The text itself is whole: only the drawing collapses its spaces.
    assert!(drawn.written.iter().any(|text| text == "    four"));
    let classes: Vec<&str> = drawn
        .attributes
        .iter()
        .filter(|&&(name, _)| name == "class")
        .flat_map(|&(_, value)| value.split_whitespace())
        .collect();
    assert!(
        !classes.iter().any(|class| class.contains("whitespace-")),
        "{classes:?}"
    );
    assert!(classes.contains(&"[overflow-wrap:anywhere]"), "{classes:?}");
}
