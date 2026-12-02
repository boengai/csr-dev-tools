//! Unix Timestamp's spec: `main`'s `isValidTimestamp` cases
//! (`src/utils/validation.spec.ts`) and what `TimeUnixTimestamp.tsx` builds.

mod javascript;
mod zone;

use self::zone::{Fixed, Nothing};
use super::*;

/// 2023-11-14 22:13:20 UTC.
const NOW: i64 = 1_700_000_000_000;

/// Kolkata: five and a half hours ahead of UTC.
const KOLKATA: Fixed = Fixed {
    offset_minutes: 330,
    now: NOW,
};

/// Honolulu: ten hours behind.
const HONOLULU: Fixed = Fixed {
    offset_minutes: -600,
    now: NOW,
};

const UTC: Fixed = Fixed {
    offset_minutes: 0,
    now: NOW,
};

fn valid(text: &str) -> bool {
    Timestamp::parse(text).is_some()
}

#[test]
fn digits_up_to_the_largest_are_a_timestamp() {
    assert!(valid("0"));
    assert!(valid("1700000000"));
    assert!(valid("1700000000000"));
    assert!(valid("4398046511103"));
    assert!(valid("0001700000000"));
}

#[test]
fn above_the_largest_is_not_one() {
    assert!(!valid("4398046511104"));
    assert!(!valid("18446744073709551615"));
    assert!(!valid("18446744073709551616"));
    assert!(!valid(&"9".repeat(400)));
}

#[test]
fn anything_but_digits_is_not_one() {
    for text in [
        "",
        "NaN",
        "-1",
        "abc",
        "1700000000.5",
        "Infinity",
        "   ",
        "0xFF",
        "1e10",
        "0o17",
        "0b1010",
        "  42  ",
        "+5",
        "4 2",
        "٣",
        "１２３",
    ] {
        assert!(!valid(text), "{text:?}");
    }
}

#[test]
fn above_a_hundred_billion_is_milliseconds() {
    let seconds = Timestamp::parse("100000000000").unwrap();
    assert!(!seconds.is_milliseconds());
    assert_eq!(seconds.ms(), 100_000_000_000_000);
    let milliseconds = Timestamp::parse("100000000001").unwrap();
    assert!(milliseconds.is_milliseconds());
    assert_eq!(milliseconds.ms(), 100_000_000_001);
}

#[test]
fn seconds_are_whole() {
    assert_eq!(
        Timestamp::parse("1700000045999").unwrap().seconds(),
        1_700_000_045
    );
    assert_eq!(
        Timestamp::parse("1700000045").unwrap().seconds(),
        1_700_000_045
    );
    assert_eq!(Timestamp::parse("0").unwrap().seconds(), 0);
    assert_eq!(Timestamp::parse("999").unwrap().seconds(), 999);
}

#[test]
fn gmt_is_what_to_utc_string_says() {
    let gmt = |text: &str| Timestamp::parse(text).unwrap().gmt();
    assert_eq!(gmt("0"), "Thu, 01 Jan 1970 00:00:00 GMT");
    assert_eq!(gmt("1700000000"), "Tue, 14 Nov 2023 22:13:20 GMT");
    assert_eq!(gmt("951782400"), "Tue, 29 Feb 2000 00:00:00 GMT");
    assert_eq!(gmt("1700000045999"), "Tue, 14 Nov 2023 22:14:05 GMT");
    assert_eq!(gmt("100000000000"), "Wed, 16 Nov 5138 09:46:40 GMT");
    assert_eq!(gmt("99999999999"), "Wed, 16 Nov 5138 09:46:39 GMT");
    assert_eq!(gmt("4398046511103"), "Wed, 15 May 2109 07:35:11 GMT");
}

#[test]
fn the_rows_are_the_unit_the_seconds_gmt_and_local() {
    let rows = dates("1700000000", &UTC).unwrap();
    let rows: Vec<_> = rows
        .iter()
        .map(|row| (row.label, row.value.as_str(), row.copy))
        .collect();
    assert_eq!(
        rows,
        [
            ("Format", "Seconds", false),
            ("Unix Timestamp (seconds)", "1700000000", true),
            ("GMT", "Tue, 14 Nov 2023 22:13:20 GMT", true),
            ("Local", "local:1700000000000", true),
        ]
    );
    assert_eq!(
        dates("1700000000000", &UTC).unwrap()[0].value,
        "Milliseconds"
    );
}

#[test]
fn a_source_that_is_not_a_timestamp_has_no_rows() {
    assert_eq!(dates("abc", &UTC), Err(INVALID));
    assert_eq!(dates("", &UTC), Err(INVALID));
}

#[test]
fn where_the_zone_says_nothing_the_local_row_is_left_out() {
    let rows = dates("1700000000", &Nothing).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.last().map(|row| row.label), Some("GMT"));
}

