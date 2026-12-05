//! What `main`'s `TextDiffChecker.tsx` and its specs expect of the Tool: the
//! words it says, what it keeps, and what it shows beside the diff.

use logic_diff::{MAX_BYTES, MAX_LINES, MAX_ROWS};
use ui::shells::comparator::Mark;

use super::*;

mod javascript;
mod notices;

/// No notices.
const NONE: [&str; 0] = [];

#[test]
fn the_entry_returns_the_comparator_shells_view() {
    assert!(TextDiffCheckerEntry(()).into_element().is_ok());
}

/// `main`'s `storageKey`, which the stored-value goldens are keyed by.
#[test]
fn the_texts_are_saved_where_main_saves_them() {
    assert_eq!(StorageKey::TEXT_DIFF.as_str(), "csr-dev-tools-text-diff");
}

#[test]
fn a_diff_has_rows_a_unified_diff_and_nothing_to_say() {
    let shown = diff("a\nb\n", "a\nc\n").unwrap();
    assert_eq!(shown.rows.len(), 2);
    assert_eq!(shown.rows[0].left.mark, Mark::Unchanged);
    assert_eq!(shown.rows[1].left.mark, Mark::Removed);
    assert_eq!(shown.rows[1].right.mark, Mark::Added);
    assert_eq!(
        shown.unified,
        "--- text\n+++ text\n@@ -1,2 +1,2 @@\n a\n-b\n+c\n"
    );
    assert_eq!(shown.notices, NONE);
}

#[test]
fn texts_too_large_are_an_input_error_in_main_s_words() {
    let bytes = "a".repeat(MAX_BYTES + 1);
    assert_eq!(
        diff(&bytes, "").unwrap_err(),
        "Unable to compute diff — the two texts together are over 8 MiB"
    );
    let lines = "\n".repeat(MAX_LINES + 1);
    assert_eq!(
        diff(&lines, "").unwrap_err(),
        "Unable to compute diff — the two texts together are over 250,000 lines"
    );
}

#[test]
fn the_limits_are_the_ones_the_messages_say() {
    assert_eq!(MAX_BYTES, 8 * 1024 * 1024);
    assert_eq!(MAX_LINES, 250_000);
    assert_eq!(MAX_ROWS, 3_000);
}

#[test]
fn numbers_are_grouped_in_thousands() {
    for (n, text) in [
        (0, "0"),
        (7, "7"),
        (999, "999"),
        (1_000, "1,000"),
        (3_000, "3,000"),
        (250_000, "250,000"),
        (1_234_567, "1,234,567"),
    ] {
        assert_eq!(thousands(n), text);
    }
}
