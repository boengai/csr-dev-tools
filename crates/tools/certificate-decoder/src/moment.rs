//! The moments of a certificate, as `main` reads them with `Date`: whole
//! milliseconds since the epoch.

const DAY_MS: i64 = 86_400_000;

/// The moment an ISO 8601 string of `logic-certificate`'s shape
/// (`2026-02-24T09:45:20.000Z`) names, or `None` for a string of another shape.
pub(crate) fn parse_iso(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() != 24 || !text.is_ascii() {
        return None;
    }
    let number = |from: usize, to: usize| -> Option<i64> {
        let digits = text.get(from..to)?;
        digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| digits.parse().ok())
            .flatten()
    };
    let shape = [
        (4, b'-'),
        (7, b'-'),
        (10, b'T'),
        (13, b':'),
        (16, b':'),
        (19, b'.'),
        (23, b'Z'),
    ];
    if shape.iter().any(|&(at, mark)| bytes[at] != mark) {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second, ms) = (
        number(11, 13)?,
        number(14, 16)?,
        number(17, 19)?,
        number(20, 23)?,
    );
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let seconds = hour * 3600 + minute * 60 + second;
    Some(days_from_civil(year, month, day) * DAY_MS + seconds * 1000 + ms)
}

/// Days from 1970-01-01 to a date of the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `main`'s `formatRelativeTime`: the whole days from `now` to `at`, rounded as
/// `Math.round` rounds `diff / day` (a half goes up, also below zero, where
/// Rust's `round` sends it away from zero), written as "today", "in 3 days" or
/// "1 day ago". A day count of a double is exact for a half, so the integer
/// sum below is the same.
pub(crate) fn relative(at: i64, now: i64) -> String {
    let diff = at - now;
    let days = (diff + DAY_MS / 2).div_euclid(DAY_MS).unsigned_abs();
    let unit = if days == 1 { "day" } else { "days" };
    if days == 0 {
        "today".to_owned()
    } else if diff.is_negative() {
        format!("{days} {unit} ago")
    } else {
        format!("in {days} {unit}")
    }
}
