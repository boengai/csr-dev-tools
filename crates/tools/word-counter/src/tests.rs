//! The rows `main`'s `WordCounter.tsx` builds from `countTextStats`.

use super::*;

fn rows(source: &str) -> Vec<(String, String, bool)> {
    statistics(source)
        .into_iter()
        .map(|field| (field.label, field.value, field.copy))
        .collect()
}

fn row(label: &str, value: &str) -> (String, String, bool) {
    (label.to_owned(), value.to_owned(), false)
}

#[test]
fn a_row_per_count_in_the_order_main_lists_them_each_without_copy() {
    assert_eq!(
        rows("Hello world. This is a test.\n\nGreat!"),
        [
            row("Characters", "36"),
            row("Characters (no spaces)", "29"),
            row("Words", "7"),
            row("Sentences", "3"),
            row("Paragraphs", "2"),
            row("Lines", "3"),
            row("Reading Time", "< 1 min"),
            row("Speaking Time", "< 1 min"),
        ]
    );
}

/// `main` passes the source as typed, so the counts include its whitespace.
#[test]
fn the_source_reaches_the_counts_untrimmed() {
    let rows = rows("  a  ");
    assert_eq!(rows[0], row("Characters", "5"));
    assert_eq!(rows[1], row("Characters (no spaces)", "1"));
    assert_eq!(rows[2], row("Words", "1"));
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(WordCounterEntry(()).into_element().is_ok());
}
