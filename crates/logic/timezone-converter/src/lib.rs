//! Timezone Converter, `main`'s `src/utils/timezone-converter.ts` and the
//! helpers of `TimezoneConverter.tsx`: a date and time read in a time zone, the
//! same moment in other zones, and the list of zones a person searches.
//!
//! What a zone calls a moment (its clock, its short name, its offset) is the
//! browser's ICU data (ADR-0033 §5), so it comes through a [`Zones`], which the
//! Tool backs with the platform layer. No zone list or rule is compiled in.

mod compute;
mod convert;
mod index;

pub use logic_unix_timestamp::Local;

pub use self::compute::{
    DEFAULT_TARGETS, INVALID, Row, city_of, compute, format_now, initial_targets, now_text,
};
pub use self::convert::{Conversion, convert, parse_date_time, parse_date_time_at};
pub use self::index::{Entry, build_index, matches, parse_offset_to_minutes, search, zone_list};

/// What a zone calls a moment, in `en-US`: the short name (`EST`, or `GMT+9`
/// where the browser has no abbreviation) and the long offset (`GMT-05:00`,
/// `GMT` at zero).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub abbreviation: String,
    pub offset: String,
}

/// The browser's time zones. Each answer is `None` for a zone it does not
/// know, which `main` meets as a `RangeError`.
pub trait Zones {
    /// The clock of `ms` in `zone`, the hours from 0 to 23.
    fn time(&self, zone: &str, ms: i64) -> Option<Local>;
    /// What `zone` calls `ms`.
    fn name(&self, zone: &str, ms: i64) -> Option<Name>;
}

/// Why `zone` has no clock at `ms`: it is a zone the browser does not know,
/// which `main` shows as the browser words it, or it knows the moment as a time
/// before the year 1, which a clock here cannot say (`main` shows a positive
/// year there, wrongly).
pub(crate) fn no_clock(zone: &str, ms: i64, zones: &impl Zones) -> String {
    if zones.name(zone, ms).is_some() {
        format!("{zone} has no clock before the year 1")
    } else {
        format!("Invalid time zone specified: {zone}")
    }
}

#[cfg(test)]
mod tests;
