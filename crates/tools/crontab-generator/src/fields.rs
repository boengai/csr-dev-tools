//! The five fields and what each takes, `FIELDS` in `CrontabGenerator.tsx`.

use logic_crontab::{Config, Field};

/// One field: its label, its range and, for the two that are chosen from
/// names, the names.
pub(crate) struct Meta {
    pub(crate) label: &'static str,
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) names: Option<&'static [&'static str]>,
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// In the order of the cron expression: the minute, hour, day of month, month
/// and day of week.
pub(crate) const FIELDS: [Meta; 5] = [
    Meta {
        label: "Minute",
        min: 0.0,
        max: 59.0,
        names: None,
    },
    Meta {
        label: "Hour",
        min: 0.0,
        max: 23.0,
        names: None,
    },
    Meta {
        label: "Day of Month",
        min: 1.0,
        max: 31.0,
        names: None,
    },
    Meta {
        label: "Month",
        min: 1.0,
        max: 12.0,
        names: Some(&MONTHS),
    },
    Meta {
        label: "Day of Week",
        min: 0.0,
        max: 6.0,
        names: Some(&WEEKDAYS),
    },
];

impl Meta {
    /// The value of the name at `place`: the months count from 1, and the days
    /// of the week from Sunday at 0.
    pub(crate) fn value_of(&self, place: usize) -> f64 {
        #[expect(clippy::cast_precision_loss, reason = "a place is under a dozen")]
        let place = place as f64;
        self.min + place
    }
}

/// The field at `index` of [`FIELDS`] in a config.
pub(crate) fn field_mut(config: &mut Config, index: usize) -> &mut Field {
    match index {
        0 => &mut config.minute,
        1 => &mut config.hour,
        2 => &mut config.day_of_month,
        3 => &mut config.month,
        _ => &mut config.day_of_week,
    }
}

/// The field at `index` of [`FIELDS`] in a config.
pub(crate) fn field_ref(config: &Config, index: usize) -> &Field {
    match index {
        0 => &config.minute,
        1 => &config.hour,
        2 => &config.day_of_month,
        3 => &config.month,
        _ => &config.day_of_week,
    }
}
