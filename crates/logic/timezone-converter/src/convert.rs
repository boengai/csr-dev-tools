//! `convertTimezone` and `parseDateTimeInput`.

use crate::{Zones, no_clock};

const MS_PER_MINUTE: i64 = 60_000;
const MS_PER_HOUR: i64 = 60 * MS_PER_MINUTE;
const MS_PER_DAY: i64 = 24 * MS_PER_HOUR;

/// A moment as one zone shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversion {
    pub abbreviation: String,
    /// `YYYY-MM-DD`, the year as the browser gives it (not padded).
    pub date: String,
    pub offset: String,
    /// `HH:MM:SS`.
    pub time: String,
    pub timezone: String,
}

/// `main`'s `convertTimezone`: `ms` as `target` shows it.
pub fn convert(ms: i64, target: &str, zones: &impl Zones) -> Result<Conversion, String> {
    let name = zones
        .name(target, ms)
        .ok_or_else(|| no_clock(target, ms, zones))?;
    let clock = zones
        .time(target, ms)
        .ok_or_else(|| no_clock(target, ms, zones))?;
    Ok(Conversion {
        abbreviation: name.abbreviation,
        date: format!("{}-{:02}-{:02}", clock.year, clock.month, clock.day),
        offset: name.offset,
        time: format!("{:02}:{:02}:{:02}", clock.hour, clock.minute, clock.second),
        timezone: target.to_owned(),
    })
}

/// `main`'s `parseDateTimeInput`: the moment a `YYYY-MM-DD` date and an
/// `HH:MM` time (seconds, if any, are not read) name in `zone`, or `None` for
/// text that is no date and time. A time the zone skips or repeats is the one
/// its offset at the same clock in UTC gives, as there. A zone the browser
/// does not know is an error, once the text is read. So is a moment the
/// zone reads as before the year 1 (`main` reads the zone's year 99 as 1999,
/// and so answers with a moment that is not the one named).
pub fn parse_date_time(
    date: &str,
    time: &str,
    zone: &str,
    zones: &impl Zones,
) -> Result<Option<i64>, String> {
    let Some(fields) = fields_of(date, time) else {
        return Ok(None);
    };
    let guess = utc_ms(fields);
    let clock = zones
        .time(zone, guess)
        .ok_or_else(|| no_clock(zone, guess, zones))?;
    let shown = utc_ms((clock.year, clock.month, clock.day, clock.hour, clock.minute));
    Ok(Some(guess - (shown - guess)))
}

/// The year, month, day, hour and minute the text holds (the year as `main`
/// reads it), or `None` where `main` gives `null`: a part that is no number, a month outside 1 to 12, a day
/// outside 1 to 31, an hour outside 0 to 23, a minute outside 0 to 59.
fn fields_of(date: &str, time: &str) -> Option<(u32, u32, u32, u32, u32)> {
    let mut date = date.split('-');
    let mut time = time.split(':');
    let (year, month, day) = (
        number(date.next()?)?,
        number(date.next()?)?,
        number(date.next()?)?,
    );
    if date.next().is_some() {
        return None;
    }
    let (hour, minute) = (number(time.next()?)?, number(time.next()?)?);
    let valid = (1..=12).contains(&month) && (1..=31).contains(&day) && hour <= 23 && minute <= 59;
    // `Date.UTC` reads a year from 0 to 99 as 1900 to 1999.
    let year = if year < 100 { year + 1900 } else { year };
    valid.then_some((year, month, day, hour, minute))
}

/// `Number(part)` for what a date or a time is made of: digits, with none
/// reading as 0.
fn number(part: &str) -> Option<u32> {
    if part.is_empty() {
        return Some(0);
    }
    if !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

/// The moment a year, month, day, hour and minute are in UTC, the year as it
/// is. A day past the end of its month goes into the next, as in `Date.UTC`.
fn utc_ms((year, month, day, hour, minute): (u32, u32, u32, u32, u32)) -> i64 {
    let year = i64::from(year);
    let days = days_from_civil(year, i64::from(month)) + i64::from(day) - 1;
    days * MS_PER_DAY + i64::from(hour) * MS_PER_HOUR + i64::from(minute) * MS_PER_MINUTE
}

/// The days from 1970-01-01 to the first of a month (`month` from 1 to 12).
fn days_from_civil(year: i64, month: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let in_era = year - era * 400;
    let from_march = (month + 9) % 12;
    let in_year = (153 * from_march + 2) / 5;
    era * 146_097 + in_era * 365 + in_era / 4 - in_era / 100 + in_year - 719_468
}
