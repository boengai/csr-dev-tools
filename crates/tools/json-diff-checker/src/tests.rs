//! What `main`'s `JsonDiffChecker.tsx` and its specs expect of the Tool: the
//! words it says and what it keeps. Its answers for thousands of texts are
//! `javascript.rs`'s; what it does with texts too big or too deep is
//! `bounds.rs`'s.

use ui::shells::comparator::Mark;

use super::*;

mod bounds;
mod differences;
mod javascript;
mod react_cases;

#[test]
fn the_entry_returns_the_comparator_shells_view() {
    assert!(JsonDiffCheckerEntry(()).into_element().is_ok());
}

/// `main`'s `storageKey`, which the stored-value goldens are keyed by.
#[test]
fn the_texts_are_saved_where_main_saves_them() {
    assert_eq!(StorageKey::JSON_DIFF.as_str(), "csr-dev-tools-json-diff");
}

/// `main`'s `json-diff.spec.ts`: keys sort, so the order of keys is no
/// difference, and the indent is two spaces.
#[test]
fn documents_are_compared_by_what_they_say_not_by_how_they_are_written() {
    let shown = diff(r#"{"z":1,"a":2}"#, "{ \"a\" : 2,\n\"z\": 1 }").unwrap();
    assert!(
        shown
            .rows
            .iter()
            .all(|row| row.left.mark == Mark::Unchanged)
    );
    assert_eq!(
        shown
            .rows
            .iter()
            .map(|row| row.left.text.as_str())
            .collect::<Vec<_>>(),
        ["{", "  \"a\": 2,", "  \"z\": 1", "}"]
    );
    assert_eq!(shown.unified, "--- text\n+++ text\n");
}

#[test]
fn a_changed_value_is_a_changed_line_with_its_words_marked() {
    let shown = diff(r#"{"a":1}"#, r#"{"a":2}"#).unwrap();
    assert_eq!(shown.rows[1].left.mark, Mark::Removed);
    assert_eq!(shown.rows[1].right.mark, Mark::Added);
    assert!(shown.rows[1].left.spans.is_some());
    assert_eq!(
        shown.unified,
        "--- text\n+++ text\n@@ -1,3 +1,3 @@\n {\n-  \"a\": 1\n+  \"a\": 2\n }\n\\ No newline at end of file\n"
    );
}

/// `main`'s `getJsonDiffError`: Original is told first, and a blank text is
/// no error.
#[test]
fn the_first_text_that_is_not_json_is_the_input_error_naming_its_side() {
    assert_eq!(
        diff("{invalid}", "{").unwrap_err(),
        "Original JSON is invalid: key must be a string at line 1 column 2"
    );
    assert_eq!(
        diff("{}", "{").unwrap_err(),
        "Modified JSON is invalid: EOF while parsing an object at line 1 column 1"
    );
    assert_eq!(
        diff("", "{").unwrap_err(),
        "Modified JSON is invalid: EOF while parsing an object at line 1 column 1"
    );
}

#[test]
fn a_blank_text_is_compared_as_nothing() {
    let shown = diff("  ", "[1]").unwrap();
    assert!(shown.rows.iter().all(|row| row.right.mark == Mark::Added));
    assert!(shown.rows.iter().all(|row| row.left.mark == Mark::Empty));
    assert_eq!(shown.rows.len(), 3);
}

/// JavaScript's `trim` takes U+FEFF and leaves U+0085, and Rust's does the
/// opposite. `main` checks with Rust's and tests for blank with JavaScript's,
/// and so does the Tool: a text of U+0085 passes the check and fails to read,
/// in the reader's words with no side named.
#[test]
fn blank_is_what_main_reads_as_blank_which_is_two_trims() {
    assert_eq!(
        diff("\u{85}", "{}").unwrap_err(),
        "expected value at line 1 column 1"
    );
    assert_eq!(
        diff("\u{feff}", "{}").unwrap_err(),
        "Original JSON is invalid: expected value at line 1 column 1"
    );
}
