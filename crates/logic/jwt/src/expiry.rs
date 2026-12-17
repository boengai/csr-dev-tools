//! What a token's `exp` says, `main`'s `getExpirationStatus` and the Tool's
//! `formatRelativeSeconds`, and a time written as the page writes dates
//! (`formatTimestampClaim`).

use crate::number::{js_number, round};

/// The furthest a `Date` reaches from the epoch, in milliseconds.
const DATE_LIMIT_MS: f64 = 8.64e15;

/// What the Tool says when the page cannot write a date, which the host never
/// can: the browser always can.
pub const NO_DATE: &str = "date unavailable";

/// A moment, in milliseconds since the epoch, written as the page's locale
/// writes it, or `None` where it cannot.
pub type Locale<'a> = &'a dyn Fn(i64) -> Option<String>;

/// `new Date(seconds * 1000).toLocaleString()`: "Invalid Date" for a time `Date`
/// cannot hold (an infinite or enormous `exp`), and for the rest what `locale`
/// writes.
pub(crate) fn date_of(seconds: f64, locale: Locale<'_>) -> String {
    let ms = seconds * 1000.0;
    if !ms.is_finite() || ms.abs() > DATE_LIMIT_MS {
        return "Invalid Date".to_owned();
    }
    // `Date` makes the time a whole number by dropping its fraction.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "inside 8.64e15 a whole number fits an i64"
    )]
    let whole = ms.trunc() as i64;
    locale(whole).unwrap_or_else(|| NO_DATE.to_owned())
}

/// The words for how long, as the Tool writes them: seconds under a minute,
/// then minutes, hours and days, each rounded.
fn relative(seconds: f64) -> String {
    let (count, unit) = if seconds < 60.0 {
        (seconds, 's')
    } else if seconds < 3600.0 {
        (round(seconds / 60.0), 'm')
    } else if seconds < 86400.0 {
        (round(seconds / 3600.0), 'h')
    } else {
        (round(seconds / 86400.0), 'd')
    };
    format!("{}{unit}", js_number(count))
}

/// The Expiry row's value for an `exp` of `seconds`, read at `now_ms`, and
/// whether the token has expired.
pub(crate) fn status(seconds: f64, now_ms: i64, locale: Locale<'_>) -> (String, bool) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "`Date.now()` is a number there, and 2^53 ms is the year 287396"
    )]
    let now = now_ms as f64;
    let delta = round((seconds * 1000.0 - now) / 1000.0);
    let when = date_of(seconds, locale);
    if delta <= 0.0 {
        (
            format!("Expired {} ago (exp: {when})", relative(-delta)),
            true,
        )
    } else {
        (
            format!("Valid — expires in {} ({when})", relative(delta)),
            false,
        )
    }
}
