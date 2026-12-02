//! Unix Timestamp, `main`'s `src/components/feature/time/TimeUnixTimestamp.tsx`
//! and `isValidTimestamp` in `src/utils/validation.ts`: a timestamp in seconds
//! or milliseconds read as a moment, and the date and time fields that show it
//! and write it back.
//!
//! What a time zone calls a moment is the browser's data (ADR-0033 §5), so the
//! local time comes through a [`Zone`], which the Tool backs with the platform
//! layer. Nothing here reads a clock.

mod calendar;

/// Why there is no output for a source that is not blank and not a timestamp.
pub const INVALID: &str =
    "Enter a valid Unix timestamp in seconds or milliseconds (e.g. 1700000000)";

/// The largest timestamp `isValidTimestamp` accepts, in its own unit: 2^42 - 1.
const LARGEST: u64 = 4_398_046_511_103;

/// Above this a timestamp is read as milliseconds: in seconds it would be the
/// year 5138.
const MILLISECONDS_ABOVE: u64 = 100_000_000_000;

/// A timestamp, and the unit it was written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timestamp {
    /// The moment in milliseconds since the epoch: `Date`'s time value.
    ms: i64,
    milliseconds: bool,
}

/// A moment as a time zone reads it. The fields are what `Date`'s local
/// getters give, with the month counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Local {
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// The browser's time zone, and its clock. Each answer is `None` where the
/// browser gives none.
pub trait Zone {
    /// `ms` as the zone reads it.
    fn local(&self, ms: i64) -> Option<Local>;
    /// The moment the zone gives a local time (`new Date(y, m - 1, d, h, mi,
    /// s).getTime()`), or `None` for a time it calls invalid.
    fn to_ms(&self, local: Local) -> Option<i64>;
    /// The current time (`Date.now()`).
    fn now(&self) -> Option<i64>;
    /// `new Date(ms).toString()`, with the zone's offset and name.
    fn local_string(&self, ms: i64) -> Option<String>;
}

impl Timestamp {
    /// The timestamp `text` is, which is `main`'s `isValidTimestamp`: digits
    /// and nothing else, up to 2^42 - 1. The caller trims it first, as
    /// `String.prototype.trim` does.
    pub fn parse(text: &str) -> Option<Self> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        // Too long for a `u64` is far above the largest.
        let number: u64 = text.parse().ok()?;
        if number > LARGEST {
            return None;
        }
        let milliseconds = number > MILLISECONDS_ABOVE;
        let ms = i64::try_from(if milliseconds { number } else { number * 1_000 }).ok()?;
        Some(Self { ms, milliseconds })
    }

    /// Whether it was written in milliseconds.
    pub fn is_milliseconds(self) -> bool {
        self.milliseconds
    }

    /// The moment in milliseconds since the epoch.
    pub fn ms(self) -> i64 {
        self.ms
    }

    /// The moment in whole seconds since the epoch.
    pub fn seconds(self) -> i64 {
        self.ms.div_euclid(1_000)
    }

    /// `Date.prototype.toUTCString`: "Tue, 14 Nov 2023 22:13:20 GMT".
    pub fn gmt(self) -> String {
        calendar::utc_string(self.ms)
    }
}

/// A row of the dates a timestamp is shown as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub label: &'static str,
    pub value: String,
    /// Whether it has a Copy button: the unit is a thing to read, not to paste.
    pub copy: bool,
}

/// `main`'s `computeDates`: the unit the source was written in, then the moment
/// as seconds, in GMT and in the zone's own reading. The caller trims `text`.
/// The local row is left out where the zone gives none, which only a host with
/// no browser does.
pub fn dates(text: &str, zone: &impl Zone) -> Result<Vec<Row>, &'static str> {
    let timestamp = Timestamp::parse(text).ok_or(INVALID)?;
    let unit = if timestamp.is_milliseconds() {
        "Milliseconds"
    } else {
        "Seconds"
    };
    let mut rows = vec![
        Row {
            label: "Format",
            value: unit.to_owned(),
            copy: false,
        },
        Row {
            label: "Unix Timestamp (seconds)",
            value: timestamp.seconds().to_string(),
            copy: true,
        },
        Row {
            label: "GMT",
            value: timestamp.gmt(),
            copy: true,
        },
    ];
    rows.extend(zone.local_string(timestamp.ms()).map(|value| Row {
        label: "Local",
        value,
        copy: true,
    }));
    Ok(rows)
}

