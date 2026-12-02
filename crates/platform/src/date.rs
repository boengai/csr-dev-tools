//! The browser's `Date`: the current time and the time as the page's time zone
//! reads it, as `main`'s `TimeUnixTimestamp.tsx` calls it. What a zone calls a
//! moment (its offset, its long name, where daylight saving starts) is the
//! browser's own data, so a Tool that shows it asks the browser (ADR-0033 §5),
//! and its logic takes what it needs as a value or a closure.

use crate::Error;

/// A moment as the page's time zone reads it: the fields `Date`'s local
/// getters give, and the ones its `new Date(year, month, …)` takes. The year
/// is not negative: no moment before the year 0 can be read or asked for (see
/// [`local_time`]).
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

/// The earliest moment [`local_time`] reads: the first of January of the year 0
/// in UTC, and a day on, so that no zone's offset puts its local year before
/// 0. Years `getFullYear` says as negative are not a `u32`.
#[cfg(any(target_arch = "wasm32", test))]
const EARLIEST_MS: i64 = -62_167_219_200_000 + 86_400_000;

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
/// hold, and for one before the year 0, whose year a [`LocalTime`] cannot say.
pub fn local_time(ms: i64) -> Result<Option<LocalTime>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let date = at(ms);
        if date.get_time().is_nan() || ms < EARLIEST_MS {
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
/// epoch, or `None` for a time `Date` calls invalid. The fields go to `Date`
/// as they are: one outside its range rolls over into the next, and a year from
/// 0 to 99 is 1900 to 1999, as they do there. A local time that does not exist
/// (the hour a clock skips) or exists twice is the one `Date` picks.
pub fn local_to_ms(time: LocalTime) -> Result<Option<i64>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(from_fields(time).and_then(|date| whole_ms(date.get_time())))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = time;
        Err(Error::Unsupported)
    }
}

/// `new Date(year, month - 1, day, hour, minute, second)`, called with the
/// fields as numbers. `js-sys`'s own constructor takes `i32`, which clamps a
/// field that large and so changes the moment it names.
#[cfg(target_arch = "wasm32")]
fn from_fields(time: LocalTime) -> Option<js_sys::Date> {
    use wasm_bindgen::JsCast;
    let constructor = js_sys::Date::new_0().constructor();
    let arguments = js_sys::Array::new();
    for field in [
        f64::from(time.year),
        f64::from(time.month) - 1.0,
        f64::from(time.day),
        f64::from(time.hour),
        f64::from(time.minute),
        f64::from(time.second),
    ] {
        arguments.push(&wasm_bindgen::JsValue::from_f64(field));
    }
    js_sys::Reflect::construct(&constructor, &arguments)
        .ok()?
        .dyn_into()
        .ok()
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

    /// 719,528 days from 0000-01-01 to the epoch, and a day on.
    #[test]
    fn the_earliest_moment_read_is_a_day_after_the_year_0_began() {
        assert_eq!(EARLIEST_MS, (-719_528 + 1) * 86_400_000);
    }

    #[test]
    fn an_invalid_date_has_no_milliseconds() {
        assert_eq!(whole_ms(f64::NAN), None);
        assert_eq!(whole_ms(f64::INFINITY), None);
        assert_eq!(whole_ms(f64::NEG_INFINITY), None);
    }
}
