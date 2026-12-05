//! What a hostile text costs: the Tool refuses what it cannot read within
//! bounds, in the status slot, and never panics or fills the memory. `main`
//! reads any size, so these are not compared with it (the corpus holds the
//! shapes that are): they hold what the sizes would cost, which a corpus of a
//! few thousand small texts cannot.

use logic_diff::MAX_BYTES;

use super::diff;

const TOO_LARGE: &str = "Unable to compute JSON diff — the two texts together are over 8 MiB";
/// What a text nested too deep to sort for its length is refused with.
const TOO_MUCH_SORTING: &str =
    "Unable to compute JSON diff — its arrays are nested too deep to sort for texts this long";
/// The same, of the texts once they are written back with their indent.
const TOO_LARGE_FORMATTED: &str =
    "Unable to compute JSON diff once formatted — the two texts together are over 8 MiB";

#[test]
fn texts_over_the_bytes_the_comparison_takes_are_refused_unread() {
    // Not JSON: it is refused for its size, not read, so the reader says nothing.
    let text = "x".repeat(MAX_BYTES + 1);
    assert_eq!(diff(&text, "").unwrap_err(), TOO_LARGE);
    assert_eq!(diff("", &text).unwrap_err(), TOO_LARGE);
    let half = "x".repeat(MAX_BYTES / 2);
    assert_eq!(diff(&half, &(half.clone() + "xx")).unwrap_err(), TOO_LARGE);
}

#[test]
fn texts_at_the_bound_are_read() {
    let half = " ".repeat(MAX_BYTES / 2 - 1) + "1";
    let shown = diff(&half, &half).unwrap();
    assert!(shown.rows.iter().all(|row| row.left.number.is_some()));
    // One byte over the bound, and it is refused before it is read.
    assert_eq!(diff(&half, &(half.clone() + "  ")).unwrap_err(), TOO_LARGE);
}

/// 126 levels of object and a million items at the bottom: a document of
/// 2 MB that indents to some 260 MB. It is refused as it is written.
#[test]
fn a_document_that_indents_far_past_its_size_is_refused_not_written() {
    let levels = 126;
    let text = format!(
        "{}[{}1]{}",
        "{\"a\":".repeat(levels),
        "1,".repeat(1_000_000),
        "}".repeat(levels)
    );
    assert!(text.len() < MAX_BYTES);
    assert_eq!(diff(&text, "[]").unwrap_err(), TOO_LARGE_FORMATTED);
    assert_eq!(diff("[]", &text).unwrap_err(), TOO_LARGE_FORMATTED);
}

/// A text of 1 MB in 127 arrays: each level writes it again to sort by, so
/// it is 127 MB of text to sort a document that fits both bounds. It is
/// refused, in the status slot and in a moment, not sorted on the page's thread.
#[test]
fn a_long_text_in_arrays_nested_deep_is_too_much_to_sort() {
    let levels = 127;
    let text = format!(
        "{}\"{}\"{}",
        "[".repeat(levels),
        "x".repeat(1_000_000),
        ",1]".repeat(levels)
    );
    assert!(text.len() < MAX_BYTES);
    assert_eq!(diff(&text, "[]").unwrap_err(), TOO_MUCH_SORTING);
    assert_eq!(diff("[]", &text).unwrap_err(), TOO_MUCH_SORTING);
    // The same text four levels down is sorted.
    let few = format!("[[[[\"{}\",1],1],1],1]", "x".repeat(1_000_000));
    assert!(diff(&few, &few).is_ok());
}

#[test]
fn nesting_past_the_readers_limit_is_the_readers_error_at_any_depth() {
    for levels in [129, 10_000, 1_000_000] {
        let text = "[".repeat(levels);
        let error = diff(&text, "[]").unwrap_err();
        assert!(
            error.starts_with(
                "Original JSON is invalid: recursion limit exceeded at line 1 column 128"
            ),
            "{error}"
        );
    }
    let deepest = format!("{}1{}", "[".repeat(127), "]".repeat(127));
    assert!(diff(&deepest, &deepest).is_ok());
}

/// A key written four million times is one key: the reader keeps the last.
#[test]
fn a_key_repeated_a_million_times_is_one_key() {
    let text = format!("{{{}\"z\":0}}", "\"a\":1,".repeat(700_000));
    let shown = diff(&text, "{\"a\":1,\"z\":0}").unwrap();
    assert!(
        shown
            .rows
            .iter()
            .all(|row| row.left.mark == ui::shells::comparator::Mark::Unchanged)
    );
}

/// Arrays nested a hundred deep, a few items each: the text of each item is
/// written once per level, not once per comparison.
#[test]
fn arrays_nested_deep_with_siblings_are_sorted_in_a_moment() {
    let mut text = "1".to_owned();
    for _ in 0..100 {
        text = format!("[{text},[{}],[3],[2]]", "1,".repeat(300) + "1");
    }
    assert!(diff(&text, &text).is_ok());
}

/// Four hundred thousand lines of keys: the comparison's own bound on lines.
#[test]
fn a_document_of_more_lines_than_the_comparison_takes_is_refused() {
    let text = format!("[{}0]", "0,".repeat(300_000));
    assert_eq!(
        diff(&text, "[]").unwrap_err(),
        "Unable to compute JSON diff once formatted — the two texts together are over 250,000 lines"
    );
}
