// The hour clocks go back, which a zone's clock reads twice: Now writes the
// pass it was pressed in, and the source reads the offset that names a pass.

use super::*;
use crate::{now_text, parse_date_time_at};

// 2024-11-03 06:00 UTC: New York's clocks go back from 02:00 EDT to 01:00 EST.
const BACK: i64 = 1_730_613_600_000;
const MINUTE: i64 = 60_000;
const HOUR: i64 = 3_600_000;
// 2024-10-27 01:00 UTC: London's clocks go back from 02:00 BST to 01:00 GMT.
const LONDON_BACK: i64 = 1_729_990_800_000;

fn now(ms: i64, zone: &str) -> Option<String> {
    now_text(ms, zone, &Fake)
}

fn rows(source: &str) -> Result<Vec<String>, String> {
    compute(source, "America/New_York", &["UTC"], &Fake)
        .map(|rows| rows.into_iter().map(|row| row.value).collect())
}

fn utc(source: &str) -> String {
    rows(source).unwrap().remove(0)
}

#[test]
fn now_in_the_first_pass_is_the_clock_alone() {
    assert_eq!(
        now(BACK - 30 * MINUTE, "America/New_York").as_deref(),
        Some("2024-11-03 01:30")
    );
    assert_eq!(
        now(BACK - 1, "America/New_York").as_deref(),
        Some("2024-11-03 01:59")
    );
}

#[test]
fn now_in_the_second_pass_ends_with_its_offset() {
    let second = |ms| now(ms, "America/New_York");
    assert_eq!(
        second(BACK + 30 * MINUTE).as_deref(),
        Some("2024-11-03 01:30 -05:00")
    );
    assert_eq!(second(BACK).as_deref(), Some("2024-11-03 01:00 -05:00"));
    assert_eq!(
        second(BACK + HOUR - 1).as_deref(),
        Some("2024-11-03 01:59 -05:00")
    );
    // The seconds are not in the text, and do not change the pass.
    assert_eq!(
        second(BACK + 30 * MINUTE + 45_000).as_deref(),
        Some("2024-11-03 01:30 -05:00")
    );
}

#[test]
fn now_after_the_repeated_hour_is_the_clock_alone() {
    assert_eq!(
        now(BACK + HOUR, "America/New_York").as_deref(),
        Some("2024-11-03 02:00")
    );
    assert_eq!(
        now(BACK + 90 * MINUTE, "America/New_York").as_deref(),
        Some("2024-11-03 02:30")
    );
}

#[test]
fn now_in_a_zone_with_no_repeated_clock_is_the_clock_alone() {
    assert_eq!(
        now(BACK + 30 * MINUTE, "UTC").as_deref(),
        Some("2024-11-03 06:30")
    );
    assert_eq!(
        now(BACK + 30 * MINUTE, "Asia/Tokyo").as_deref(),
        Some("2024-11-03 15:30")
    );
}

#[test]
fn now_in_london_names_a_zero_offset() {
    assert_eq!(
        now(LONDON_BACK + 30 * MINUTE, "Europe/London").as_deref(),
        Some("2024-10-27 01:30 +00:00")
    );
    assert_eq!(
        now(LONDON_BACK - 30 * MINUTE, "Europe/London").as_deref(),
        Some("2024-10-27 01:30")
    );
}

#[test]
fn now_in_a_year_the_source_has_no_form_for_is_the_clock_alone() {
    assert_eq!(
        now(-34_000_000_000_000, "UTC").as_deref(),
        Some("892-07-31 11:33")
    );
}

#[test]
fn now_in_a_zone_the_browser_does_not_know_is_nothing() {
    assert_eq!(now(BACK, "Mars/Olympus"), None);
}

#[test]
fn the_source_now_writes_is_read_as_the_pass_it_was_pressed_in() {
    let first = now(BACK - 30 * MINUTE, "America/New_York").unwrap();
    let second = now(BACK + 30 * MINUTE, "America/New_York").unwrap();
    assert_eq!(utc(&first), "2024-11-03 05:30:00 UTC");
    assert_eq!(utc(&second), "2024-11-03 06:30:00 UTC");
}

#[test]
fn a_clock_typed_with_no_offset_is_still_the_first_pass() {
    assert_eq!(utc("2024-11-03 01:30"), "2024-11-03 05:30:00 UTC");
    assert_eq!(utc("2024-11-03T01:30"), "2024-11-03 05:30:00 UTC");
}

#[test]
fn an_offset_names_the_pass() {
    assert_eq!(utc("2024-11-03 01:30 -04:00"), "2024-11-03 05:30:00 UTC");
    assert_eq!(utc("2024-11-03 01:30 -05:00"), "2024-11-03 06:30:00 UTC");
    assert_eq!(utc("2024-11-03 01:30-05:00"), "2024-11-03 06:30:00 UTC");
    assert_eq!(utc("2024-11-03T01:30-05:00"), "2024-11-03 06:30:00 UTC");
    assert_eq!(utc("2024-11-03 01:30  -05:00"), "2024-11-03 06:30:00 UTC");
    assert_eq!(utc("2024-11-03 01:30:15 -05:00"), "2024-11-03 06:30:15 UTC");
}

#[test]
fn an_offset_on_a_clock_that_happens_once_is_the_clock() {
    assert_eq!(utc("2024-07-01 12:00 -04:00"), utc("2024-07-01 12:00"));
    assert_eq!(utc("2024-07-01 12:00 -04:00"), "2024-07-01 16:00:00 UTC");
    assert_eq!(utc("2024-01-15 12:00 -05:00"), "2024-01-15 17:00:00 UTC");
}

