//! The rows `main`'s `TextCaseConverter.tsx` builds from its eleven cases.

use super::*;

fn rows(source: &str) -> Vec<(String, String, bool)> {
    cases(source)
        .into_iter()
        .map(|field| (field.label, field.value, field.copy))
        .collect()
}

fn row(label: &str, value: &str) -> (String, String, bool) {
    (label.to_owned(), value.to_owned(), true)
}

#[test]
fn a_row_per_case_in_the_order_main_lists_them() {
    assert_eq!(
        rows("hello world test"),
        [
            row("camelCase", "helloWorldTest"),
            row("PascalCase", "HelloWorldTest"),
            row("snake_case", "hello_world_test"),
            row("kebab-case", "hello-world-test"),
            row("CONSTANT_CASE", "HELLO_WORLD_TEST"),
            row("Title Case", "Hello World Test"),
            row("Sentence case", "Hello world test"),
            row("UPPERCASE", "HELLO WORLD TEST"),
            row("lowercase", "hello world test"),
            row("dot.case", "hello.world.test"),
            row("path/case", "hello/world/test"),
        ]
    );
}

/// `main` passes the source as typed: `UPPERCASE` keeps the whitespace and the
/// line breaks around the words.
#[test]
fn the_source_reaches_the_cases_untrimmed() {
    let rows = rows(" _\nab ");
    assert_eq!(rows[0], row("camelCase", "ab"));
    assert_eq!(rows[7], row("UPPERCASE", " _\nAB "));
}

/// A source with no words still has its rows, each with its Copy button.
#[test]
fn a_source_of_separators_has_empty_rows_that_still_copy() {
    let rows = rows("_-_");
    assert_eq!(rows[0], row("camelCase", ""));
    assert_eq!(rows[7], row("UPPERCASE", "_-_"));
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(TextCaseConverterEntry(()).into_element().is_ok());
}
