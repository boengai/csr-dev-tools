//! The cases of `main`'s `src/utils/cron-parser.spec.ts`, and what the corpus
//! cannot say: the reading of each part and the edges of a run.

mod javascript;

use crate::Schedule;

fn parse(expression: &str) -> Schedule {
    Schedule::parse(expression).expect("a valid expression")
}

fn error(expression: &str) -> String {
    Schedule::parse(expression).expect_err("an invalid expression")
}

/// No runs.
const NONE: [&str; 0] = [];

/// 2023-11-14 22:13:20 UTC, a Tuesday.
const NOW: i64 = 1_700_000_000_000;

#[test]
fn parses_every_minute() {
    let schedule = parse("* * * * *");
    assert!(schedule.description().contains("Every minute"));
    assert_eq!(schedule.next_runs(NOW, 5).len(), 5);
}

#[test]
fn parses_daily_at_midnight() {
    assert!(parse("0 0 * * *").description().contains("00:00"));
}

#[test]
fn parses_weekdays_at_9_am() {
    let description = parse("0 9 * * 1-5").description();
    assert!(description.contains("09:00"));
    assert!(description.contains("Mon"));
}

#[test]
fn parses_step_values() {
    assert!(parse("*/15 * * * *").description().contains("minute"));
}

#[test]
fn parses_specific_months() {
    let description = parse("0 0 1 1,6 *").description();
    assert!(description.contains("Jan"));
    assert!(description.contains("Jun"));
}

#[test]
fn returns_error_for_invalid_field_count() {
    assert!(error("* * *").contains("Expected 5 fields"));
}

#[test]
fn returns_error_for_invalid_minute_value() {
    assert!(error("60 * * * *").contains("minute"));
}

#[test]
fn returns_error_for_invalid_range() {
    assert!(error("5-2 * * * *").contains("minute"));
}

#[test]
fn rejects_a_range_with_more_than_two_bounds_instead_of_dropping_the_tail() {
    assert_eq!(error("* 1-2-3 * * *"), "Invalid hour field: \"1-2-3\"");
}

#[test]
fn returns_requested_number_of_next_runs() {
    assert_eq!(parse("* * * * *").next_runs(NOW, 10).len(), 10);
}

#[test]
fn handles_comma_separated_values() {
    let description = parse("0 8,12,18 * * *").description();
    for time in ["08:00", "12:00", "18:00"] {
        assert!(description.contains(time));
    }
}

#[test]
fn a_wrong_count_says_how_many_there_are() {
    assert_eq!(error("* * * *"), "Expected 5 fields, got 4");
    assert_eq!(error("* * * * * *"), "Expected 5 fields, got 6");
    assert_eq!(error("*"), "Expected 5 fields, got 1");
    assert_eq!(error(""), "Expected 5 fields, got 1");
}

#[test]
fn the_first_wrong_field_is_the_one_named() {
    assert_eq!(error("* 24 32 13 7"), "Invalid hour field: \"24\"");
    assert_eq!(error("* * 32 13 7"), "Invalid day of month field: \"32\"");
    assert_eq!(error("* * * 13 7"), "Invalid month field: \"13\"");
    assert_eq!(error("* * * * 7"), "Invalid day of week field: \"7\"");
}

#[test]
fn fields_are_split_on_any_run_of_whitespace() {
    assert_eq!(
        parse("  *\t*\u{a0}\u{a0}*\n*\u{feff}*  "),
        parse("* * * * *")
    );
    assert!(Schedule::parse("*\u{85}*\u{85}*\u{85}*\u{85}*").is_err());
}

#[test]
fn a_part_is_a_star_a_number_or_a_range_with_a_step() {
    let minutes = |text: &str| parse(&format!("{text} * * * *")).minutes;
    assert_eq!(minutes("*/20"), [0, 20, 40]);
    assert_eq!(minutes("5/20"), [5, 25, 45]);
    assert_eq!(minutes("10-20/5"), [10, 15, 20]);
    assert_eq!(minutes("7"), [7]);
    assert_eq!(minutes("3,1,3,2"), [1, 2, 3]);
    assert_eq!(minutes("0-2,1-4"), [0, 1, 2, 3, 4]);
    assert_eq!(minutes("*/59"), [0, 59]);
    assert_eq!(minutes("*/99999999999999999999999"), [0]);
}

