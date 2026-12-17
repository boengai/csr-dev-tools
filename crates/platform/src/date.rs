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

/// `new Date(ms).toLocaleString()`: the moment as the page's locale and time
/// zone write it ("11/14/2023, 10:13:20 PM" in `en-US`). A time `Date` cannot
/// hold, beyond 8.64 × 10¹⁵ ms either way, is "Invalid Date", as it is there.
pub fn locale_string(ms: i64) -> Result<String, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        locale_string_of(&at(ms))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ms;
        Err(Error::Unsupported)
    }
}

/// `toLocaleString()` called with no arguments: `js-sys`'s own binding takes a
/// locale as a string, and an empty one is a `RangeError`, where `undefined`
/// is the page's locale.
#[cfg(target_arch = "wasm32")]
fn locale_string_of(date: &js_sys::Date) -> Result<String, Error> {
    use wasm_bindgen::JsCast;
    let thrown = Error::thrown("Date.prototype.toLocaleString");
    let method: js_sys::Function = js_sys::Reflect::get(date, &"toLocaleString".into())
        .map_err(Error::thrown("Date.prototype.toLocaleString"))?
        .dyn_into()
        .map_err(Error::thrown("Date.prototype.toLocaleString"))?;
    let written = method.call0(date).map_err(thrown)?;
    written.as_string().ok_or(Error::Browser {
        call: "Date.prototype.toLocaleString",
        message: "gave no string".to_owned(),
    })
}

/// The year, month, day, hour, minute and second of `ms` in the page's time
/// zone (`getFullYear()` and the rest), or `None` for a time `Date` cannot
/// hold, and for one whose local year is before 0, which a [`LocalTime`] cannot say.
pub fn local_time(ms: i64) -> Result<Option<LocalTime>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let date = at(ms);
        let Some(year) = full_year(&date) else {
            return Ok(None);
        };
        Ok(Some(LocalTime {
            year,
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

/// `getFullYear()`, which `js-sys` types as a `u32` and so reads a year before 0
/// as 0: called as a number, so that it is `None` there, and for an invalid
/// `Date`.
#[cfg(target_arch = "wasm32")]
fn full_year(date: &js_sys::Date) -> Option<u32> {
    use wasm_bindgen::JsCast;
    let getter: js_sys::Function = js_sys::Reflect::get(date, &"getFullYear".into())
        .ok()?
        .dyn_into()
        .ok()?;
    year_of(getter.call0(date).ok()?.as_f64()?)
}

/// A year as `LocalTime` says it: `None` for one before 0, and for NaN.
#[cfg(any(target_arch = "wasm32", test))]
fn year_of(value: f64) -> Option<u32> {
    whole_ms(value).and_then(|year| u32::try_from(year).ok())
}

/// `new Date(ms)`.
#[cfg(target_arch = "wasm32")]
#[expect(
    clippy::cast_precision_loss,
    reason = "beyond 2^53 an `i64` loses digits, far past the 8.64e15 ms a `Date` holds, so it is invalid either way"
)]
pub(crate) fn at(ms: i64) -> js_sys::Date {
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
        assert_eq!(locale_string(0), Err(Error::Unsupported));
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
    fn a_year_before_0_is_none_and_year_0_is_not() {
        assert_eq!(year_of(0.0), Some(0));
        assert_eq!(year_of(1970.0), Some(1970));
        assert_eq!(year_of(275_760.0), Some(275_760));
        assert_eq!(year_of(-1.0), None);
        assert_eq!(year_of(f64::NAN), None);
    }

    #[test]
    fn an_invalid_date_has_no_milliseconds() {
        assert_eq!(whole_ms(f64::NAN), None);
        assert_eq!(whole_ms(f64::INFINITY), None);
        assert_eq!(whole_ms(f64::NEG_INFINITY), None);
    }
}