#[test]
fn an_offset_the_zone_never_has_at_that_clock_is_an_error() {
    let no = |source: &str| rows(source).unwrap_err();
    assert_eq!(
        no("2024-11-03 01:30 +09:00"),
        "America/New_York has no 2024-11-03 01:30 at +09:00"
    );
    assert_eq!(
        no("2024-11-03 01:30 -05:30"),
        "America/New_York has no 2024-11-03 01:30 at -05:30"
    );
    assert_eq!(
        no("2024-01-15 12:00 -04:00"),
        "America/New_York has no 2024-01-15 12:00 at -04:00"
    );
    assert_eq!(
        no("2024-01-15 12:00 +05:07"),
        "America/New_York has no 2024-01-15 12:00 at +05:07"
    );
    // The hour clocks go forward has no clock, with either offset.
    assert_eq!(
        no("2024-03-10 02:30 -05:00"),
        "America/New_York has no 2024-03-10 02:30 at -05:00"
    );
    assert_eq!(
        no("2024-03-10 02:30 -04:00"),
        "America/New_York has no 2024-03-10 02:30 at -04:00"
    );
    // The edges of what an offset can say are offsets, though no zone has them.
    assert!(no("2024-01-15 12:00 +23:59").ends_with("at +23:59"));
    assert!(no("2024-01-15 12:00 -23:59").ends_with("at -23:59"));
}

#[test]
fn a_form_that_is_not_an_offset_is_no_date_and_time() {
    for source in [
        "2024-11-03 01:30 -5:00",
        "2024-11-03 01:30 -05:0",
        "2024-11-03 01:30 -0500",
        "2024-11-03 01:30 -05",
        "2024-11-03 01:30 -",
        "2024-11-03 01:30 +",
        "2024-11-03 01:30 -005:00",
        "2024-11-03 01:30 -05:000",
        "2024-11-03 01:30 -05:00:00",
        "2024-11-03 01:30 +24:00",
        "2024-11-03 01:30 -05:60",
        "2024-11-03 01:30 +ab:cd",
        "2024-11-03 01:30 +0a:00",
        "2024-11-03 01:30 +00:0a",
        "2024-11-03 01:30 + 5:00",
        "2024-11-03 01:30 -05:00 ",
        "2024-11-03 01:30 05:00",
        "2024-11-03 01:30 −05:00",
        "2024-11-03 01:30 Z",
        "2024-11-03 01:3 -05:00",
        "2024-11-03 -05:00",
    ] {
        assert_eq!(rows(source), Err(INVALID.to_owned()), "{source:?}");
    }
}

#[test]
fn an_offset_is_signed_minutes() {
    let at = |named| parse_date_time_at("2024-11-03", "01:30", Some(named), "UTC", &Fake);
    assert_eq!(at(0), Ok(Some(1_730_597_400_000)));
    assert!(at(60).is_err());
    assert!(at(-60).is_err());
}

// The offset is a `pub` argument, so one past what `±HH:mm` can say is an offset
// the zone never has, not an overflow.
#[test]
fn an_offset_too_big_to_be_a_time_is_an_offset_the_zone_never_has() {
    for named in [i64::MAX, i64::MIN, 1 << 59, -(1 << 59)] {
        let got = parse_date_time_at("2024-11-03", "01:30", Some(named), "UTC", &Fake);
        assert!(got.is_err_and(|e| e.starts_with("UTC has no 2024-11-03 01:30 at ")));
    }
}

#[test]
fn an_offset_is_written_as_the_source_reads_it() {
    use crate::convert::offset_text;
    assert_eq!(offset_text(-300), "-05:00");
    assert_eq!(offset_text(0), "+00:00");
    assert_eq!(offset_text(330), "+05:30");
    assert_eq!(offset_text(-570), "-09:30");
    assert_eq!(offset_text(765), "+12:45");
    assert_eq!(offset_text(i64::MIN), "-153722867280912930:08");
}

// A zone whose offset has seconds, as Kolkata's was until 1906: +05:21:10 from
// `SWITCH` on, and an hour more before it, so that its clocks go back at it.
struct Odd;
const SWITCH: i64 = 1_000_000_000_000;
const ODD_OFFSET: i64 = (5 * 3_600 + 21 * 60 + 10) * 1_000;

impl crate::Zones for Odd {
    fn time(&self, _zone: &str, ms: i64) -> Option<Local> {
        let shift = if ms < SWITCH {
            ODD_OFFSET + HOUR
        } else {
            ODD_OFFSET
        };
        let (year, month, day, hour, minute, second) = super::fake::fields(ms + shift);
        Some(Local {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    fn name(&self, _zone: &str, _ms: i64) -> Option<crate::Name> {
        None
    }
}

// 2001-09-09 01:46:40 UTC, 07:07:50 there: the clocks read from then to an hour
// later are ones they read the hour before.
#[test]
fn now_in_a_zone_whose_offset_has_seconds_does_not_mistake_a_minute_for_a_repeat() {
    // Two hours on, the minute at 09:07 happens once; it starts 50 s before.
    let after = now_text(SWITCH + 2 * HOUR, "Odd/Zone", &Odd);
    assert_eq!(after.as_deref(), Some("2001-09-09 09:07"));
    let before = now_text(SWITCH - 30 * MINUTE + 5_000, "Odd/Zone", &Odd);
    assert_eq!(before.as_deref(), Some("2001-09-09 07:37"));
}

#[test]
fn now_in_a_repeat_it_cannot_name_is_the_clock_alone() {
    // 07:37:55, the second time: an offset of 5 h 21 min 10 s is not `±HH:mm`.
    let second = now_text(SWITCH + 30 * MINUTE + 5_000, "Odd/Zone", &Odd);
    assert_eq!(second.as_deref(), Some("2001-09-09 07:37"));
}