/// The date field's text for a source: the local date of the timestamp it is,
/// `YYYY-MM-DD`, or `""` for a source that is not one. The year is not padded,
/// as `main`'s `localDate` does not.
pub fn date_shown(text: &str, zone: &impl Zone) -> String {
    current(text, zone).map_or_else(String::new, |(_, local)| date_of(local))
}

/// The time field's text for a source: the local time of the timestamp it is,
/// `HH:MM`, or `""`.
pub fn time_shown(text: &str, zone: &impl Zone) -> String {
    current(text, zone).map_or_else(String::new, |(_, local)| time_of(local))
}

/// The source a picked date makes: the date at the time the source has, or
/// `00:00` where it has none, in the unit the source has, or seconds.
pub fn pick_date(text: &str, date: &str, zone: &impl Zone) -> Option<String> {
    let current = current(text, zone);
    let time = current.map_or_else(|| "00:00".to_owned(), |(_, local)| time_of(local));
    write(date, &time, current, zone)
}

/// The source a picked time makes: the time on the date the source has, or on
/// today's where it has none.
pub fn pick_time(text: &str, time: &str, zone: &impl Zone) -> Option<String> {
    let current = current(text, zone);
    let date = match current {
        Some((_, local)) => date_of(local),
        None => date_of(zone.local(zone.now()?)?),
    };
    write(&date, time, current, zone)
}

/// What Now writes into the source: the current time in whole seconds.
pub fn now_seconds(zone: &impl Zone) -> Option<String> {
    Some(zone.now()?.div_euclid(1_000).to_string())
}

/// The timestamp a source is and what the zone reads it as.
fn current(text: &str, zone: &impl Zone) -> Option<(Timestamp, Local)> {
    let timestamp = Timestamp::parse(text)?;
    Some((timestamp, zone.local(timestamp.ms())?))
}

fn date_of(local: Local) -> String {
    format!("{}-{:02}-{:02}", local.year, local.month, local.day)
}

fn time_of(local: Local) -> String {
    format!("{:02}:{:02}", local.hour, local.minute)
}

/// `main`'s `writeDate`: the moment of a `YYYY-MM-DD` date and a `HH:MM` time,
/// with the seconds the source has (`0` for none), as a timestamp in the unit
/// the source has. A part the browser's field never leaves out reads as
/// `main`'s default (year 0, month 1, day 1, hour 0, minute 0), and one that is
/// not a number is no moment.
fn write(
    date: &str,
    time: &str,
    current: Option<(Timestamp, Local)>,
    zone: &impl Zone,
) -> Option<String> {
    let mut date = date.split('-');
    let mut time = time.split(':');
    let local = Local {
        year: number(date.next(), 0)?,
        month: number(date.next(), 1)?,
        day: number(date.next(), 1)?,
        hour: number(time.next(), 0)?,
        minute: number(time.next(), 0)?,
        second: current.map_or(0, |(_, local)| local.second),
    };
    let ms = zone.to_ms(local)?;
    let in_ms = current.is_some_and(|(timestamp, _)| timestamp.is_milliseconds());
    Some(if in_ms { ms } else { ms.div_euclid(1_000) }.to_string())
}

/// A part of a date or a time as a number, or `default` where there is none.
fn number(part: Option<&str>, default: u32) -> Option<u32> {
    part.map_or(Some(default), |part| part.parse().ok())
}

#[cfg(test)]
mod tests;