#[test]
fn a_number_is_read_as_parse_int_reads_it() {
    let minutes = |text: &str| Schedule::parse(&format!("{text} * * * *")).map(|s| s.minutes);
    assert_eq!(minutes("+5"), Ok(vec![5]));
    assert_eq!(minutes("05"), Ok(vec![5]));
    assert_eq!(minutes("5abc"), Ok(vec![5]));
    assert_eq!(minutes("5.9"), Ok(vec![5]));
    assert_eq!(minutes("1+1"), Ok(vec![1]));
    assert_eq!(minutes("1-+5"), Ok((1..=5).collect()));
    assert!(minutes("+").is_err());
    assert!(minutes("abc").is_err());
    assert!(minutes("99999999999999999999999").is_err());
    assert_eq!(minutes("000000000000000000000000000000005"), Ok(vec![5]));
}

#[test]
fn a_step_is_digits_after_the_last_slash() {
    let minutes = |text: &str| Schedule::parse(&format!("{text} * * * *")).map(|s| s.minutes);
    assert!(minutes("*/0").is_err());
    assert!(minutes("5/0").is_err());
    assert!(minutes("*/").is_err());
    assert!(minutes("/5").is_err());
    assert!(minutes("*/-1").is_err());
    assert!(minutes("*/+5").is_err());
    assert!(minutes("*/5/").is_err());
    // The range is "1/2" and the step 3, and "1/2" reads as 1.
    assert_eq!(
        minutes("1/2/3"),
        Ok(vec![
            1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58
        ])
    );
}

#[test]
fn a_range_is_two_bounds_in_order_inside_the_field() {
    let hours = |text: &str| Schedule::parse(&format!("* {text} * * *")).map(|s| s.hours);
    assert_eq!(hours("22-23"), Ok(vec![22, 23]));
    assert_eq!(hours("5-5"), Ok(vec![5]));
    assert!(hours("23-22").is_err());
    assert!(hours("1-24").is_err());
    assert!(hours("1-").is_err());
    assert!(hours("-1").is_err());
    assert!(hours("1--2").is_err());
    assert!(hours("*-5").is_err());
    let days = |text: &str| Schedule::parse(&format!("* * {text} * *")).map(|s| s.days_of_month);
    assert!(days("0").is_err());
    assert!(days("0-3").is_err());
    assert_eq!(days("1-3"), Ok(vec![1, 2, 3]));
    assert!(days("32").is_err());
    let weekdays = |text: &str| Schedule::parse(&format!("* * * * {text}")).map(|s| s.days_of_week);
    assert_eq!(weekdays("0"), Ok(vec![0]));
    assert!(weekdays("7").is_err());
    let months = |text: &str| Schedule::parse(&format!("* * * {text} *")).map(|s| s.months);
    assert!(months("0").is_err());
    assert_eq!(months("12"), Ok(vec![12]));
    assert!(months("13").is_err());
}

