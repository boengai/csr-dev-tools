// A date and time read in a zone, and the cases where a zone has no clock.

use super::*;

fn read(date: &str, time: &str, zone: &str) -> Result<Option<i64>, String> {
    parse_date_time(date, time, zone, &Fake)
}

// `parseDateTimeInput` › "parses valid date and time in UTC".
#[test]
fn a_date_and_time_in_utc() {
    let ms = read("2024-01-15", "12:00", "UTC").unwrap().unwrap();
    assert_eq!(utc_fields(ms), (2024, 1, 15, 12, 0));
}

// › "parses valid date and time in a non-UTC timezone": 12:00 EST is 17:00 UTC.
#[test]
fn a_date_and_time_in_new_york() {
    let ms = read("2024-01-15", "12:00", "America/New_York")
        .unwrap()
        .unwrap();
    assert_eq!(utc_fields(ms).3, 17);
}

// › "returns null for empty date" and "…empty time".
#[test]
fn an_empty_date_or_time_is_none() {
    assert_eq!(read("", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15", "", "UTC"), Ok(None));
}

// › "returns null for malformed date".
#[test]
fn a_malformed_date_is_none() {
    assert_eq!(read("not-a-date", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15-09", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15", "noon", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15", "12", "UTC"), Ok(None));
}

// › "returns null for invalid month" and "…invalid hour".
#[test]
fn a_month_a_day_an_hour_or_a_minute_out_of_range_is_none() {
    assert_eq!(read("2024-13-01", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-00-01", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-32", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-00", "12:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15", "25:00", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15", "12:60", "UTC"), Ok(None));
    assert!(read("2024-12-31", "23:59", "UTC").unwrap().is_some());
    assert!(read("2024-01-01", "00:00", "UTC").unwrap().is_some());
}

// › "handles timezone with fractional offset (Asia/Kolkata = UTC+5:30)":
// 12:00 IST is 06:30 UTC.
#[test]
fn a_zone_with_a_half_hour_offset() {
    let ms = read("2024-01-15", "12:00", "Asia/Kolkata")
        .unwrap()
        .unwrap();
    assert_eq!(utc_fields(ms), (2024, 1, 15, 6, 30));
}

#[test]
fn a_zone_the_browser_does_not_know_is_an_error_once_the_text_is_read() {
    assert_eq!(
        read("2024-01-15", "12:00", "Mars/Olympus"),
        Err("Invalid time zone specified: Mars/Olympus".to_owned())
    );
    assert_eq!(read("nope", "12:00", "Mars/Olympus"), Ok(None));
}

// `Date.UTC` reads a year from 0 to 99 as 1900 to 1999, and a 31st of a
// month of 30 days as the 1st of the next.
#[test]
fn date_utc_is_followed_where_it_is_odd() {
    let ms = read("0050-01-15", "12:00", "UTC").unwrap().unwrap();
    assert_eq!(utc_fields(ms), (1950, 1, 15, 12, 0));
    let ms = read("2023-04-31", "12:00", "UTC").unwrap().unwrap();
    assert_eq!(utc_fields(ms), (2023, 5, 1, 12, 0));
    let leap = read("2023-02-29", "00:00", "UTC").unwrap().unwrap();
    assert_eq!(utc_fields(leap), (2023, 3, 1, 0, 0));
}

// The offset is the one at the moment the clock names, not at the clock
// taken as UTC: 03:30 in New York on the day its clocks went forward is
// 07:30 UTC (it is 04:30 there by `main`'s reading, an hour off).
#[test]
fn the_hours_after_a_change_use_the_new_offset() {
    let at = |date, time| read(date, time, "America/New_York").unwrap().unwrap();
    assert_eq!(utc_fields(at("2024-03-10", "03:30")), (2024, 3, 10, 7, 30));
    assert_eq!(utc_fields(at("2024-03-10", "06:30")), (2024, 3, 10, 10, 30));
    // And back: 03:30 is standard time again, 08:30 UTC.
    assert_eq!(utc_fields(at("2024-11-03", "03:30")), (2024, 11, 3, 8, 30));
    assert_eq!(utc_fields(at("2024-11-03", "00:30")), (2024, 11, 3, 4, 30));
}

// A clock that happens twice is the first of them (01:30 EDT, 05:30 UTC),
// and one that does not happen is read with the offset from before the
// change, so 02:30 is 03:30 EDT, 07:30 UTC.
#[test]
fn a_repeated_clock_is_the_first_and_a_skipped_one_goes_forward() {
    let at = |date, time| read(date, time, "America/New_York").unwrap().unwrap();
    assert_eq!(utc_fields(at("2024-11-03", "01:30")), (2024, 11, 3, 5, 30));
    assert_eq!(utc_fields(at("2024-03-10", "02:30")), (2024, 3, 10, 7, 30));
    assert_eq!(utc_fields(at("2024-03-10", "01:59")), (2024, 3, 10, 6, 59));
}

// London's clocks went back at 01:00 UTC on 2024-10-27: 01:30 happened at
// 00:30 UTC (summer time) and again at 01:30 UTC, and the first is taken.
// The offsets a day before and after are not the one that matters.
#[test]
fn a_repeated_clock_is_the_first_whichever_offset_the_clock_as_utc_has() {
    let at = |date, time| read(date, time, "Europe/London").unwrap().unwrap();
    assert_eq!(utc_fields(at("2024-10-27", "01:30")), (2024, 10, 27, 0, 30));
    assert_eq!(
        utc_fields(at("2024-10-27", "00:30")),
        (2024, 10, 26, 23, 30)
    );
    assert_eq!(utc_fields(at("2024-10-27", "02:30")), (2024, 10, 27, 2, 30));
    assert_eq!(utc_fields(at("2024-03-31", "00:30")), (2024, 3, 31, 0, 30));
    assert_eq!(utc_fields(at("2024-03-31", "01:30")), (2024, 3, 31, 1, 30));
    assert_eq!(utc_fields(at("2024-03-31", "02:30")), (2024, 3, 31, 1, 30));
}

// The seconds are read, as the output shows them.
#[test]
fn the_seconds_are_part_of_the_moment() {
    let ms = read("2024-01-15", "12:00:45", "UTC").unwrap().unwrap();
    assert_eq!(
        ms - read("2024-01-15", "12:00", "UTC").unwrap().unwrap(),
        45_000
    );
    assert_eq!(read("2024-01-15", "12:00:60", "UTC"), Ok(None));
    assert_eq!(read("2024-01-15", "12:00:ab", "UTC"), Ok(None));
    assert!(read("2024-01-15", "12:00:", "UTC").unwrap().is_some());
}

// A part that is empty is 0, as `Number("")` is.
#[test]
fn an_empty_part_reads_as_zero() {
    let ms = read("2024-01-15", ":30", "UTC").unwrap().unwrap();
    assert_eq!(utc_fields(ms), (2024, 1, 15, 0, 30));
    assert_eq!(read("2024--5", "12:00", "UTC"), Ok(None));
}

// A zone that names a moment and has no clock for it, as the browser's is for a
// time before the year 1.
mod before_the_year_one {
    use super::*;
    use crate::{Name, Zones};

    struct NoClock;

    impl Zones for NoClock {
        fn time(&self, _: &str, _: i64) -> Option<Local> {
            None
        }

        fn name(&self, _: &str, _: i64) -> Option<Name> {
            Some(Name {
                abbreviation: "UTC".to_owned(),
                offset: "GMT".to_owned(),
            })
        }
    }

    const WHY: &str = "UTC has no clock before the year 1";

    #[test]
    fn a_conversion_says_so_and_not_that_the_zone_is_unknown() {
        assert_eq!(convert(0, "UTC", &NoClock), Err(WHY.to_owned()));
    }

    #[test]
    fn a_reading_says_so_too() {
        assert_eq!(
            parse_date_time("2024-01-15", "12:00", "UTC", &NoClock),
            Err(WHY.to_owned())
        );
    }

    // The year 100 is read as the year 100 in the zone too: its clock there, the
    // year 99, is not read as 1999.
    #[test]
    fn the_year_a_zone_reads_is_not_read_as_a_two_digit_year() {
        let ms = parse_date_time("0100-01-01", "00:00", "America/New_York", &Fake)
            .unwrap()
            .unwrap();
        assert_eq!(utc_fields(ms), (100, 1, 1, 5, 0));
    }
}
