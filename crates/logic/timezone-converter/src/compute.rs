//! What `TimezoneConverter.tsx` makes of its source and its zones.

use crate::convert::{offset, offset_text};
use crate::{Zones, convert, parse_date_time, parse_date_time_at};

/// Why there is no output for a source that is not blank and is no date and
/// time.
pub const INVALID: &str = "Enter a date and time as YYYY-MM-DD HH:mm (e.g. 2026-11-10 14:30)";

/// The zones a Tool opens on, before the zone of the page is taken out of them.
pub const DEFAULT_TARGETS: [&str; 4] = ["UTC", "America/New_York", "Europe/London", "Asia/Tokyo"];

const MS_PER_MINUTE: i64 = 60_000;

/// A row of the converted times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// `Tokyo — JST, GMT+09:00`.
    pub label: String,
    /// `2026-11-10 23:30:00 JST`.
    pub value: String,
}

/// `getInitialTargets`: the default zones but the page's own, the first three.
pub fn initial_targets(local: &str) -> Vec<String> {
    DEFAULT_TARGETS
        .iter()
        .filter(|zone| **zone != local)
        .take(3)
        .map(|zone| (*zone).to_owned())
        .collect()
}

/// `cityOf`: the last part of a zone id, its underscores spaces.
pub fn city_of(id: &str) -> String {
    id.rsplit('/').next().unwrap_or(id).replace('_', " ")
}

/// `formatNow`: the clock as the source reads it, `YYYY-MM-DD HH:mm`. The year
/// is not padded.
pub fn format_now(clock: crate::Local) -> String {
    format!(
        "{}-{:02}-{:02} {:02}:{:02}",
        clock.year, clock.month, clock.day, clock.hour, clock.minute
    )
}

/// What Now writes into the source: the clock `zone` reads at `ms`, as
/// [`format_now`] has it. In the second pass through a repeated clock (the hour
/// after clocks go back) that text alone reads as the first pass, so it ends
/// with the pass's offset (`2024-11-03 01:30 -05:00`), which the source reads.
/// It is `None` where `zone` has no clock at `ms`.
pub fn now_text(ms: i64, zone: &str, zones: &impl Zones) -> Option<String> {
    let clock = zones.time(zone, ms)?;
    let text = format_now(clock);
    // The moment the zone's clock last read the minute's start, which needs no
    // whole-minute offset.
    let minute = ms - i64::from(clock.second) * 1_000 - ms.rem_euclid(1_000);
    let Some((date, time, _)) = date_time(&text) else {
        return Some(text);
    };
    match parse_date_time(date, time, zone, zones) {
        Ok(Some(read)) if read != minute => {
            // An offset the source cannot write (a part of a minute, in a
            // zone's past) leaves the clock as it is.
            let offset = offset(zone, minute, zones).ok()?;
            Some(if offset % MS_PER_MINUTE == 0 {
                format!("{text} {}", offset_text(offset / MS_PER_MINUTE))
            } else {
                text
            })
        }
        _ => Some(text),
    }
}

/// `computeConversion`: the moment `source` names in `source_zone`, in each of
/// `targets`. `source` is trimmed by the caller, as `String.prototype.trim`
/// does.
pub fn compute(
    source: &str,
    source_zone: &str,
    targets: &[&str],
    zones: &impl Zones,
) -> Result<Vec<Row>, String> {
    let ms = date_time(source)
        .map(|(date, time, named)| parse_date_time_at(date, time, named, source_zone, zones))
        .transpose()?
        .flatten()
        .ok_or_else(|| INVALID.to_owned())?;
    targets
        .iter()
        .map(|target| {
            let converted = convert(ms, target, zones)?;
            Ok(Row {
                label: format!(
                    "{} — {}, {}",
                    city_of(target),
                    converted.abbreviation,
                    converted.offset
                ),
                value: format!(
                    "{} {} {}",
                    converted.date, converted.time, converted.abbreviation
                ),
            })
        })
        .collect()
}

/// The date and the time of `YYYY-MM-DD HH:mm` or `YYYY-MM-DDTHH:mm`, each
/// with one or two digits but the year's four and the minute's two, and an
/// optional `:ss`; then the offset in minutes if the time ends with one,
/// `+HH:mm` or `-HH:mm`, with or without a space before it.
fn date_time(source: &str) -> Option<(&str, &str, Option<i64>)> {
    let (date, rest) = source.split_once([' ', 'T'])?;
    let (time, named) = match rest.find(['+', '-']) {
        Some(at) => {
            let (time, offset) = rest.split_at_checked(at)?;
            (time.trim_end(), Some(offset_minutes(offset)?))
        }
        None => (rest, None),
    };
    let digits = |part: &str, lengths: std::ops::RangeInclusive<usize>| {
        lengths.contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    let date_parts: Vec<&str> = date.split('-').collect();
    let time_parts: Vec<&str> = time.split(':').collect();
    let date_fits = matches!(date_parts[..], [year, month, day] if digits(year, 4..=4) && digits(month, 1..=2) && digits(day, 1..=2));
    let time_fits = match time_parts[..] {
        [hour, minute] => digits(hour, 1..=2) && digits(minute, 2..=2),
        [hour, minute, second] => {
            digits(hour, 1..=2) && digits(minute, 2..=2) && digits(second, 2..=2)
        }
        _ => false,
    };
    (date_fits && time_fits).then_some((date, time, named))
}

/// `+HH:mm` or `-HH:mm` as signed minutes: two digits each, the hours up to 23
/// and the minutes up to 59.
fn offset_minutes(text: &str) -> Option<i64> {
    let sign = match text.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let (hours, minutes) = text.get(1..)?.split_once(':')?;
    let two = |part: &str, most: i64| {
        let fits = part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
        part.parse::<i64>()
            .ok()
            .filter(|value| fits && *value <= most)
    };
    Some(sign * (two(hours, 23)? * 60 + two(minutes, 59)?))
}
