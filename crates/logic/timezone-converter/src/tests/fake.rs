//! Zones for the tests that have no browser: a few places whose offset is
//! known, and one that follows the United States' summer time of 2024.

use crate::{Local, Name, Zones};

const MS_PER_MINUTE: i64 = 60_000;
const MS_PER_DAY: i64 = 86_400_000;

pub(super) struct Fake;

// 2024-03-10 07:00 UTC and 2024-11-03 06:00 UTC: when New York's clocks went
// forward and back in 2024.
const NEW_YORK_FORWARD: i64 = 1_710_054_000_000;
const NEW_YORK_BACK: i64 = 1_730_613_600_000;
// 2024-03-31 01:00 UTC and 2024-10-27 01:00 UTC: when London's clocks went
// forward and back in 2024.
const LONDON_FORWARD: i64 = 1_711_846_800_000;
const LONDON_BACK: i64 = 1_729_990_800_000;

// The offset of a zone at `ms`, in minutes, or `None` for one that does not
// exist. New York is on summer time from its clocks going forward in 2024 to
// their going back, and on standard time otherwise, which is not the law's
// rule for other years and is all the tests ask.
fn offset(zone: &str, ms: i64) -> Option<i64> {
    match zone {
        "UTC" => Some(0),
        "Europe/London" => Some(if (LONDON_FORWARD..LONDON_BACK).contains(&ms) {
            60
        } else {
            0
        }),
        "Asia/Tokyo" => Some(540),
        "Asia/Kolkata" => Some(330),
        "America/New_York" => Some(if (NEW_YORK_FORWARD..NEW_YORK_BACK).contains(&ms) {
            -240
        } else {
            -300
        }),
        _ => None,
    }
}

impl Zones for Fake {
    fn time(&self, zone: &str, ms: i64) -> Option<Local> {
        let (year, month, day, hour, minute, second) =
            fields(ms + offset(zone, ms)? * MS_PER_MINUTE);
        Some(Local {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    fn name(&self, zone: &str, ms: i64) -> Option<Name> {
        let minutes = offset(zone, ms)?;
        let (sign, minutes) = (if minutes < 0 { '-' } else { '+' }, minutes.abs());
        let (hours, rest) = (minutes / 60, minutes % 60);
        Some(match (zone, minutes) {
            ("UTC", _) => Name {
                abbreviation: "UTC".to_owned(),
                offset: "GMT".to_owned(),
            },
            (_, 0) => Name {
                abbreviation: "GMT".to_owned(),
                offset: "GMT".to_owned(),
            },
            _ => Name {
                abbreviation: if rest == 0 {
                    format!("GMT{sign}{hours}")
                } else {
                    format!("GMT{sign}{hours}:{rest:02}")
                },
                offset: format!("GMT{sign}{hours:02}:{rest:02}"),
            },
        })
    }
}

// The year, month, day, hour, minute and second of `ms`.
pub(super) fn fields(ms: i64) -> (u32, u32, u32, u32, u32, u32) {
    let days = ms.div_euclid(MS_PER_DAY);
    let in_day = ms.rem_euclid(MS_PER_DAY) / 1_000;
    // Howard Hinnant's `civil_from_days`.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let narrow = |value: i64| u32::try_from(value).unwrap_or_default();
    (
        narrow(year),
        narrow(month),
        narrow(day),
        narrow(in_day / 3_600),
        narrow(in_day % 3_600 / 60),
        narrow(in_day % 60),
    )
}

// The year, month, day, hour and minute of `ms` in UTC.
pub(in crate::tests) fn utc_fields(ms: i64) -> (u32, u32, u32, u32, u32) {
    let (year, month, day, hour, minute, _) = fields(ms);
    (year, month, day, hour, minute)
}

// The moment a clock reads in UTC.
pub(in crate::tests) fn ms_of(local: Local) -> i64 {
    let year = i64::from(local.year) - i64::from(local.month <= 2);
    let era = year.div_euclid(400);
    let in_era = year - era * 400;
    let from_march = (i64::from(local.month) + 9) % 12;
    let in_year = (153 * from_march + 2) / 5 + i64::from(local.day) - 1;
    let days = era * 146_097 + in_era * 365 + in_era / 4 - in_era / 100 + in_year - 719_468;
    days * MS_PER_DAY + i64::from(local.hour) * 3_600_000 + i64::from(local.minute) * MS_PER_MINUTE
}
