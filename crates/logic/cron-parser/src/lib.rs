//! A five-field cron expression, as `main`'s `src/utils/cron-parser.ts` reads
//! it: the minute, hour, day of month, month and day of week, each a list of
//! values, ranges and steps. A day must match both its day of month and its
//! day of week, as `main` has it. The runs are counted in UTC.

mod field;
mod runs;

use field::{DAY_OF_MONTH, DAY_OF_WEEK, HOUR, MINUTE, MONTH, is_js_whitespace};

/// An expression that was read: the values each field holds, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    minutes: Vec<i64>,
    hours: Vec<i64>,
    days_of_month: Vec<i64>,
    months: Vec<i64>,
    days_of_week: Vec<i64>,
}

impl Schedule {
    /// Reads `expression`, or says which field is wrong, in `main`'s words.
    pub fn parse(expression: &str) -> Result<Self, String> {
        let trimmed = expression.trim_matches(is_js_whitespace);
        // `"".split(/\s+/)` is one empty field.
        let parts: Vec<&str> = if trimmed.is_empty() {
            vec![""]
        } else {
            trimmed
                .split(is_js_whitespace)
                .filter(|part| !part.is_empty())
                .collect()
        };
        let Ok(parts) = <[&str; 5]>::try_from(parts.as_slice()) else {
            return Err(format!("Expected 5 fields, got {}", parts.len()));
        };
        let [minute, hour, day, month, weekday] = parts;
        // Each is read in turn, so the first field that is wrong is the one named.
        Ok(Self {
            minutes: MINUTE.read(minute)?,
            hours: HOUR.read(hour)?,
            days_of_month: DAY_OF_MONTH.read(day)?,
            months: MONTH.read(month)?,
            days_of_week: DAY_OF_WEEK.read(weekday)?,
        })
    }

    /// The schedule in words: "At 09:00 on Mon, Tue".
    pub fn description(&self) -> String {
        let mut parts = Vec::new();
        parts.push(if self.minutes.len() == 60 && self.hours.len() == 24 {
            "Every minute".to_owned()
        } else if self.minutes.len() == 60 {
            format!("Every minute during hour {}", list(&self.hours, &HOUR))
        } else if self.hours.len() == 24 {
            format!("At minute {}", list(&self.minutes, &MINUTE))
        } else {
            let times: Vec<String> = self
                .hours
                .iter()
                .flat_map(|hour| {
                    self.minutes
                        .iter()
                        .map(move |minute| format!("{hour:02}:{minute:02}"))
                })
                .collect();
            format!("At {}", times.join(", "))
        });
        // A field that holds all its values is left out, so none of these
        // lists is ever "every …".
        if self.days_of_month.len() < 31 {
            parts.push(format!(
                "on day {} of the month",
                list(&self.days_of_month, &DAY_OF_MONTH)
            ));
        }
        if self.months.len() < 12 {
            parts.push(format!("in {}", list(&self.months, &MONTH)));
        }
        if self.days_of_week.len() < 7 {
            parts.push(format!("on {}", list(&self.days_of_week, &DAY_OF_WEEK)));
        }
        parts.join(" ")
    }

    /// The first `count` times from the next whole minute on that the schedule
    /// holds, as `YYYY-MM-DD HH:MM` in UTC, looking one year of minutes ahead of
    /// `now_ms` (milliseconds since the epoch) and no further.
    pub fn next_runs(&self, now_ms: i64, count: usize) -> Vec<String> {
        runs::next_runs(self, now_ms, count)
    }
}

/// The values of a field as `main` words them: its names, or its numbers.
fn list(values: &[i64], meta: &field::Field) -> String {
    let words: Vec<String> = values
        .iter()
        .map(|&value| {
            usize::try_from(value)
                .ok()
                .and_then(|index| meta.names.get(index))
                .map_or_else(|| value.to_string(), |name| (*name).to_owned())
        })
        .collect();
    words.join(", ")
}

#[cfg(test)]
mod tests;
