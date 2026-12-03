//! What `main`'s `CrontabGenerator.tsx` and the journeys do with the choices.
//! The expression, its words and its runs are `logic-crontab`'s, held to
//! `main`'s there; what is held here is the rows the Tool makes of them, the
//! saved shape and what the editors draw.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use logic_crontab::{Config, Field as Choice, Mode};
use ui::components::field_list::Field;

use super::fields::{FIELDS, field_mut, field_ref};
use super::*;

/// 2023-11-14 22:13:20 UTC.
const NOW: i64 = 1_700_000_000_000;

fn every_five_minutes() -> Config {
    Config {
        minute: Choice::with_mode(Mode::Interval, 0.0, 59.0, true),
        ..Config::default()
    }
}

fn labels(rows: &[Field]) -> Vec<&str> {
    rows.iter().map(|row| row.label.as_str()).collect()
}

/// The journey: the expression on open, with a Copy named for it.
#[test]
fn it_builds_the_expression_on_open() {
    let rows = rows(&Config::default(), Some(NOW));
    assert_eq!(rows[0], Field::new("Cron expression", "* * * * *"));
}

/// The journey: Minute → Interval is every 5 minutes, and the runs are listed.
#[test]
fn an_interval_on_the_minute_is_every_five_minutes() {
    let rows = rows(&every_five_minutes(), Some(NOW));
    assert_eq!(rows[0].value, "*/5 * * * *");
    assert_eq!(
        labels(&rows),
        ["Cron expression", "Description", "Next 5 runs (UTC)"]
    );
    assert_eq!(
        rows[2].value,
        "2023-11-14 22:15\n2023-11-14 22:20\n2023-11-14 22:25\n2023-11-14 22:30\n2023-11-14 22:35"
    );
}

/// Only the expression copies: the words and the runs are to read.
#[test]
fn only_the_expression_has_a_copy() {
    let copies: Vec<bool> = rows(&Config::default(), Some(NOW))
        .iter()
        .map(|row| row.copy)
        .collect();
    assert_eq!(copies, [true, false, false]);
}

#[test]
fn the_description_is_the_cron_parsers() {
    let rows = rows(&every_five_minutes(), Some(NOW));
    assert!(rows[1].value.contains("minute"), "{}", rows[1].value);
    assert_eq!(rows[1].value, describe("*/5 * * * *"));
}

/// An expression cron does not read, which a saved value out of range builds,
/// says so and has no runs row.
#[test]
fn an_expression_cron_does_not_read_has_no_runs() {
    let config = Config {
        minute: Choice {
            values: Some(vec![99.0]),
            ..Choice::with_mode(Mode::Specific, 0.0, 59.0, true)
        },
        ..Config::default()
    };
    let rows = rows(&config, Some(NOW));
    assert_eq!(rows[0].value, "99 * * * *");
    assert_eq!(rows[1].value, "Invalid expression");
    assert_eq!(labels(&rows), ["Cron expression", "Description"]);
}

/// Where there is no clock, there is no row of runs.
#[test]
fn without_a_clock_the_runs_are_left_out() {
    assert_eq!(
        labels(&rows(&Config::default(), None)),
        ["Cron expression", "Description"]
    );
}

/// The persistence golden, and the journey's `*/1`.
#[test]
fn what_main_saved_is_read_back() {
    let saved = r#"{"dayOfMonth":{"mode":"every"},"dayOfWeek":{"mode":"every"},"hour":{"mode":"interval","interval":1},"minute":{"mode":"interval","interval":5},"month":{"mode":"every"}}"#;
    let config: Config = serde_json::from_str(saved).unwrap();
    assert_eq!(rows(&config, Some(NOW))[0].value, "*/5 */1 * * *");
}

#[test]
fn the_fields_are_in_the_order_of_the_expression() {
    let labels: Vec<_> = FIELDS.iter().map(|field| field.label).collect();
    assert_eq!(
        labels,
        ["Minute", "Hour", "Day of Month", "Month", "Day of Week"]
    );
    let ranges: Vec<_> = FIELDS.iter().map(|field| (field.min, field.max)).collect();
    assert_eq!(
        ranges,
        [
            (0.0, 59.0),
            (0.0, 23.0),
            (1.0, 31.0),
            (1.0, 12.0),
            (0.0, 6.0)
        ]
    );
    let mut config = Config::default();
    for index in 0..FIELDS.len() {
        *field_mut(&mut config, index) = Choice::with_mode(Mode::Interval, 0.0, 59.0, false);
        assert_eq!(field_ref(&config, index).mode, Mode::Interval);
        assert_eq!(config.expression().split(' ').nth(index), Some("*/1"));
    }
}

