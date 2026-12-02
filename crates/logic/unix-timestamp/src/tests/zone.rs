//! A time zone that has had one offset, for the tests: what a browser's zone
//! answers for a place like Kolkata, which has not changed its clock since 1945.

use crate::calendar::civil_from_days;
use crate::{Local, Zone};

/// A zone with a fixed offset, and a clock that stands still.
pub(super) struct Fixed {
    pub(super) offset_minutes: i64,
    pub(super) now: i64,
}

/// `Date`'s limit, either way, in milliseconds.
const LIMIT: i64 = 8_640_000_000_000_000;

const MS_PER_DAY: i64 = 86_400_000;
const MS_PER_MINUTE: i64 = 60_000;

/// The count of days since 1970-01-01 of a year, month and day. Howard
/// Hinnant's `days_from_civil`.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

impl Zone for Fixed {
    fn local(&self, ms: i64) -> Option<Local> {
        let shifted = ms + self.offset_minutes * MS_PER_MINUTE;
        let (year, month, day) = civil_from_days(shifted.div_euclid(MS_PER_DAY));
        let in_day = shifted.rem_euclid(MS_PER_DAY) / 1_000;
        Some(Local {
            year: u32::try_from(year).ok()?,
            month: u32::try_from(month).ok()?,
            day: u32::try_from(day).ok()?,
            hour: u32::try_from(in_day / 3_600).ok()?,
            minute: u32::try_from(in_day % 3_600 / 60).ok()?,
            second: u32::try_from(in_day % 60).ok()?,
        })
    }

    /// A field out of its range is `None` here, where `Date` carries it into the
    /// next one: no test hands one.
    fn to_ms(&self, local: Local) -> Option<i64> {
        if !(1..=12).contains(&local.month) || !(1..=31).contains(&local.day) {
            return None;
        }
        let days = days_from_civil(
            i64::from(local.year),
            i64::from(local.month),
            i64::from(local.day),
        );
        let seconds = ((days * 24 + i64::from(local.hour)) * 60 + i64::from(local.minute)) * 60
            + i64::from(local.second);
        let ms = seconds * 1_000 - self.offset_minutes * MS_PER_MINUTE;
        (ms.abs() <= LIMIT).then_some(ms)
    }

    fn now(&self) -> Option<i64> {
        Some(self.now)
    }

    fn local_string(&self, ms: i64) -> Option<String> {
        Some(format!("local:{ms}"))
    }
}

/// A zone with no browser behind it, as the host's.
pub(super) struct Nothing;

impl Zone for Nothing {
    fn local(&self, _: i64) -> Option<Local> {
        None
    }

    fn to_ms(&self, _: Local) -> Option<i64> {
        None
    }

    fn now(&self) -> Option<i64> {
        None
    }

    fn local_string(&self, _: i64) -> Option<String> {
        None
    }
}
