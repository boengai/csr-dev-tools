//! The browser's `Intl`, asked about a named time zone: the zones it knows, the
//! page's own zone, and what a zone calls a moment, as `main`'s
//! `src/utils/timezone-converter.ts` asks it. A zone's rules, its short name
//! and its offset are the browser's ICU data, so a Tool that shows them asks the
//! browser (ADR-0033 §5), and its logic takes the answers through a trait. No
//! zone list is compiled in.

use crate::Error;
use crate::date::LocalTime;

/// What a zone calls a moment besides its clock, in `en-US`: the short name
/// (`EST`, or `GMT+9` where the browser has no abbreviation) and the long
/// offset (`GMT-05:00`, or `GMT` at zero).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneName {
    pub abbreviation: String,
    pub offset: String,
}

/// `Intl.supportedValuesOf('timeZone')`: the zones the browser knows, in the
/// order it gives them. A browser without that function is
/// [`Error::Unsupported`], and so is the host.
pub fn supported_time_zones() -> Result<Vec<String>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::supported_time_zones()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::Unsupported)
    }
}

/// `Intl.DateTimeFormat().resolvedOptions().timeZone`: the page's time zone.
pub fn local_time_zone() -> Result<String, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(browser::local_time_zone())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::Unsupported)
    }
}

/// The year, month, day, hour, minute and second of `ms` in `zone`, as
/// `Intl.DateTimeFormat('en-US', { timeZone: zone, … }).formatToParts` gives
/// them, with the hours from 0 to 23. `None` for a zone the browser does not
/// know (it throws a `RangeError`), for a time `Date` cannot hold, and for one
/// whose year is before the year 1, which a [`LocalTime`] cannot say.
pub fn zone_time(zone: &str, ms: i64) -> Result<Option<LocalTime>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(browser::zone_time(zone, ms))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (zone, ms);
        Err(Error::Unsupported)
    }
}

/// What `zone` calls `ms`: its short name and its long offset. `None` for a zone
/// the browser does not know, and for a time `Date` cannot hold.
pub fn zone_name(zone: &str, ms: i64) -> Result<Option<ZoneName>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(browser::zone_name(zone, ms))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (zone, ms);
        Err(Error::Unsupported)
    }
}

/// One part of a formatted date: `formatToParts`' `type` and `value`.
#[cfg(any(target_arch = "wasm32", test))]
type Part = (String, String);

/// The value of the part of `kind`, if the format has one.
#[cfg(any(target_arch = "wasm32", test))]
fn part_of<'a>(parts: &'a [Part], kind: &str) -> Option<&'a str> {
    parts
        .iter()
        .find(|(name, _)| name == kind)
        .map(|(_, value)| value.as_str())
}

/// The number in the part of `kind`, which is 0 where the format has none or it
/// is no number, as `main` reads it.
#[cfg(any(target_arch = "wasm32", test))]
fn number_of(parts: &[Part], kind: &str) -> u32 {
    part_of(parts, kind)
        .and_then(|value| value.parse().ok())
        .unwrap_or_default()
}

