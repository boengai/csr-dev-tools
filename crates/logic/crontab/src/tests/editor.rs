//! What the field editors do (`FieldEditor` in `CrontabGenerator.tsx`).

use super::{field, interval, range, specific};
use crate::{Field, Mode};

#[test]
fn every_has_no_choice_of_its_own() {
    assert_eq!(
        Field::with_mode(Mode::Every, 0.0, 59.0, true),
        field(Mode::Every)
    );
}

#[test]
fn specific_starts_with_no_values() {
    assert_eq!(
        Field::with_mode(Mode::Specific, 0.0, 59.0, true),
        specific(&[])
    );
}

#[test]
fn range_starts_at_the_whole_of_the_field() {
    assert_eq!(
        Field::with_mode(Mode::Range, 1.0, 31.0, false),
        range(1.0, 31.0)
    );
}

/// Every 5 minutes, and every 1 of anything else.
#[test]
fn interval_starts_at_5_for_the_minute_and_1_for_the_rest() {
    assert_eq!(
        Field::with_mode(Mode::Interval, 0.0, 59.0, true),
        interval(5.0)
    );
    assert_eq!(
        Field::with_mode(Mode::Interval, 0.0, 23.0, false),
        interval(1.0)
    );
}

/// A mode button makes a new choice: nothing of the one before is kept.
#[test]
fn a_mode_button_drops_what_the_old_mode_held() {
    let new = Field::with_mode(Mode::Interval, 0.0, 59.0, true);
    assert_eq!(new.values, None);
    assert_eq!(new.range_start, None);
}

#[test]
fn a_value_button_adds_and_removes() {
    let mut months = specific(&[]);
    months.toggle(3.0);
    months.toggle(1.0);
    assert_eq!(months.values, Some(vec![3.0, 1.0]));
    assert!(months.has(3.0) && months.has(1.0) && !months.has(2.0));
    months.toggle(3.0);
    assert_eq!(months.values, Some(vec![1.0]));
    months.toggle(1.0);
    assert_eq!(months.values, Some(vec![]));
}

/// A field with no values yet takes its first as the first.
#[test]
fn a_value_button_on_a_field_with_no_values_starts_them() {
    let mut weekdays = field(Mode::Specific);
    assert!(!weekdays.has(0.0));
    weekdays.toggle(0.0);
    assert_eq!(weekdays.values, Some(vec![0.0]));
}

#[test]
fn a_button_keeps_the_mode_and_the_other_parts() {
    let mut kept = Field {
        interval: Some(7.0),
        ..specific(&[1.0])
    };
    kept.toggle(2.0);
    assert_eq!(kept.mode, Mode::Specific);
    assert_eq!(kept.interval, Some(7.0));
}

/// The values box keeps the numbers in the field's range, as `parseInt` reads
/// them, and drops the rest.
#[test]
fn the_values_box_keeps_the_numbers_in_range() {
    let mut minute = specific(&[]);
    minute.type_values("0, 30,45", 0.0, 59.0);
    assert_eq!(minute.values, Some(vec![0.0, 30.0, 45.0]));
    minute.type_values("5abc,x,60,-1,59,1.9", 0.0, 59.0);
    assert_eq!(minute.values, Some(vec![5.0, 59.0, 1.0]));
    minute.type_values("", 0.0, 59.0);
    assert_eq!(minute.values, Some(vec![]));
    minute.type_values("0,1", 1.0, 31.0);
    assert_eq!(minute.values, Some(vec![1.0]));
}

#[test]
fn the_values_box_shows_the_values_comma_separated() {
    assert_eq!(specific(&[0.0, 30.0]).values_text(), "0,30");
    assert_eq!(specific(&[]).values_text(), "");
    assert_eq!(field(Mode::Specific).values_text(), "");
}

/// The mode is kept, and a box that is not for the mode's own part changes
/// nothing else.
#[test]
fn typing_keeps_the_mode() {
    let mut minute = specific(&[1.0]);
    minute.type_values("2", 0.0, 59.0);
    assert_eq!(minute.mode, Mode::Specific);
}

/// `parseInt(value, 10) || min`: nothing, and 0, are the field's least.
#[test]
fn the_range_start_box_falls_back_to_the_least() {
    let mut hours = range(9.0, 17.0);
    hours.type_range_start("10", 0.0);
    assert_eq!(hours.range_start, Some(10.0));
    hours.type_range_start("", 0.0);
    assert_eq!(hours.range_start, Some(0.0));
    hours.type_range_start("0", 1.0);
    assert_eq!(hours.range_start, Some(1.0));
    hours.type_range_start("abc", 1.0);
    assert_eq!(hours.range_start, Some(1.0));
    assert_eq!(hours.range_end, Some(17.0));
}

/// A box that holds no number, as the browser's number box can, changes
/// nothing.
#[test]
fn a_box_that_is_not_a_number_changes_nothing() {
    let mut hours = range(9.0, 17.0);
    hours.type_range_start("nan", 0.0);
    hours.type_range_end("nan", 23.0);
    assert_eq!(hours, range(9.0, 17.0));
    let mut every = interval(5.0);
    every.type_interval("nan");
    assert_eq!(every, interval(5.0));
}

/// `parseInt(value, 10) || max`: nothing, and 0, are the field's greatest.
#[test]
fn the_range_end_box_falls_back_to_the_greatest() {
    let mut hours = range(9.0, 17.0);
    hours.type_range_end("20", 23.0);
    assert_eq!(hours.range_end, Some(20.0));
    hours.type_range_end("", 23.0);
    assert_eq!(hours.range_end, Some(23.0));
    hours.type_range_end("0", 23.0);
    assert_eq!(hours.range_end, Some(23.0));
    assert_eq!(hours.range_start, Some(9.0));
}

/// `parseInt(value, 10) || 1`.
#[test]
fn the_interval_box_falls_back_to_one() {
    let mut every = interval(5.0);
    every.type_interval("15");
    assert_eq!(every.interval, Some(15.0));
    every.type_interval("");
    assert_eq!(every.interval, Some(1.0));
    every.type_interval("0");
    assert_eq!(every.interval, Some(1.0));
    every.type_interval("7.9");
    assert_eq!(every.interval, Some(7.0));
}

#[test]
fn the_boxes_show_what_is_chosen_or_the_field_s_own() {
    assert_eq!(range(9.0, 17.0).range_start_text(0.0), "9");
    assert_eq!(range(9.0, 17.0).range_end_text(23.0), "17");
    assert_eq!(field(Mode::Range).range_start_text(1.0), "1");
    assert_eq!(field(Mode::Range).range_end_text(31.0), "31");
    assert_eq!(interval(15.0).interval_text(), "15");
    assert_eq!(field(Mode::Interval).interval_text(), "1");
}
