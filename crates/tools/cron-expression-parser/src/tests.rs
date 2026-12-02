//! The rows `main`'s `CronExpressionParser.tsx` builds, and the presets it
//! offers. The logic's own tests hold the reading, the words and the runs.

use super::*;

/// 2023-11-14 22:13:20 UTC.
const NOW: i64 = 1_700_000_000_000;

fn rows(source: &str) -> Vec<Field> {
    schedule(source, Some(NOW)).unwrap_or_else(|error| panic!("{source:?}: {error}"))
}

#[test]
fn the_rows_are_the_description_and_the_next_runs_one_to_a_line() {
    assert_eq!(
        rows("0 0 * * *"),
        [
            Field::new("Description", "At 00:00"),
            Field::new(
                "Next 10 runs (UTC)",
                "2023-11-15 00:00\n2023-11-16 00:00\n2023-11-17 00:00\n2023-11-18 00:00\n2023-11-19 00:00\n2023-11-20 00:00\n2023-11-21 00:00\n2023-11-22 00:00\n2023-11-23 00:00\n2023-11-24 00:00"
            ),
        ]
    );
}

/// `main` counts the runs it found, and says none when there are none.
#[test]
fn the_label_counts_the_runs_there_are() {
    assert_eq!(
        rows("0 0 29 2 *")[1],
        Field::new("Next 1 runs (UTC)", "2024-02-29 00:00")
    );
    assert_eq!(rows("0 0 31 2 *")[1], Field::new("Next 0 runs (UTC)", ""));
}

#[test]
fn a_bad_expression_says_why_in_main_s_words() {
    assert_eq!(
        schedule("* * *", Some(NOW)),
        Err("Expected 5 fields, got 3".to_owned())
    );
    assert_eq!(
        schedule("60 * * * *", Some(NOW)),
        Err("Invalid minute field: \"60\"".to_owned())
    );
}

#[test]
fn the_host_has_no_clock_so_there_are_no_runs() {
    assert_eq!(
        schedule("* * * * *", None),
        Ok(vec![Field::new("Description", "Every minute")])
    );
    assert!(schedule("* * *", None).is_err());
}

/// `main` offers eight, each of which is an expression it reads.
#[test]
fn every_preset_is_an_expression_that_runs() {
    let labels: Vec<_> = PRESETS.iter().map(|preset| preset.label).collect();
    assert_eq!(
        labels,
        [
            "Every minute",
            "Every 5 minutes",
            "Every hour",
            "Daily at midnight",
            "Weekdays at 9 AM",
            "Weekly on Sunday",
            "Monthly on the 1st",
            "Daily at 4:30 AM"
        ]
    );
    for preset in PRESETS {
        assert_eq!(
            rows(preset.source)[1].label,
            "Next 10 runs (UTC)",
            "{}",
            preset.label
        );
    }
}
