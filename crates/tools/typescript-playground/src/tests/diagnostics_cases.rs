//! `main`'s `handleValidation` and the words of its status region.

use bridges::monaco::{Marker, Severity};

use crate::diagnostics::{Diagnostic, Level, kept, summary};

fn marker(severity: Severity, line: u32, column: u32, message: &str) -> Marker {
    Marker {
        column,
        end_column: column + 3,
        end_line: line + 1,
        line,
        message: message.to_owned(),
        severity,
    }
}

fn diagnostic(level: Level) -> Diagnostic {
    Diagnostic {
        column: 1,
        level,
        line: 1,
        message: "m".to_owned(),
    }
}

/// `main` keeps errors and warnings, as the line and column the marker starts.
#[test]
fn errors_and_warnings_are_kept_at_where_they_start() {
    let kept = kept(vec![
        marker(
            Severity::Error,
            3,
            7,
            "Type 'string' is not assignable to type 'number'.",
        ),
        marker(Severity::Warning, 5, 2, "'x' is declared but never used."),
    ]);
    assert_eq!(
        kept,
        [
            Diagnostic {
                column: 7,
                level: Level::Error,
                line: 3,
                message: "Type 'string' is not assignable to type 'number'.".to_owned(),
            },
            Diagnostic {
                column: 2,
                level: Level::Warning,
                line: 5,
                message: "'x' is declared but never used.".to_owned(),
            },
        ]
    );
}

#[test]
fn a_hint_and_an_information_are_not_listed() {
    let markers = vec![
        marker(Severity::Hint, 1, 1, "h"),
        marker(Severity::Info, 1, 1, "i"),
    ];
    assert_eq!(kept(markers).len(), 0);
}

/// Monaco's order stands: an error after a warning is listed after it.
#[test]
fn the_order_is_monaco_s() {
    let levels: Vec<Level> = kept(vec![
        marker(Severity::Warning, 9, 1, "w"),
        marker(Severity::Hint, 1, 1, "h"),
        marker(Severity::Error, 1, 1, "e"),
    ])
    .into_iter()
    .map(|d| d.level)
    .collect();
    assert_eq!(levels, [Level::Warning, Level::Error]);
}

#[test]
fn no_marker_is_no_diagnostic() {
    assert_eq!(kept(Vec::new()).len(), 0);
}

/// `main`: the label names the level and the line, then the message.
#[test]
fn a_row_is_named_by_its_level_line_and_message() {
    let error = Diagnostic {
        message: "Oops".to_owned(),
        line: 4,
        ..diagnostic(Level::Error)
    };
    let warning = Diagnostic {
        message: "Hmm".to_owned(),
        line: 12,
        ..diagnostic(Level::Warning)
    };
    assert_eq!(error.name(), "Error on line 4: Oops");
    assert_eq!(warning.name(), "Warning on line 12: Hmm");
}

/// `main`: `1 error`, `2 errors`, a comma between the two kinds, and a kind that
/// has none is left out.
#[test]
fn the_summary_counts_each_kind_and_leaves_out_one_with_none() {
    let of = |errors: usize, warnings: usize| {
        let mut all = vec![diagnostic(Level::Error); errors];
        all.extend(vec![diagnostic(Level::Warning); warnings]);
        summary(&all)
    };
    assert_eq!(of(1, 0), "1 error");
    assert_eq!(of(2, 0), "2 errors");
    assert_eq!(of(0, 1), "1 warning");
    assert_eq!(of(0, 3), "3 warnings");
    assert_eq!(of(1, 1), "1 error, 1 warning");
    assert_eq!(of(2, 3), "2 errors, 3 warnings");
    assert_eq!(of(0, 0), "");
}
