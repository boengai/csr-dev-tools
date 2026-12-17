//! What `main`'s `TypescriptPlayground` draws that the state decides.

use super::page::{Args, render};
use crate::diagnostics::{Diagnostic, Level};

fn row(level: Level, line: u32, column: u32, message: &str) -> Diagnostic {
    Diagnostic {
        column,
        level,
        line,
        message: message.to_owned(),
    }
}

/// Two labelled panes, each with its heading, and the elements the bridge
/// makes the editors in; the copy button is named as `main`'s is.
#[test]
fn the_two_panes_are_labelled_and_hold_the_editor_elements() {
    let page = render(Args::ready());
    assert!(page.names("TypeScript code editor"));
    assert!(page.names("JavaScript output (read-only)"));
    assert!(page.says("TypeScript") && page.says("JavaScript"));
    // A render writes the templates from the last to the first.
    let mut ids = page.attrs("id");
    ids.sort_unstable();
    assert_eq!(
        ids,
        ["typescript-playground-js", "typescript-playground-ts"]
    );
    assert!(page.names("Copy JS to clipboard"));
    assert!(!page.names("Copy Copy JS to clipboard"));
}

/// While the editors load, each pane shows `main`'s skeleton.
#[test]
fn a_skeleton_covers_each_editor_while_it_loads() {
    let loading = render(Args {
        loading: true,
        ..Args::ready()
    });
    assert_eq!(
        loading
            .texts
            .iter()
            .filter(|text| *text == "Loading editor...")
            .count(),
        2
    );
    assert!(!render(Args::ready()).says("Loading editor..."));
}

/// The region is `aria-live` and a `status`, which the e2e reads by role.
#[test]
fn the_diagnostics_are_a_polite_status_region() {
    let page = render(Args::ready());
    assert_eq!(page.attrs("aria-live"), ["polite"]);
    assert_eq!(page.attrs("role"), ["status"]);
}

#[test]
fn with_no_diagnostics_it_says_no_errors() {
    let page = render(Args::ready());
    assert!(page.says("No errors"));
    assert!(!page.says("1 error"));
}

/// The counts, then a row for each: the mark, `Line l:c`, the message, and a
/// name for assistive technology.
#[test]
fn diagnostics_are_counted_and_listed_with_their_places() {
    let page = render(Args {
        diagnostics: vec![
            row(
                Level::Error,
                1,
                7,
                "Type 'string' is not assignable to type 'number'.",
            ),
            row(Level::Warning, 3, 2, "unused"),
        ],
        ..Args::ready()
    });
    assert!(!page.says("No errors"));
    assert!(page.says("1 error, 1 warning"));
    assert!(page.says("Line 1:7") && page.says("Line 3:2"));
    assert!(page.says("●") && page.says("▲"));
    assert!(page.says("Type 'string' is not assignable to type 'number'."));
    assert!(page.names("Error on line 1: Type 'string' is not assignable to type 'number'."));
    assert!(page.names("Warning on line 3: unused"));
}

/// Two markers that say the same at the same place are two rows.
#[test]
fn equal_diagnostics_are_both_listed() {
    let same = row(Level::Error, 2, 2, "same");
    let page = render(Args {
        diagnostics: vec![same.clone(), same],
        ..Args::ready()
    });
    assert!(page.says("2 errors"));
    assert_eq!(
        page.attrs("aria-label")
            .iter()
            .filter(|label| **label == "Error on line 2: same")
            .count(),
        2
    );
}

/// A bridge that did not load is said in the status slot as an alert, and the
/// region says neither `No errors` nor a list: nothing was checked.
#[test]
fn an_editor_that_did_not_load_is_the_error_and_nothing_was_checked() {
    let page = render(Args {
        fault: Some("the editor did not load".to_owned()),
        ..Args::ready()
    });
    assert!(page.says("the editor did not load"));
    assert!(page.attrs("role").contains(&"alert"));
    assert!(!page.says("No errors"));
}

/// A fault takes `No errors` away, not what was reported: `main` keeps listing
/// the diagnostics when an emit fails.
#[test]
fn a_fault_leaves_the_diagnostics_already_reported() {
    let page = render(Args {
        diagnostics: vec![row(Level::Error, 1, 7, "wrong type")],
        fault: Some("the emit failed".to_owned()),
        ..Args::ready()
    });
    assert!(page.says("the emit failed"));
    assert!(page.says("1 error"));
    assert!(page.names("Error on line 1: wrong type"));
    assert!(!page.says("No errors"));
}

/// The output the copy button copies is not drawn by the page: the editor holds it.
#[test]
fn the_page_does_not_draw_the_output() {
    let page = render(Args {
        copy: "const x = 1;".to_owned(),
        ..Args::ready()
    });
    assert!(!page.says("const x = 1;"));
}

/// #863 item 3, as `main` fixed it in #1023: until the TypeScript editor is
/// made nothing has been checked, so the region does not say `No errors`.
#[test]
fn no_errors_is_not_said_while_the_editors_load() {
    let loading = render(Args {
        loading: true,
        ..Args::ready()
    });
    assert!(!loading.says("No errors"));
    assert_eq!(loading.attrs("role"), ["status"]);
    assert!(render(Args::ready()).says("No errors"));
}

/// While the editors load, a diagnostic already reported is not hidden.
#[test]
fn a_diagnostic_is_listed_even_while_the_editors_load() {
    let page = render(Args {
        diagnostics: vec![row(Level::Error, 1, 1, "wrong")],
        loading: true,
        ..Args::ready()
    });
    assert!(page.says("1 error"));
}

/// #863 item 2: the copy button takes what it is given and is off with nothing
/// to copy, which is how the page turns it off between an edit and its output.
#[test]
fn the_copy_button_is_off_with_nothing_to_copy() {
    let off = |copy: &str| {
        let page = render(Args {
            copy: copy.to_owned(),
            ..Args::ready()
        });
        page.attrs("disabled") == ["true"]
    };
    assert!(off(""));
    assert!(!off("const x = 1;"));
}
