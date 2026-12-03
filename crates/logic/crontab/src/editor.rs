//! What each field's editor does to its choice, `FieldEditor` in `main`'s
//! `CrontabGenerator.tsx`. `min` and `max` are the field's own range, and
//! `first` is whether it is the first field (the minute).

use std::cmp::Ordering;

use crate::number::{is_number, js_text, parse_int};
use crate::{Field, Mode};

impl Field {
    /// A mode button: the field in `mode`, with the starting choice that mode
    /// has and nothing of the one before. An interval starts at 5 for the
    /// minute and 1 for any other field.
    #[must_use]
    pub fn with_mode(mode: Mode, min: f64, max: f64, first: bool) -> Self {
        let none = Self {
            mode,
            ..Self::default()
        };
        match mode {
            Mode::Specific => Self {
                values: Some(Vec::new()),
                ..none
            },
            Mode::Range => Self {
                range_start: Some(min),
                range_end: Some(max),
                ..none
            },
            Mode::Interval => Self {
                interval: Some(if first { 5.0 } else { 1.0 }),
                ..none
            },
            Mode::Every => none,
        }
    }

    /// A value's button (the months and the days of the week): on if it was
    /// off, off if it was on. It is added at the end, and the expression sorts.
    pub fn toggle(&mut self, value: f64) {
        let mut values = self.values.take().unwrap_or_default();
        if values.contains(&value) {
            values.retain(|held| held.partial_cmp(&value) != Some(Ordering::Equal));
        } else {
            values.push(value);
        }
        self.values = Some(values);
    }

    /// The text box of the values (the minute, the hour and the day of the
    /// month): the numbers in a comma-separated text that are in `min..=max`,
    /// each as `parseInt` reads it. Anything else in it is dropped.
    pub fn type_values(&mut self, text: &str, min: f64, max: f64) {
        self.values = Some(
            text.split(',')
                .filter_map(parse_int)
                .filter(|value| (min..=max).contains(value))
                .collect(),
        );
    }

    /// The text box of the values as it is shown.
    pub fn values_text(&self) -> String {
        let values = self.values.as_deref().unwrap_or_default();
        values
            .iter()
            .map(|value| js_text(*value))
            .collect::<Vec<_>>()
            .join(",")
    }

    /// The start of a range, from its number box: what `parseInt` reads, or
    /// `min` where it reads nothing or 0. A text that is no number changes
    /// nothing.
    pub fn type_range_start(&mut self, text: &str, min: f64) {
        if is_number(text) {
            self.range_start = Some(whole(text).unwrap_or(min));
        }
    }

    /// The end of a range: as [`Field::type_range_start`], with `max` for what
    /// reads as nothing or 0.
    pub fn type_range_end(&mut self, text: &str, max: f64) {
        if is_number(text) {
            self.range_end = Some(whole(text).unwrap_or(max));
        }
    }

    /// The interval, from its number box: what `parseInt` reads, or 1 where it
    /// reads nothing or 0.
    pub fn type_interval(&mut self, text: &str) {
        if is_number(text) {
            self.interval = Some(whole(text).unwrap_or(1.0));
        }
    }

    /// The start of the range as its number box shows it.
    pub fn range_start_text(&self, min: f64) -> String {
        js_text(self.range_start.unwrap_or(min))
    }

    /// The end of the range as its number box shows it.
    pub fn range_end_text(&self, max: f64) -> String {
        js_text(self.range_end.unwrap_or(max))
    }

    /// The interval as its number box shows it.
    pub fn interval_text(&self) -> String {
        js_text(self.interval.unwrap_or(1.0))
    }

    /// Whether `value` is one of the values chosen.
    pub fn has(&self, value: f64) -> bool {
        self.values.as_deref().unwrap_or_default().contains(&value)
    }
}

/// `parseInt(text, 10) || fallback`'s left side: the number, unless it is NaN
/// or 0.
fn whole(text: &str) -> Option<f64> {
    parse_int(text).filter(|number| *number != 0.0)
}
