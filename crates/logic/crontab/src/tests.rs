//! The cases of `main`'s `src/utils/crontab.spec.ts`, and what the corpus
//! cannot say: the editors' edits, and the shape the choices are saved in.

mod editor;
mod javascript;
mod numbers;

use crate::{Config, Field, Mode, describe, next_runs};

/// 2023-11-14 22:13:20 UTC, a Tuesday.
const NOW: i64 = 1_700_000_000_000;

fn field(mode: Mode) -> Field {
    Field {
        mode,
        ..Field::default()
    }
}

fn specific(values: &[f64]) -> Field {
    Field {
        values: Some(values.to_vec()),
        ..field(Mode::Specific)
    }
}

fn range(start: f64, end: f64) -> Field {
    Field {
        range_start: Some(start),
        range_end: Some(end),
        ..field(Mode::Range)
    }
}

fn interval(every: f64) -> Field {
    Field {
        interval: Some(every),
        ..field(Mode::Interval)
    }
}

// `buildCronExpression`

#[test]
fn produces_five_stars_for_an_all_wildcard_config() {
    assert_eq!(Config::default().expression(), "* * * * *");
}

#[test]
fn produces_specific_values_for_minute() {
    let config = Config {
        minute: specific(&[0.0, 30.0]),
        ..Config::default()
    };
    assert_eq!(config.expression(), "0,30 * * * *");
}

#[test]
fn produces_range_for_hour() {
    let config = Config {
        hour: range(9.0, 17.0),
        ..Config::default()
    };
    assert_eq!(config.expression(), "* 9-17 * * *");
}

#[test]
fn produces_interval_for_minute() {
    let config = Config {
        minute: interval(5.0),
        ..Config::default()
    };
    assert_eq!(config.expression(), "*/5 * * * *");
}

/// The values are sorted in the expression, not in the config.
#[test]
fn does_not_mutate_original_values_array() {
    let config = Config {
        minute: specific(&[30.0, 0.0, 15.0]),
        ..Config::default()
    };
    assert_eq!(config.expression(), "0,15,30 * * * *");
    assert_eq!(config.minute.values, Some(vec![30.0, 0.0, 15.0]));
}

#[test]
fn falls_back_to_a_star_when_range_start_exceeds_end() {
    let config = Config {
        hour: range(17.0, 9.0),
        ..Config::default()
    };
    assert_eq!(config.expression(), "* * * * *");
}

#[test]
fn handles_mixed_fields() {
    let config = Config {
        minute: specific(&[0.0]),
        hour: range(9.0, 17.0),
        day_of_week: specific(&[1.0, 2.0, 3.0, 4.0, 5.0]),
        ..Config::default()
    };
    assert_eq!(config.expression(), "0 9-17 * * 1,2,3,4,5");
}

/// The fields are written minute, hour, day of month, month, day of week,
/// whatever order they are declared in.
#[test]
fn writes_the_fields_in_cron_order() {
    let config = Config {
        minute: specific(&[1.0]),
        hour: specific(&[2.0]),
        day_of_month: specific(&[3.0]),
        month: specific(&[4.0]),
        day_of_week: specific(&[5.0]),
    };
    assert_eq!(config.expression(), "1 2 3 4 5");
}

/// A choice that says nothing is a star: no values, a part that is missing,
/// an interval that is not above zero.
#[test]
fn a_choice_that_says_nothing_is_a_star() {
    let star = |minute| Config {
        minute,
        ..Config::default()
    };
    assert_eq!(star(specific(&[])).expression(), "* * * * *");
    assert_eq!(star(field(Mode::Specific)).expression(), "* * * * *");
    assert_eq!(star(field(Mode::Range)).expression(), "* * * * *");
    let one_end = Field {
        range_start: Some(1.0),
        ..field(Mode::Range)
    };
    assert_eq!(star(one_end).expression(), "* * * * *");
    assert_eq!(star(field(Mode::Interval)).expression(), "* * * * *");
    assert_eq!(star(interval(0.0)).expression(), "* * * * *");
    assert_eq!(star(interval(-5.0)).expression(), "* * * * *");
    assert_eq!(star(interval(2.0)).expression(), "*/2 * * * *");
}

/// A range of one is a range, and its ends are held as they are.
#[test]
fn a_range_may_start_where_it_ends() {
    let config = Config {
        minute: range(5.0, 5.0),
        ..Config::default()
    };
    assert_eq!(config.expression(), "5-5 * * * *");
}

/// What a mode does not use is not written, and a mode that is not chosen
/// leaves the others' parts where they were.
#[test]
fn only_the_chosen_mode_is_written() {
    let every = Field {
        values: Some(vec![1.0]),
        interval: Some(5.0),
        range_start: Some(1.0),
        range_end: Some(2.0),
        ..field(Mode::Every)
    };
    let config = Config {
        minute: every,
        ..Config::default()
    };
    assert_eq!(config.expression(), "* * * * *");
}

// `describeCron`

#[test]
fn returns_a_human_readable_string_for_a_valid_expression() {
    let description = describe("*/5 * * * *");
    assert!(description.contains("minute"), "{description}");
}

#[test]
fn returns_invalid_expression_for_bad_input() {
    assert_eq!(describe("bad"), "Invalid expression");
}

/// A built expression can still be one cron does not read: a saved value out
/// of the field's range.
#[test]
fn an_expression_out_of_range_is_invalid() {
    let config = Config {
        minute: specific(&[99.0]),
        ..Config::default()
    };
    assert_eq!(config.expression(), "99 * * * *");
    assert_eq!(describe(&config.expression()), "Invalid expression");
}

// `getNextRuns`

#[test]
fn returns_the_count_of_future_times() {
    let runs = next_runs("* * * * *", NOW, 5);
    assert_eq!(runs.len(), 5);
    for run in &runs {
        let bytes = run.as_bytes();
        assert_eq!(bytes.len(), 16, "{run}");
        let digits = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15];
        assert!(digits.iter().all(|at| bytes[*at].is_ascii_digit()), "{run}");
        assert_eq!(
            [bytes[4], bytes[7], bytes[10], bytes[13]],
            *b"-- :",
            "{run}"
        );
    }
    assert_eq!(runs[0], "2023-11-14 22:14");
}

#[test]
fn returns_nothing_for_an_invalid_expression() {
    assert_eq!(next_runs("bad", NOW, 5), Vec::<String>::new());
}

/// Cron does not read it, so it is the Tool's to say there are no runs.
#[test]
fn an_expression_out_of_range_has_no_runs() {
    assert_eq!(next_runs("99 * * * *", NOW, 5), Vec::<String>::new());
}

#[test]
fn a_count_of_none_is_no_runs() {
    assert_eq!(next_runs("* * * * *", NOW, 0), Vec::<String>::new());
}