#[test]
fn the_fields_show_the_local_date_and_time() {
    assert_eq!(date_shown("1700000000", &UTC), "2023-11-14");
    assert_eq!(time_shown("1700000000", &UTC), "22:13");
    // Five and a half hours on is the next day.
    assert_eq!(date_shown("1700000000", &KOLKATA), "2023-11-15");
    assert_eq!(time_shown("1700000000", &KOLKATA), "03:43");
    assert_eq!(date_shown("1700000000000", &HONOLULU), "2023-11-14");
    assert_eq!(time_shown("1700000000000", &HONOLULU), "12:13");
    assert_eq!(time_shown("0", &UTC), "00:00");
    assert_eq!(date_shown("0", &UTC), "1970-01-01");
}

#[test]
fn a_source_that_is_not_a_timestamp_shows_nothing() {
    assert_eq!(date_shown("abc", &UTC), "");
    assert_eq!(time_shown("abc", &UTC), "");
    assert_eq!(date_shown("", &UTC), "");
    assert_eq!(date_shown("1700000000", &Nothing), "");
}

#[test]
fn a_picked_date_keeps_the_time_and_the_seconds() {
    // 22:13:45 on the 14th, and the 20th at the same time.
    assert_eq!(
        pick_date("1700000025", "2023-11-20", &UTC).as_deref(),
        Some("1700518425")
    );
    assert_eq!(
        pick_date("1700000025", "2023-11-14", &UTC).as_deref(),
        Some("1700000025")
    );
}

#[test]
fn a_picked_time_keeps_the_date_and_the_seconds() {
    assert_eq!(
        pick_time("1700000025", "23:59", &UTC).as_deref(),
        Some("1700006385")
    );
    assert_eq!(
        pick_time("1700000025", "22:13", &UTC).as_deref(),
        Some("1700000025")
    );
}

#[test]
fn a_pick_in_milliseconds_stays_in_milliseconds() {
    assert_eq!(
        pick_time("1700000025999", "23:59", &UTC).as_deref(),
        Some("1700006385000")
    );
    assert_eq!(
        pick_date("1700000025999", "2023-11-20", &UTC).as_deref(),
        Some("1700518425000")
    );
}

/// The date is the zone's, so a time picked in Kolkata is five and a half
/// hours before the same one in UTC.
#[test]
fn a_pick_is_in_the_zones_own_time() {
    assert_eq!(
        pick_time("1700000000", "00:00", &KOLKATA).as_deref(),
        Some("1699986620")
    );
    assert_eq!(
        pick_time("1700000000", "00:00", &HONOLULU).as_deref(),
        Some("1699956020")
    );
    assert_eq!(
        pick_date("0", "1970-01-02", &KOLKATA).as_deref(),
        Some("86400")
    );
}

#[test]
fn a_date_with_no_timestamp_is_midnight_in_seconds() {
    assert_eq!(
        pick_date("", "2023-11-14", &UTC).as_deref(),
        Some("1699920000")
    );
    assert_eq!(
        pick_date("abc", "2023-11-14", &UTC).as_deref(),
        Some("1699920000")
    );
}

#[test]
fn a_time_with_no_timestamp_is_on_today() {
    assert_eq!(pick_time("", "12:34", &UTC).as_deref(), Some("1699965240"));
    // Today is the zone's: it is already the 15th in Kolkata.
    assert_eq!(
        pick_time("abc", "12:34", &KOLKATA).as_deref(),
        Some("1700031840")
    );
}

/// A date past what `Date` holds is no moment, and nothing is written.
#[test]
fn a_moment_the_zone_does_not_have_writes_nothing() {
    assert_eq!(pick_date("", "275760-09-14", &UTC), None);
    assert_eq!(
        pick_date("", "275760-09-13", &UTC).as_deref(),
        Some("8640000000000")
    );
}

#[test]
fn a_moment_before_1970_is_a_negative_timestamp() {
    assert_eq!(pick_date("", "1969-12-31", &UTC).as_deref(), Some("-86400"));
    assert_eq!(
        pick_date("", "1969-12-31", &KOLKATA).as_deref(),
        Some("-106200")
    );
}

#[test]
fn a_part_that_is_not_a_number_is_no_moment() {
    assert_eq!(pick_date("", "2023-xx-01", &UTC), None);
    assert_eq!(pick_date("", "", &UTC), None);
    assert_eq!(pick_time("1700000000", "ab:cd", &UTC), None);
    assert_eq!(pick_time("1700000000", "", &UTC), None);
}

/// What `main` reads for a part a field never leaves out: a date of the year
/// alone is its first of January, and a time of the hour alone is on the hour.
#[test]
fn a_part_that_is_missing_has_its_default() {
    assert_eq!(pick_date("", "2023", &UTC).as_deref(), Some("1672531200"));
    assert_eq!(
        pick_time("1700000000", "7", &UTC).as_deref(),
        Some("1699945220")
    );
}

#[test]
fn nothing_is_written_where_there_is_no_zone() {
    assert_eq!(pick_date("1700000000", "2023-11-20", &Nothing), None);
    assert_eq!(pick_time("", "12:34", &Nothing), None);
    assert_eq!(now_seconds(&Nothing), None);
}

#[test]
fn now_is_whole_seconds_of_the_clock() {
    let zone = Fixed {
        offset_minutes: 0,
        now: 1_700_000_000_999,
    };
    assert_eq!(now_seconds(&zone).as_deref(), Some("1700000000"));
}
