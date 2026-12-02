//! The browser's time zones and clock, as the logic asks for them. Where there
//! is none (the native tests) it answers nothing.

use logic_timezone_converter::{Local, Name, Zones, format_now};

/// The browser's `Intl`, through the platform layer.
pub(super) struct Browser;

impl Zones for Browser {
    fn time(&self, zone: &str, ms: i64) -> Option<Local> {
        let clock = platform::intl::zone_time(zone, ms).ok()??;
        Some(Local {
            year: clock.year,
            month: clock.month,
            day: clock.day,
            hour: clock.hour,
            minute: clock.minute,
            second: clock.second,
        })
    }

    fn name(&self, zone: &str, ms: i64) -> Option<Name> {
        let name = platform::intl::zone_name(zone, ms).ok()??;
        Some(Name {
            abbreviation: name.abbreviation,
            offset: name.offset,
        })
    }
}

/// The page's time zone, which is UTC where there is no browser to ask.
pub(super) fn local_zone() -> String {
    platform::intl::local_time_zone().unwrap_or_else(|_| "UTC".to_owned())
}

/// What Now writes into the source: the current time as `zone`, the source zone
/// the source is read in, reads it. There is none where there is no clock or
/// the zone is not one the browser knows, and the source stays as it is.
pub(super) fn now(zone: &str) -> Option<String> {
    let clock = platform::intl::zone_time(zone, platform::date::now().ok()?).ok()??;
    Some(format_now(Local {
        year: clock.year,
        month: clock.month,
        day: clock.day,
        hour: clock.hour,
        minute: clock.minute,
        second: clock.second,
    }))
}
