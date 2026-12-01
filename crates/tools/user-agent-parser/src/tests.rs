//! The rows `main`'s `UserAgentParser.tsx` builds from `parseUserAgent`.

use super::*;

fn rows(source: &str) -> Vec<(String, String, bool)> {
    parsed(source)
        .into_iter()
        .map(|field| (field.label, field.value, field.copy))
        .collect()
}

fn row(label: &str, value: &str, copy: bool) -> (String, String, bool) {
    (label.to_owned(), value.to_owned(), copy)
}

#[test]
fn a_row_per_part_in_the_order_main_lists_them() {
    assert_eq!(
        rows(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
        ),
        [
            row("Browser", "Chrome 120.0.0.0", true),
            row("OS", "Windows 10/11", true),
            row("Device", "Desktop", true),
            row("Engine", "Blink 537.36", true),
        ]
    );
}

/// A part with no version is its name alone, and one with neither name nor
/// version is `Unknown`, which is a name.
#[test]
fn a_part_without_a_version_is_its_name_alone() {
    assert_eq!(
        rows("Mozilla/5.0 (X11; Linux x86_64)"),
        [
            row("Browser", "Unknown", true),
            row("OS", "Linux", true),
            row("Device", "Desktop", true),
            row("Engine", "Unknown", true),
        ]
    );
}

/// Every part of a text the parser knows nothing of is `Unknown`, and still has
/// something to copy, so no row reads as `—`.
#[test]
fn a_text_the_parser_knows_nothing_of_is_unknown_throughout() {
    assert_eq!(
        rows("nothing"),
        [
            row("Browser", "Unknown", true),
            row("OS", "Unknown", true),
            row("Device", "Desktop", true),
            row("Engine", "Unknown", true),
        ]
    );
}

#[test]
fn a_version_follows_its_name_after_one_space() {
    let part = Named {
        name: "Chrome",
        version: "1.2".to_owned(),
    };
    assert_eq!(named(&part), "Chrome 1.2");
}

#[test]
fn the_button_gives_nothing_where_there_is_no_browser() {
    assert_eq!(browser_user_agent(), None);
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(UserAgentParserEntry(()).into_element().is_ok());
}
