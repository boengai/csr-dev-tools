//! `ZipTime`: the calendar maths behind `from_unix_millis`, held to the UTC
//! getters of JavaScript's `Date` (the instants are `Date.UTC(…)` from Node),
//! and the limits of `new`.

use logic_zip::{ZipError, ZipTime};

/// `(millis, (year, month, day), (hour, minute, second))`; the second is even.
type Instant = (i64, (u16, u8, u8), (u8, u8, u8));

const INSTANTS: [Instant; 12] = [
    (315_532_800_000, (1980, 1, 1), (0, 0, 0)),
    (320_673_600_000, (1980, 2, 29), (12, 0, 0)),
    (946_684_799_000, (1999, 12, 31), (23, 59, 58)),
    (951_868_798_000, (2000, 2, 29), (23, 59, 58)),
    (1_709_193_600_000, (2024, 2, 29), (8, 0, 0)),
    (1_796_214_896_000, (2026, 12, 2), (12, 34, 56)),
    (1_796_214_897_999, (2026, 12, 2), (12, 34, 56)),
    (2_147_483_648_000, (2038, 1, 19), (3, 14, 8)),
    (4_107_542_400_000, (2100, 3, 1), (0, 0, 0)),
    (4_354_819_138_000, (2107, 12, 31), (23, 58, 58)),
    (4_354_819_198_000, (2107, 12, 31), (23, 59, 58)),
    (4_354_819_199_999, (2107, 12, 31), (23, 59, 58)),
];

#[test]
fn unix_millis_are_the_utc_date_and_time() {
    for (millis, date, time) in INSTANTS {
        let when = ZipTime::from_unix_millis(millis);
        assert_eq!((when.date(), when.time()), (date, time), "{millis}");
    }
}

#[test]
fn every_day_of_a_leap_year_and_the_year_after_is_on_the_calendar() {
    // Walk 2096, a leap year, and 2097, by day.
    let start = 3_976_214_400_000_i64;
    let first = ZipTime::from_unix_millis(start);
    assert_eq!(first.date(), (2096, 1, 1));
    let months = [
        31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30,
        31,
    ];
    let mut day = 0_i64;
    for (index, length) in months.iter().enumerate() {
        for of_month in 1..=*length {
            let when = ZipTime::from_unix_millis(start + day * 86_400_000);
            let (year, month) = (2096 + index / 12, index % 12 + 1);
            assert_eq!(
                when.date(),
                (
                    u16::try_from(year).unwrap(),
                    u8::try_from(month).unwrap(),
                    of_month
                ),
                "day {day}"
            );
            day += 1;
        }
    }
}

#[test]
fn the_time_of_day_rolls_at_each_unit() {
    let midnight = 1_796_169_600_000_i64; // 2026-12-02 00:00:00
    let at = |ms: i64| ZipTime::from_unix_millis(midnight + ms).time();
    assert_eq!(at(0), (0, 0, 0));
    assert_eq!(at(999), (0, 0, 0));
    assert_eq!(at(1_000), (0, 0, 0), "an odd second rounds down");
    assert_eq!(at(2_000), (0, 0, 2));
    assert_eq!(at(59_000), (0, 0, 58));
    assert_eq!(at(60_000), (0, 1, 0));
    assert_eq!(at(3_599_000), (0, 59, 58));
    assert_eq!(at(3_600_000), (1, 0, 0));
    assert_eq!(at(86_399_999), (23, 59, 58));
}

#[test]
fn a_time_outside_1980_to_2107_is_held_to_the_nearest_end() {
    let first = ZipTime::new(1980, 1, 1, 0, 0, 0).unwrap();
    let last = ZipTime::new(2107, 12, 31, 23, 59, 58).unwrap();
    assert_eq!(
        ZipTime::from_unix_millis(315_532_799_999),
        first,
        "the last millisecond of 1979"
    );
    assert_eq!(ZipTime::from_unix_millis(0), first);
    assert_eq!(ZipTime::from_unix_millis(-1), first);
    assert_eq!(ZipTime::from_unix_millis(i64::MIN), first);
    assert_eq!(
        ZipTime::from_unix_millis(4_354_819_200_000),
        last,
        "the first millisecond of 2108"
    );
    assert_eq!(ZipTime::from_unix_millis(i64::MAX), last);
}

#[test]
fn new_takes_what_a_dos_time_holds() {
    let time = ZipTime::new(2026, 12, 2, 12, 34, 57).unwrap();
    assert_eq!((time.date(), time.time()), ((2026, 12, 2), (12, 34, 56)));
    assert!(ZipTime::new(1980, 1, 1, 0, 0, 0).is_ok());
    assert!(ZipTime::new(2107, 12, 31, 23, 59, 59).is_ok());
    assert!(ZipTime::new(2024, 2, 29, 0, 0, 0).is_ok());
}

#[test]
fn new_refuses_what_it_cannot_hold() {
    let invalid = Err(ZipError::InvalidTime);
    assert_eq!(ZipTime::new(1979, 12, 31, 23, 59, 58), invalid);
    assert_eq!(ZipTime::new(2108, 1, 1, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 0, 1, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 13, 1, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 12, 0, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 12, 32, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2025, 2, 29, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2100, 2, 29, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 4, 31, 0, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 12, 2, 24, 0, 0), invalid);
    assert_eq!(ZipTime::new(2026, 12, 2, 0, 60, 0), invalid);
    assert_eq!(ZipTime::new(2026, 12, 2, 0, 0, 60), invalid);
    assert_eq!(ZipTime::new(2026, 12, 2, 0, 0, 61), invalid);
}