#[test]
fn the_description_tells_the_times_the_days_the_months_and_the_weekdays() {
    let said = |text: &str| parse(text).description();
    assert_eq!(said("* * * * *"), "Every minute");
    assert_eq!(said("* 9,10 * * *"), "Every minute during hour 9, 10");
    assert_eq!(said("5,10 * * * *"), "At minute 5, 10");
    assert_eq!(said("0,30 9,17 * * *"), "At 09:00, 09:30, 17:00, 17:30");
    assert_eq!(
        said("0 0 1,15 1,12 0,6"),
        "At 00:00 on day 1, 15 of the month in Jan, Dec on Sun, Sat"
    );
    assert_eq!(
        said("0 0 1-30 * *"),
        "At 00:00 on day 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30 of the month"
    );
    assert_eq!(
        said("0 0 * 1-11 *"),
        "At 00:00 in Jan, Feb, Mar, Apr, May, Jun, Jul, Aug, Sep, Oct, Nov"
    );
    assert_eq!(
        said("0 0 * * 0-5"),
        "At 00:00 on Sun, Mon, Tue, Wed, Thu, Fri"
    );
    assert_eq!(said("0 0 * 1-12 0-6"), "At 00:00");
    assert_eq!(
        said("0-58 0-23 * * *"),
        format!(
            "At minute {}",
            (0..=58)
                .map(|m| m.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    );
    assert!(said("* 0-22 * * *").starts_with("Every minute during hour 0, 1"));
}

#[test]
fn runs_start_at_the_next_whole_minute() {
    // 22:13:20 is in the minute 22:13, so the first is 22:14.
    assert_eq!(
        parse("* * * * *").next_runs(NOW, 2),
        ["2023-11-14 22:14", "2023-11-14 22:15"]
    );
    // On a whole minute, that minute is gone too.
    assert_eq!(
        parse("* * * * *").next_runs(NOW - 20_000, 1),
        ["2023-11-14 22:14"]
    );
    // The last millisecond of a minute is still in it.
    assert_eq!(
        parse("* * * * *").next_runs(NOW - 20_001, 1),
        ["2023-11-14 22:13"]
    );
}

#[test]
fn runs_cross_the_end_of_a_day_a_month_and_a_year() {
    assert_eq!(
        parse("0 0 * * *").next_runs(NOW, 3),
        ["2023-11-15 00:00", "2023-11-16 00:00", "2023-11-17 00:00"]
    );
    assert_eq!(
        parse("30 23 * * *").next_runs(1_701_300_000_000, 2),
        ["2023-11-29 23:30", "2023-11-30 23:30"]
    );
    assert_eq!(
        parse("0 0 1 * *").next_runs(1_701_300_000_000, 3),
        ["2023-12-01 00:00", "2024-01-01 00:00", "2024-02-01 00:00"]
    );
}

#[test]
fn a_day_must_match_its_day_of_month_and_its_weekday() {
    // The 13th that is a Friday: 2024-09-13 is the only one in the year ahead
    // (2024-12-13 is the next, and is not).
    assert_eq!(parse("0 0 13 * 5").next_runs(NOW, 5), ["2024-09-13 00:00"]);
}

#[test]
fn a_leap_day_is_there_in_a_leap_year_only() {
    assert_eq!(parse("0 0 29 2 *").next_runs(NOW, 3), ["2024-02-29 00:00"]);
    // The next is in 2028.
    assert_eq!(parse("0 0 29 2 *").next_runs(1_709_251_199_999, 3), NONE);
}

#[test]
fn only_a_year_of_minutes_is_looked_at() {
    // Never: February has no 30th or 31st.
    assert_eq!(parse("0 0 31 2 *").next_runs(NOW, 10), NONE);
    assert_eq!(parse("0 0 30 2 *").next_runs(NOW, 10), NONE);
    // The first minute is 2023-11-14 22:14, and the last is 365 days on from
    // it, in 2024, which was a leap year: 2024-11-13 22:13.
    assert_eq!(
        parse("13 22 13 11 *").next_runs(NOW, 10),
        ["2024-11-13 22:13"]
    );
    assert_eq!(parse("14 22 13 11 *").next_runs(NOW, 10), NONE);
}

#[test]
fn no_count_no_runs() {
    assert_eq!(parse("* * * * *").next_runs(NOW, 0), NONE);
}

#[test]
fn a_clock_at_the_ends_of_the_range_does_not_stop_it() {
    let schedule = parse("* * * * *");
    assert_eq!(schedule.next_runs(i64::MIN, 1).len(), 1);
    assert_eq!(schedule.next_runs(i64::MAX / 2, 1).len(), 1);
}
