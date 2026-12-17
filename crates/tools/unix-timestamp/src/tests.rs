//! The rows `main`'s `TimeUnixTimestamp.tsx` builds, and the Tool's host
//! answers. The logic's own tests hold the conversions.

use super::*;

/// A zone that reads every moment as 2000-01-02 03:04:05, and a local time as
/// its day in seconds, so that what the Tool hands the logic can be read back.
struct Stub;

impl Zone for Stub {
    fn local(&self, _: i64) -> Option<Local> {
        Some(Local {
            year: 2000,
            month: 1,
            day: 2,
            hour: 3,
            minute: 4,
            second: 5,
        })
    }

    fn to_ms(&self, local: Local) -> Option<i64> {
        Some(i64::from(local.day) * 1_000)
    }

    fn now(&self) -> Option<i64> {
        Some(9_000)
    }

    fn local_string(&self, ms: i64) -> Option<String> {
        Some(format!("local {ms}"))
    }
}

fn rows(source: &str) -> Vec<Field> {
    dates(source, &Stub).unwrap_or_else(|error| panic!("{source:?}: {error}"))
}

/// `main` reads the unit, in seconds or milliseconds, and shows only that row
/// without a Copy: it is a thing to read, not to paste.
#[test]
fn the_rows_are_main_s_four_with_no_copy_on_the_unit() {
    assert_eq!(
        rows("1700000000"),
        [
            Field::new("Format", "Seconds").without_copy(),
            Field::new("Unix Timestamp (seconds)", "1700000000"),
            Field::new("GMT", "Tue, 14 Nov 2023 22:13:20 GMT"),
            Field::new("Local", "local 1700000000000"),
        ]
    );
}

#[test]
fn milliseconds_are_named_and_shown_as_seconds() {
    let rows = rows("1700000000123");
    assert_eq!(rows[0], Field::new("Format", "Milliseconds").without_copy());
    assert_eq!(
        rows[1],
        Field::new("Unix Timestamp (seconds)", "1700000000")
    );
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

/// The fields read the source as `main` does, trimmed, and hand the logic a
/// source it can read.
#[test]
fn the_fields_trim_the_source_and_use_the_zone() {
    assert_eq!(date_shown(" 5\n", &Stub), "2000-01-02");
    assert_eq!(time_shown("\u{a0}5", &Stub), "03:04");
    assert_eq!(date_shown("abc", &Stub), "");
    assert_eq!(pick_date(" 5 ", "2024-03-07", &Stub).as_deref(), Some("7"));
    assert_eq!(pick_time(" 5 ", "12:34", &Stub).as_deref(), Some("2"));
    // With no timestamp a time is picked on today's date, which is the clock's.
    assert_eq!(pick_time("abc", "12:34", &Stub).as_deref(), Some("2"));
}

#[test]
fn the_view_builds() {
    let _ = UnixTimestampEntry(());
}
