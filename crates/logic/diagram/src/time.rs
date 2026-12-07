//! The times of the diagram list: written as `Date#toISOString` writes them,
//! and read back as "5 min ago" (`formatRelativeTime` of `src/utils/time.ts`).

const MINUTE: i64 = 60_000;
const DAY: i64 = 86_400_000;

/// Days from 1970-01-01 to a day of the Gregorian calendar (Howard Hinnant's
/// `days_from_civil`).
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// The year, month and day that many days from 1970-01-01 (`civil_from_days`).
fn date(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let marched = (5 * of_year + 2) / 153;
    let day = of_year - (153 * marched + 2) / 5 + 1;
    let month = (marched + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// `new Date(ms).toISOString()`, for the years it writes with four digits.
#[must_use]
pub fn iso_time(ms: i64) -> String {
    let (year, month, day) = date(ms.div_euclid(DAY));
    let of_day = ms.rem_euclid(DAY);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        of_day / 3_600_000,
        of_day / MINUTE % 60,
        of_day / 1000 % 60,
        of_day % 1000
    )
}

/// The number in the `len` digits of `text` at `at`.
fn digits(text: &str, at: usize, len: usize) -> Option<i64> {
    let part = text.get(at..at + len)?;
    part.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then_some(())?;
    part.parse().ok()
}

/// The milliseconds of a time written as [`iso_time`] writes it, which is how
/// every saved time is written. `None` for any other form.
#[must_use]
pub fn parse_iso(text: &str) -> Option<i64> {
    let separators = [
        (4, '-'),
        (7, '-'),
        (10, 'T'),
        (13, ':'),
        (16, ':'),
        (19, '.'),
        (23, 'Z'),
    ];
    let shaped = text.len() == 24
        && separators
            .iter()
            .all(|(at, mark)| text.get(*at..*at + 1) == Some(mark.to_string().as_str()));
    if !shaped {
        return None;
    }
    let (year, month, day) = (
        digits(text, 0, 4)?,
        digits(text, 5, 2)?,
        digits(text, 8, 2)?,
    );
    let (hour, minute) = (digits(text, 11, 2)?, digits(text, 14, 2)?);
    let (second, milli) = (digits(text, 17, 2)?, digits(text, 20, 3)?);
    let in_range = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60;
    in_range.then(|| {
        days(year, month, day) * DAY + hour * 60 * MINUTE + minute * MINUTE + second * 1000 + milli
    })
}

/// How long before `now` the saved time `then` was: "just now", "5 min ago",
/// "3h ago" or "2d ago". A time that cannot be read is `NaNd ago`, as `main`
/// writes an invalid date.
#[must_use]
pub fn relative_time(then: &str, now: i64) -> String {
    let Some(then) = parse_iso(then) else {
        return "NaNd ago".to_owned();
    };
    let minutes = (now - then).div_euclid(MINUTE);
    let hours = minutes.div_euclid(60);
    if minutes < 1 {
        "just now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} min ago")
    } else if hours < 24 {
        format!("{hours}h ago")
    } else {
        format!("{}d ago", hours / 24)
    }
}
