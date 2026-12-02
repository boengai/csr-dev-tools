//! The browser's `Date`: the current time and the time as the page's time zone
//! reads it, as `main`'s `TimeUnixTimestamp.tsx` calls it. What a zone calls a
//! moment (its offset, its long name, where daylight saving starts) is the
//! browser's own data, so a Tool that shows it asks the browser (ADR-0033 §5),
//! and its logic takes what it needs as a value or a closure.

use crate::Error;

/// A moment as the page's time zone reads it: the fields `Date`'s local
/// getters give, and the ones its `new Date(year, month, …)` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u32,
    /// 1 to 12. `Date` counts months from 0; this does not.
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// The current time (`Date.now()`) in whole milliseconds since the epoch. The
/// host has no clock to read, so it is [`Error::Unsupported`].
pub fn now() -> Result<i64, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(whole_ms(js_sys::Date::now()).unwrap_or_default())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::Unsupported)
    }
}

/// `new Date(ms).toString()`: the moment in the page's time zone, with the
/// zone's offset and long name ("Tue Nov 14 2023 22:13:20 GMT+0000 (Coordinated
/// Universal Time)"). A time `Date` cannot hold, beyond 8.64 × 10¹⁵ ms either
/// way, is "Invalid Date", as it is there.
pub fn local_string(ms: i64) -> Result<String, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(String::from(at(ms).to_string()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ms;
        Err(Error::Unsupported)
    }
}

/// The year, month, day, hour, minute and second of `ms` in the page's time
/// zone (`getFullYear()` and the rest), or `None` for a time `Date` cannot
/// hold.
pub fn local_time(ms: i64) -> Result<Option<LocalTime>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let date = at(ms);
        if date.get_time().is_nan() {
            return Ok(None);
        }
        Ok(Some(LocalTime {
            year: date.get_full_year(),
            month: date.get_month() + 1,
            day: date.get_date(),
            hour: date.get_hours(),
            minute: date.get_minutes(),
            second: date.get_seconds(),
        }))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ms;
        Err(Error::Unsupported)
    }
}

/// `new Date(year, month - 1, day, hour, minute, second).getTime()`: the
/// moment the page's time zone gives a local time, in milliseconds since the
/// epoch, or `None` for a time `Date` calls invalid. A field outside its range
/// rolls over into the next one, and a year from 0 to 99 is 1900 to 1999, as
/// they do there. A local time that does not exist (the hour a clock skips) or
/// exists twice is the one `Date` picks.
pub fn local_to_ms(time: LocalTime) -> Result<Option<i64>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let date = js_sys::Date::new_with_year_month_day_hr_min_sec(
            time.year,
            i32::try_from(time.month).unwrap_or(i32::MAX).saturating_sub(1),
            i32::try_from(time.day).unwrap_or(i32::MAX),
            i32::try_from(time.hour).unwrap_or(i32::MAX),
            i32::try_from(time.minute).unwrap_or(i32::MAX),
            i32::try_from(time.second).unwrap_or(i32::MAX),
        );
        Ok(whole_ms(date.get_time()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = time;
        Err(Error::Unsupported)
    }
}

/// `new Date(ms)`.
#[cfg(target_arch = "wasm32")]
#[expect(
    clippy::cast_precision_loss,
    reason = "beyond 2^53 an `i64` loses digits, far past the 8.64e15 ms a `Date` holds, so it is invalid either way"
)]
fn at(ms: i64) -> js_sys::Date {
    js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64))
}

/// What `Date`'s time value is as whole milliseconds: `None` for NaN, which is
/// what an invalid `Date` gives. A valid time value is already a whole number
/// no larger than 8.64 × 10¹⁵.
#[cfg(any(target_arch = "wasm32", test))]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a finite time value is a whole number inside 8.64e15, far inside an `i64`"
)]
fn whole_ms(value: f64) -> Option<i64> {
    value.is_finite().then_some(value as i64)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    const TIME: LocalTime = LocalTime {
        year: 2023,
        month: 11,
        day: 14,
        hour: 22,
        minute: 13,
        second: 20,
    };

    #[test]
    fn every_call_is_unsupported_on_the_host() {
        assert_eq!(now(), Err(Error::Unsupported));
        assert_eq!(local_string(0), Err(Error::Unsupported));
        assert_eq!(local_time(0), Err(Error::Unsupported));
        assert_eq!(local_to_ms(TIME), Err(Error::Unsupported));
    }

    #[test]
    fn a_time_value_is_whole_milliseconds() {
        assert_eq!(whole_ms(1_700_000_000_000.0), Some(1_700_000_000_000));
        assert_eq!(whole_ms(-86_400_000.0), Some(-86_400_000));
        assert_eq!(whole_ms(0.0), Some(0));
        assert_eq!(whole_ms(8.64e15), Some(8_640_000_000_000_000));
    }

    #[test]
    fn an_invalid_date_has_no_milliseconds() {
        assert_eq!(whole_ms(f64::NAN), None);
        assert_eq!(whole_ms(f64::INFINITY), None);
        assert_eq!(whole_ms(f64::NEG_INFINITY), None);
    }
}
