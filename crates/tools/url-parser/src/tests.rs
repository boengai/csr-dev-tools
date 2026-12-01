//! The rows `main`'s `UrlParser.tsx` builds from `parseUrl`'s result.

use super::*;

fn rows(source: &str) -> Vec<(String, String, bool)> {
    url_parts(source)
        .unwrap_or_else(|error| panic!("{source:?}: {error}"))
        .into_iter()
        .map(|field| (field.label, field.value, field.copy))
        .collect()
}

fn row(label: &str, value: &str, copy: bool) -> (String, String, bool) {
    (label.to_owned(), value.to_owned(), copy)
}

#[test]
fn a_full_url_has_a_row_per_part_and_per_parameter() {
    assert_eq!(
        rows("https://example.com:8080/path?key=value&key=two#section"),
        [
            row("Protocol", "https:", true),
            row("Hostname", "example.com", true),
            row("Port", "8080", true),
            row("Path", "/path", true),
            row("Hash", "#section", true),
            row("Query String", "?key=value&key=two", true),
            row("Query: key", "value", true),
            row("Query: key", "two", true),
        ]
    );
}

#[test]
fn a_part_the_url_leaves_out_reads_as_missing_with_no_copy() {
    assert_eq!(
        rows("https://example.com"),
        [
            row("Protocol", "https:", true),
            row("Hostname", "example.com", true),
            row("Port", "default", false),
            row("Path", "/", true),
            row("Hash", "(none)", false),
            row("Query String", "(none)", false),
        ]
    );
}

/// `source.trim()` on `main`: U+FEFF goes too, which `str::trim` keeps.
#[test]
fn the_source_is_trimmed_as_javascript_trims_it() {
    assert_eq!(
        rows("\u{feff} https://example.com \n")[1],
        row("Hostname", "example.com", true)
    );
}

#[test]
fn an_invalid_url_is_the_message_the_status_slot_shows() {
    assert_eq!(
        url_parts("not a url"),
        Err("Invalid URL — enter a fully qualified URL (e.g., https://example.com)".to_owned())
    );
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(UrlParserEntry(()).into_element().is_ok());
}
