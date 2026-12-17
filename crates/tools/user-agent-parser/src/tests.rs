//! The rows `main`'s `UserAgentParser.tsx` builds from `parseUserAgent`.

use super::*;

#[test]
fn a_row_per_part_in_the_order_main_lists_them() {
    assert_eq!(
        parsed(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
        ),
        [
            Field::new("Browser", "Chrome 120.0.0.0"),
            Field::new("OS", "Windows 10/11"),
            Field::new("Device", "Desktop"),
            Field::new("Engine", "Blink 537.36"),
        ]
    );
}

/// A part with no version is its name alone.
#[test]
fn a_part_without_a_version_is_its_name_alone() {
    assert_eq!(
        parsed("Mozilla/5.0 (X11; Linux x86_64)"),
        [
            Field::new("Browser", "Unknown"),
            Field::new("OS", "Linux"),
            Field::new("Device", "Desktop"),
            Field::new("Engine", "Unknown"),
        ]
    );
}

/// The parser names every part, `Unknown` at the least, so every row has text
/// to show and to copy: none reads as `—`.
#[test]
fn a_text_the_parser_knows_nothing_of_is_unknown_throughout() {
    assert_eq!(
        parsed("nothing"),
        [
            Field::new("Browser", "Unknown"),
            Field::new("OS", "Unknown"),
            Field::new("Device", "Desktop"),
            Field::new("Engine", "Unknown"),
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
