//! Crontab Generator's logic: the five-field expression built from the choices
//! made for each field (`main`'s `src/utils/crontab.ts`), and what the field
//! editors do to those choices (`CrontabGenerator.tsx`). What an expression
//! means, and when it next runs, is `logic-cron-parser`'s.

mod editor;
mod number;

use logic_cron_parser::Schedule;
use serde::{Deserialize, Serialize};

use self::number::js_text;

/// How a field is chosen.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    #[default]
    Every,
    Interval,
    Range,
    Specific,
}

/// One field's choice, `main`'s `CronFieldConfig`. What a mode does not use is
/// left as it was: switching modes clears it (`Field::with_mode`), and an edit
/// keeps the rest. Its parts are saved in the order of the persistence golden.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub mode: Mode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_start: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_end: Option<f64>,
}

/// The five fields' choices, `main`'s `CrontabConfig`, in the order `main`
/// saves them.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub day_of_month: Field,
    pub day_of_week: Field,
    pub hour: Field,
    pub minute: Field,
    pub month: Field,
}

impl Field {
    /// `buildField`: the field as cron writes it. A choice that says nothing
    /// (no values, a range backwards, no interval) is `*`.
    fn text(&self) -> String {
        match self.mode {
            Mode::Every => "*".to_owned(),
            Mode::Specific => match self.values.as_deref() {
                Some(values) if !values.is_empty() => {
                    let mut sorted = values.to_vec();
                    sorted.sort_by(f64::total_cmp);
                    sorted
                        .into_iter()
                        .map(js_text)
                        .collect::<Vec<_>>()
                        .join(",")
                }
                _ => "*".to_owned(),
            },
            Mode::Range => match (self.range_start, self.range_end) {
                (Some(start), Some(end)) if start <= end => {
                    format!("{}-{}", js_text(start), js_text(end))
                }
                _ => "*".to_owned(),
            },
            Mode::Interval => match self.interval {
                Some(interval) if interval > 0.0 => format!("*/{}", js_text(interval)),
                _ => "*".to_owned(),
            },
        }
    }
}

impl Config {
    /// `buildCronExpression`: minute, hour, day of month, month, day of week.
    pub fn expression(&self) -> String {
        [
            &self.minute,
            &self.hour,
            &self.day_of_month,
            &self.month,
            &self.day_of_week,
        ]
        .map(Field::text)
        .join(" ")
    }
}

/// `describeCron`: the expression in words, or "Invalid expression".
pub fn describe(expression: &str) -> String {
    Schedule::parse(expression)
        .map_or_else(|_| "Invalid expression".to_owned(), |s| s.description())
}

/// `getNextRuns`: the first `count` times the expression runs after `now_ms`
/// (milliseconds since the epoch), as `YYYY-MM-DD HH:MM` in UTC. An invalid
/// expression has none.
pub fn next_runs(expression: &str, now_ms: i64, count: usize) -> Vec<String> {
    Schedule::parse(expression).map_or_else(|_| Vec::new(), |s| s.next_runs(now_ms, count))
}

#[cfg(test)]
mod tests;