/// The clock the parts of `zone_time`'s format read, or `None` for a year
/// before the year 1: the year part counts back from 1 BC, so the era says
/// which side of it the clock is on.
#[cfg(any(target_arch = "wasm32", test))]
fn time_of(parts: &[Part]) -> Option<LocalTime> {
    if part_of(parts, "era") == Some("BC") {
        return None;
    }
    Some(LocalTime {
        year: number_of(parts, "year"),
        month: number_of(parts, "month"),
        day: number_of(parts, "day"),
        hour: number_of(parts, "hour"),
        minute: number_of(parts, "minute"),
        second: number_of(parts, "second"),
    })
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use js_sys::{Array, Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};

    use super::{Part, ZoneName, part_of, time_of};
    use crate::Error;
    use crate::date::{LocalTime, at};

    /// What `zone_time` formats: every field of the clock, on a 24-hour clock
    /// that has no hour 24 (`hour12: false` gives "24" at midnight in some
    /// engines, which `main` reads as the next day).
    const CLOCK: [(&str, &str); 8] = [
        ("day", "2-digit"),
        ("era", "short"),
        ("hour", "2-digit"),
        ("hourCycle", "h23"),
        ("minute", "2-digit"),
        ("month", "2-digit"),
        ("second", "2-digit"),
        ("year", "numeric"),
    ];

    pub(super) fn supported_time_zones() -> Result<Vec<String>, Error> {
        let intl = intl()?;
        let supported: Function = Reflect::get(&intl, &"supportedValuesOf".into())
            .ok()
            .and_then(|function| function.dyn_into().ok())
            .ok_or(Error::Unsupported)?;
        let zones = supported
            .call1(&intl, &"timeZone".into())
            .map_err(Error::thrown("Intl.supportedValuesOf"))?;
        Ok(Array::from(&zones)
            .iter()
            .filter_map(|zone| zone.as_string())
            .collect())
    }

    pub(super) fn local_time_zone() -> String {
        let format = js_sys::Intl::DateTimeFormat::new(&Array::new(), &Object::new());
        Reflect::get(&format.resolved_options(), &"timeZone".into())
            .ok()
            .and_then(|zone| zone.as_string())
            .unwrap_or_default()
    }

    pub(super) fn zone_time(zone: &str, ms: i64) -> Option<LocalTime> {
        parts(zone, &CLOCK, ms).and_then(|parts| time_of(&parts))
    }

    pub(super) fn zone_name(zone: &str, ms: i64) -> Option<ZoneName> {
        let short = parts(zone, &[("timeZoneName", "short")], ms)?;
        let long = parts(zone, &[("timeZoneName", "longOffset")], ms)?;
        Some(ZoneName {
            abbreviation: part_of(&short, "timeZoneName")
                .unwrap_or_default()
                .to_owned(),
            offset: part_of(&long, "timeZoneName").unwrap_or("GMT").to_owned(),
        })
    }

    /// `new Intl.DateTimeFormat('en-US', { timeZone: zone, …options }).formatToParts(new
    /// Date(ms))`, or `None` where the browser throws: for a zone it does not
    /// know, and for a time `Date` cannot hold.
    fn parts(zone: &str, options: &[(&str, &str)], ms: i64) -> Option<Vec<Part>> {
        let bag = Object::new();
        for (name, value) in std::iter::once(&("timeZone", zone)).chain(options) {
            Reflect::set(&bag, &JsValue::from_str(name), &JsValue::from_str(value)).ok()?;
        }
        let arguments = Array::of2(&"en-US".into(), &bag);
        let constructor: Function = Reflect::get(&intl().ok()?, &"DateTimeFormat".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let format = Reflect::construct(&constructor, &arguments).ok()?;
        let to_parts: Function = Reflect::get(&format, &"formatToParts".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let parts = to_parts.call1(&format, &at(ms)).ok()?;
        Some(
            Array::from(&parts)
                .iter()
                .filter_map(|part| Some((text(&part, "type")?, text(&part, "value")?)))
                .collect(),
        )
    }

    fn text(part: &JsValue, name: &str) -> Option<String> {
        Reflect::get(part, &JsValue::from_str(name))
            .ok()?
            .as_string()
    }

    fn intl() -> Result<JsValue, Error> {
        Reflect::get(&js_sys::global(), &"Intl".into()).map_err(|_| Error::Unsupported)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn parts(list: &[(&str, &str)]) -> Vec<Part> {
        list.iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn every_call_is_unsupported_on_the_host() {
        assert_eq!(supported_time_zones(), Err(Error::Unsupported));
        assert_eq!(local_time_zone(), Err(Error::Unsupported));
        assert_eq!(zone_time("UTC", 0), Err(Error::Unsupported));
        assert_eq!(zone_name("UTC", 0), Err(Error::Unsupported));
    }

    /// The parts `formatToParts` gave in Node 24 for 2024-01-15 21:05:09 in
    /// Tokyo, literals between them.
    #[test]
    fn the_clock_is_read_from_its_parts() {
        let tokyo = parts(&[
            ("month", "01"),
            ("literal", "/"),
            ("day", "15"),
            ("literal", "/"),
            ("year", "2024"),
            ("literal", ", "),
            ("hour", "21"),
            ("literal", ":"),
            ("minute", "05"),
            ("literal", ":"),
            ("second", "09"),
        ]);
        assert_eq!(
            time_of(&tokyo),
            Some(LocalTime {
                year: 2024,
                month: 1,
                day: 15,
                hour: 21,
                minute: 5,
                second: 9
            })
        );
    }

    /// `Number(parts.find(…)?.value ?? '0')`: a part the format lacks is 0.
    #[test]
    fn a_missing_part_reads_as_zero() {
        let clock = time_of(&parts(&[("year", "99"), ("month", "12")])).unwrap();
        assert_eq!((clock.year, clock.month, clock.day), (99, 12, 0));
        assert_eq!((clock.hour, clock.minute, clock.second), (0, 0, 0));
    }

    /// The year part is 1 for both 1 AD and 1 BC; the era tells them apart, and
    /// a `LocalTime` has no year before the year 1.
    #[test]
    fn a_year_before_the_common_era_has_no_clock() {
        let bc = parts(&[("year", "1"), ("era", "BC"), ("month", "12")]);
        assert_eq!(time_of(&bc), None);
        let ad = parts(&[("year", "1"), ("era", "AD"), ("month", "12")]);
        assert_eq!(time_of(&ad).map(|clock| clock.year), Some(1));
    }

    #[test]
    fn a_part_is_found_by_its_type() {
        let list = parts(&[("month", "7"), ("timeZoneName", "GMT+9")]);
        assert_eq!(part_of(&list, "timeZoneName"), Some("GMT+9"));
        assert_eq!(part_of(&list, "year"), None);
    }
}