/// The months count from 1 and the days of the week from Sunday at 0.
#[test]
fn a_name_button_is_the_value_of_its_place() {
    assert_eq!(FIELDS[3].value_of(0), 1.0);
    assert_eq!(FIELDS[3].value_of(11), 12.0);
    assert_eq!(FIELDS[4].value_of(0), 0.0);
    assert_eq!(FIELDS[4].value_of(6), 6.0);
    assert_eq!(FIELDS[3].names.map(<[_]>::len), Some(12));
    assert_eq!(FIELDS[4].names.map(<[_]>::len), Some(7));
    assert!(FIELDS[0].names.is_none());
}

/// What the options drew: each attribute set, as `(name, text)` in order, and
/// the text nodes.
fn drawn(config: Config) -> (Vec<(String, String)>, Vec<String>) {
    let mut dom = VirtualDom::new_with_props(
        |config: Config| {
            let set = use_callback(|_: ui::shells::generator::Edit<Config>| {});
            options::draw(&config, set)
        },
        config,
    );
    let edits = dom.rebuild_to_vec().edits;
    let attributes = edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(text),
                ..
            } => Some(((*name).to_owned(), text.clone())),
            _ => None,
        })
        .collect();
    let texts = edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    (attributes, texts)
}

fn attribute<'a>(drawn: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    let set = drawn.iter().filter(|(attribute, _)| attribute == name);
    set.map(|(_, value)| value.as_str()).collect()
}

/// The journeys click "Every" and "Interval" by name: each field has all four
/// buttons, and the mode it is in is pressed.
#[test]
fn each_field_has_the_four_mode_buttons_and_the_one_in_use_is_pressed() {
    let (attributes, texts) = drawn(every_five_minutes());
    for name in ["Every", "Specific", "Range", "Interval"] {
        assert_eq!(
            texts.iter().filter(|text| *text == name).count(),
            5,
            "{name}"
        );
    }
    let pressed = attribute(&attributes, "aria-pressed");
    assert_eq!(pressed.len(), 20);
    assert_eq!(pressed.iter().filter(|state| **state == "true").count(), 5);
    // The minute is on Interval, so the minute is the one not on Every.
    assert_eq!(&pressed[..4], ["false", "false", "false", "true"]);
    assert_eq!(&pressed[4..8], ["true", "false", "false", "false"]);
}

#[test]
fn each_field_is_labelled_with_its_range() {
    let (_, texts) = drawn(Config::default());
    for label in [
        "Minute (0–59)",
        "Hour (0–23)",
        "Day of Month (1–31)",
        "Month (1–12)",
        "Day of Week (0–6)",
    ] {
        assert!(texts.contains(&label.to_owned()), "{label}: {texts:?}");
    }
}

#[test]
fn a_specific_minute_draws_a_box_and_a_specific_month_draws_its_names() {
    let config = Config {
        minute: Choice::with_mode(Mode::Specific, 0.0, 59.0, true),
        month: Choice {
            values: Some(vec![1.0]),
            ..Choice::with_mode(Mode::Specific, 1.0, 12.0, false)
        },
        ..Config::default()
    };
    let (attributes, texts) = drawn(config);
    assert_eq!(
        attribute(&attributes, "aria-label"),
        ["Minute specific values"]
    );
    assert_eq!(attribute(&attributes, "placeholder"), ["e.g. 0,15"]);
    assert_eq!(attribute(&attributes, "name"), ["field-0-specific"]);
    for name in ["Jan", "Feb", "Dec"] {
        assert!(texts.contains(&name.to_owned()), "{name}");
    }
    // The five modes in use, and January: no other month is on.
    let states = attribute(&attributes, "data-state");
    assert_eq!(states.iter().filter(|state| **state == "active").count(), 6);
}

#[test]
fn a_range_draws_its_two_boxes_at_the_fields_own_ends() {
    let config = Config {
        day_of_month: Choice::with_mode(Mode::Range, 1.0, 31.0, false),
        ..Config::default()
    };
    let (attributes, _) = drawn(config);
    let mut names = attribute(&attributes, "name");
    names.sort_unstable();
    assert_eq!(names, ["field-2-range-end", "field-2-range-start"]);
    let mut values = attribute(&attributes, "value");
    values.sort_unstable();
    assert_eq!(values, ["1", "31"]);
    assert_eq!(attribute(&attributes, "min"), ["1", "1"]);
    assert_eq!(attribute(&attributes, "max"), ["31", "31"]);
    assert_eq!(attribute(&attributes, "type"), ["number", "number"]);
}

#[test]
fn an_interval_draws_one_box_with_no_upper_limit() {
    let (attributes, texts) = drawn(every_five_minutes());
    assert_eq!(attribute(&attributes, "name"), ["field-0-interval"]);
    assert_eq!(attribute(&attributes, "value"), ["5"]);
    assert_eq!(attribute(&attributes, "min"), ["1"]);
    assert_eq!(attribute(&attributes, "max"), Vec::<&str>::new());
    assert!(texts.contains(&"Every".to_owned()));
}
