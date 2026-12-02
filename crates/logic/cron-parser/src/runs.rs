//! The times a schedule holds, one day at a time: `getNextRuns` in `main`
//! tries every minute for a year, and so finds the same times in the same order.

use std::iter::successors;

use crate::Schedule;

const MINUTES_PER_DAY: i64 = 1_440;
const MS_PER_MINUTE: i64 = 60_000;
/// A year of minutes, how far `main` looks.
const LOOKAHEAD_MINUTES: i64 = 525_600;
/// The days that span reaches into, from the one `now` is in: 365 of them if it
/// starts at midnight, and the 366th if it does not.
const DAYS_IN_WINDOW: usize = 366;
/// Days in a span of 400 years, which the Gregorian calendar repeats after.
const DAYS_PER_400_YEARS: i64 = 146_097;

/// A day of the calendar, and the weekday it falls on (0 is Sunday).
#[derive(Clone, Copy)]
struct Date {
    year: i64,
    month: i64,
    day: i64,
    weekday: i64,
}

impl Date {
    /// The day `days` after 1970-01-01.
    fn from_epoch_days(days: i64) -> Self {
        // The calendar's leap years repeat every 400 years, from 1970 on as
        // from any year, so the year is found within 400 steps and the month
        // within 12.
        let mut year = 1970 + 400 * days.div_euclid(DAYS_PER_400_YEARS);
        let mut left = days.rem_euclid(DAYS_PER_400_YEARS);
        for _ in 0..400 {
            if left < days_in_year(year) {
                break;
            }
            left -= days_in_year(year);
            year += 1;
        }
        let mut month = 1;
        for _ in 1..12 {
            if left < days_in_month(year, month) {
                break;
            }
            left -= days_in_month(year, month);
            month += 1;
        }
        Self {
            year,
            month,
            day: left + 1,
            // 1970-01-01 was a Thursday.
            weekday: (days + 4).rem_euclid(7),
        }
    }

    fn tomorrow(self) -> Self {
        let weekday = (self.weekday + 1) % 7;
        if self.day < days_in_month(self.year, self.month) {
            Self {
                day: self.day + 1,
                weekday,
                ..self
            }
        } else if self.month < 12 {
            Self {
                month: self.month + 1,
                day: 1,
                weekday,
                ..self
            }
        } else {
            Self {
                year: self.year + 1,
                month: 1,
                day: 1,
                weekday,
            }
        }
    }
}

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_year(year: i64) -> i64 {
    if is_leap(year) { 366 } else { 365 }
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub(crate) fn next_runs(schedule: &Schedule, now_ms: i64, count: usize) -> Vec<String> {
    // From the minute after the one `now` is in, to a year of minutes on.
    let first = now_ms.div_euclid(MS_PER_MINUTE) + 1;
    let window = first..first + LOOKAHEAD_MINUTES;
    let first_day = first.div_euclid(MINUTES_PER_DAY);
    let days = successors(Some(Date::from_epoch_days(first_day)), |day| {
        Some(day.tomorrow())
    });
    days.zip(first_day..)
        .take(DAYS_IN_WINDOW)
        .filter(|(day, _)| {
            schedule.months.contains(&day.month)
                && schedule.days_of_month.contains(&day.day)
                && schedule.days_of_week.contains(&day.weekday)
        })
        .flat_map(|(day, number)| {
            let midnight = number * MINUTES_PER_DAY;
            schedule.hours.iter().flat_map(move |hour| {
                schedule
                    .minutes
                    .iter()
                    .map(move |minute| (day, midnight + hour * 60 + minute))
            })
        })
        .filter(|(_, minute)| window.contains(minute))
        .take(count)
        .map(|(day, minute)| {
            let in_day = minute.rem_euclid(MINUTES_PER_DAY);
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}",
                day.year,
                day.month,
                day.day,
                in_day / 60,
                in_day % 60,
            )
        })
        .collect()
}
