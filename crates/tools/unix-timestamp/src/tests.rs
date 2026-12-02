//! The rows `main`'s `TimeUnixTimestamp.tsx` builds, and the Tool's host
//! answers. The logic's own tests hold the conversions.

use super::*;

/// A zone whose reading of a moment is its time value.
struct Stub;

impl Zone for Stub {
    fn local(&self, _: i64) -> Option<Local> {
        None
    }

    fn to_ms(&self, _: Local) -> Option<i64> {
        None
    }

    fn now(&self) -> Option<i64> {
        None
    }

    fn local_string(&self, ms: i64) -> Option<String> {
        Some(format!("local {ms}"))
    }
}

fn rows(source: &str) -> Vec<(String, String, bool)> {
    dates(source, &Stub)
        .unwrap_or_else(|error| panic!("{source:?}: {error}"))
        .into_iter()
        .map(|field| (field.label, field.value, field.copy))
        .collect()
}

fn row(label: &str, value: &str, copy: bool) -> (String, String, bool) {
    (label.to_owned(), value.to_owned(), copy)
}

/// `main` reads the unit, in seconds or milliseconds, and shows only that row
/// without a Copy: it is a thing to read, not to paste.
#[test]
fn the_rows_are_main_s_four_with_no_copy_on_the_unit() {
    assert_eq!(
        rows("1700000000"),
        [
            row("Format", "Seconds", false),
            row("Unix Timestamp (seconds)", "1700000000", true),
            row("GMT", "Tue, 14 Nov 2023 22:13:20 GMT", true),
            row("Local", "local 1700000000000", true),
        ]
    );
}

#[test]
fn milliseconds_are_named_and_shown_as_seconds() {
    let rows = rows("1700000000123");
    assert_eq!(rows[0], row("Format", "Milliseconds", false));
    assert_eq!(rows[1], row("Unix Timestamp (seconds)", "1700000000", true));
}

/// `main` trims the source before it reads it.
#[test]
fn the_source_is_trimmed_as_main_trims_it() {
    assert_eq!(rows(" \u{a0}1700000000\u{feff}\n"), rows("1700000000"));
}

#[test]
fn a_source_that_is_not_a_timestamp_says_so_in_main_s_words() {
    assert_eq!(
        dates("not a number", &Stub),
        Err("Enter a valid Unix timestamp in seconds or milliseconds (e.g. 1700000000)".to_owned())
    );
}

/// The host has no browser, so no zone: the dates it can give are still
/// given, and the fields and Now have nothing to say.
#[test]
fn the_host_has_no_zone_so_the_local_row_is_left_out() {
    let rows = dates("1700000000", &Browser).unwrap();
    let labels: Vec<_> = rows.iter().map(|field| field.label.as_str()).collect();
    assert_eq!(labels, ["Format", "Unix Timestamp (seconds)", "GMT"]);
}

#[test]
fn the_host_has_no_clock_so_now_leaves_the_source() {
    assert_eq!(now(), None);
}

#[test]
fn the_host_has_no_zone_so_the_fields_show_nothing_and_write_nothing() {
    assert_eq!(Browser.local(0), None);
    assert_eq!(
        Browser.to_ms(Local {
            year: 2023,
            month: 11,
            day: 14,
            hour: 22,
            minute: 13,
            second: 20,
        }),
        None
    );
    assert_eq!(Browser.now(), None);
    assert_eq!(Browser.local_string(0), None);
}

#[test]
fn the_view_builds() {
    let _ = UnixTimestampEntry(());
}
