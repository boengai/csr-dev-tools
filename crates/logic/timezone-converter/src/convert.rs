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
/// `HH:MM` or `HH:MM:SS` time name in `zone`, or `None` for text that is no
/// date and time. A clock a zone repeats (the hour its clocks go back) is the
/// first of its two moments, and one it skips (the hour they go forward) is
/// the moment as the clock reads after the change, as `Date` takes them. A
/// zone the browser does not know is an error, once the text is read. So is a
/// moment the zone reads as before the year 1.
///
/// Three differences from `main`, which answers wrongly: it reads the zone's
/// offset at the clock taken as a UTC moment, so for the hours after a change
/// the offset it uses is the old one and the answer is that much off; it
/// takes the second of two moments for a repeated clock when that is the one
/// its probe lands in; and it does not read the seconds. Here the offsets a
/// day before and a day after the clock are the ones that can apply, each is
/// kept if the zone has it at the moment it gives, and the earliest moment is
/// taken. The zone's own year is read as it is too, not as `Date.UTC` reads a
/// year from 0 to 99.
pub fn parse_date_time(
    date: &str,
    time: &str,
    zone: &str,
    zones: &impl Zones,
) -> Result<Option<i64>, String> {
    parse_date_time_at(date, time, None, zone, zones)
}

/// [`parse_date_time`] with the offset the source names, in minutes. A clock a
/// zone repeats has two moments, and its offset says which: Now in the second
/// pass writes it (`main` has no such form, and answers that the source is no
/// date and time). The offset must be one the zone has at that clock, so it is
/// an error where it is not, not a fall back to the first moment.
pub fn parse_date_time_at(
    date: &str,
    time: &str,
    named: Option<i64>,
    zone: &str,
    zones: &impl Zones,
) -> Result<Option<i64>, String> {
    let Some(fields) = fields_of(date, time) else {
        return Ok(None);
    };
    let clock = utc_ms(fields);
    let before = offset(zone, clock - MS_PER_DAY, zones)?;
    let after = offset(zone, clock + MS_PER_DAY, zones)?;
    let mut moments = Vec::new();
    for candidate in [before, after] {
        let moment = clock - candidate;
        if offset(zone, moment, zones)? == candidate {
            moments.push((moment, candidate));
        }
    }
    let Some(minutes) = named else {
        // A clock the zone skips has no moment: it is read with the offset
        // from before the change, which puts it after the change.
        let first = moments.iter().map(|(moment, _)| *moment).min();
        return Ok(Some(first.unwrap_or(clock - before)));
    };
    moments
        .iter()
        .find(|(_, candidate)| minutes.checked_mul(MS_PER_MINUTE) == Some(*candidate))
        .map(|(moment, _)| Some(*moment))
        .ok_or_else(|| format!("{zone} has no {date} {time} at {}", offset_text(minutes)))
}

/// An offset as the source writes it: `+05:30`, `-05:00`.
pub(crate) fn offset_text(minutes: i64) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let minutes = minutes.unsigned_abs();
    format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

/// How far `zone`'s clock is ahead of UTC at `ms`, in milliseconds.
pub(crate) fn offset(zone: &str, ms: i64, zones: &impl Zones) -> Result<i64, String> {
    let clock = zones
        .time(zone, ms)
        .ok_or_else(|| no_clock(zone, ms, zones))?;
    Ok(utc_ms((
        clock.year,
        clock.month,
        clock.day,
        clock.hour,
        clock.minute,
        clock.second,
    )) - ms)
}

/// The year, month, day, hour, minute and second the text holds (the year as
/// `main` reads it), or `None` where `main` gives `null`: a part that is no
/// number, a month outside 1 to 12, a day outside 1 to 31, an hour outside 0
/// to 23, a minute or a second outside 0 to 59.
fn fields_of(date: &str, time: &str) -> Option<(u32, u32, u32, u32, u32, u32)> {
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
    let second = time.next().map_or(Some(0), number)?;
    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour <= 23
        && minute <= 59
        && second <= 59;
    // `Date.UTC` reads a year from 0 to 99 as 1900 to 1999.
    let year = if year < 100 { year + 1900 } else { year };
    valid.then_some((year, month, day, hour, minute, second))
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

/// The moment a year, month, day, hour, minute and second are in UTC, the year
/// as it is. A day past the end of its month goes into the next, as in
/// `Date.UTC`.
fn utc_ms((year, month, day, hour, minute, second): (u32, u32, u32, u32, u32, u32)) -> i64 {
    let year = i64::from(year);
    let days = days_from_civil(year, i64::from(month)) + i64::from(day) - 1;
    days * MS_PER_DAY
        + i64::from(hour) * MS_PER_HOUR
        + i64::from(minute) * MS_PER_MINUTE
        + i64::from(second) * 1_000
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
