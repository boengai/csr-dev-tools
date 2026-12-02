//! The differential test: the logic against what `main`'s Unix Timestamp
//! answered in Node, over `tests/javascript/corpus.json`.
//! `tests/javascript/corpus.mjs` writes it, from the component's own helpers.

use serde::Deserialize;

use super::zone::{Fixed, Nothing};
use crate::{date_shown, dates, now_seconds, pick_date, pick_time, time_shown};

#[derive(Deserialize)]
struct Corpus {
    now: i64,
    #[serde(rename = "nowSeconds")]
    now_seconds: i64,
    rows: Vec<Dates>,
    zones: Vec<ZoneCases>,
}

#[derive(Deserialize)]
struct Dates {
    source: String,
    trimmed: String,
    error: Option<String>,
    rows: Option<Vec<Line>>,
}

#[derive(Deserialize)]
struct Line {
    label: String,
    value: String,
    copy: bool,
}

#[derive(Deserialize)]
struct ZoneCases {
    tz: String,
    offset: i64,
    shown: Vec<Shown>,
    picks: Vec<Pick>,
}

#[derive(Deserialize)]
struct Shown {
    source: String,
    trimmed: String,
    date: String,
    time: String,
}

#[derive(Deserialize)]
struct Pick {
    source: String,
    trimmed: String,
    kind: String,
    value: String,
    result: Option<String>,
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap()
}

#[test]
fn every_source_shows_as_javascript_shows_it() {
    let corpus = corpus();
    assert!(corpus.rows.len() > 30, "the corpus lost its sources");
    for case in &corpus.rows {
        let found: Result<Vec<_>, _> = dates(&case.trimmed, &Nothing).map(|rows| {
            rows.into_iter()
                .map(|row| (row.label.to_owned(), row.value, row.copy))
                .collect()
        });
        let source = &case.source;
        match (&case.error, &case.rows) {
            (Some(error), None) => assert_eq!(found, Err(error.as_str()), "{source:?}"),
            (None, Some(lines)) => {
                let want: Vec<_> = lines
                    .iter()
                    .map(|line| (line.label.clone(), line.value.clone(), line.copy))
                    .collect();
                assert_eq!(found, Ok(want), "{source:?}");
            }
            _ => panic!("a case is an error or rows: {source:?}"),
        }
    }
}

#[test]
fn the_local_row_is_what_the_zone_says() {
    let zone = Fixed {
        offset_minutes: 0,
        now: 0,
    };
    let rows = dates("1700000000", &zone).unwrap();
    assert_eq!(rows.last().map(|row| row.label), Some("Local"));
    assert_eq!(
        rows.last().map(|row| row.value.as_str()),
        Some("local:1700000000000")
    );
}

#[test]
fn the_fields_show_the_local_date_and_time_in_every_zone() {
    let corpus = corpus();
    for zone_cases in &corpus.zones {
        let zone = Fixed {
            offset_minutes: zone_cases.offset,
            now: corpus.now,
        };
        for case in &zone_cases.shown {
            let tz = &zone_cases.tz;
            let source = &case.source;
            assert_eq!(
                date_shown(&case.trimmed, &zone),
                case.date,
                "{tz} date of {source:?}"
            );
            assert_eq!(
                time_shown(&case.trimmed, &zone),
                case.time,
                "{tz} time of {source:?}"
            );
        }
    }
}

#[test]
fn every_pick_writes_what_javascript_writes_in_every_zone() {
    let corpus = corpus();
    let mut written = 0;
    for zone_cases in &corpus.zones {
        let zone = Fixed {
            offset_minutes: zone_cases.offset,
            now: corpus.now,
        };
        assert!(
            zone_cases.picks.len() > 200,
            "{} lost its picks",
            zone_cases.tz
        );
        for case in &zone_cases.picks {
            let found = match case.kind.as_str() {
                "date" => pick_date(&case.trimmed, &case.value, &zone),
                _ => pick_time(&case.trimmed, &case.value, &zone),
            };
            let (tz, source, value) = (&zone_cases.tz, &case.source, &case.value);
            assert_eq!(
                found, case.result,
                "{tz} {} {value} over {source:?}",
                case.kind
            );
            written += usize::from(case.result.is_some());
        }
    }
    assert!(written > 1_000, "the corpus lost the picks that write");
}

#[test]
fn now_is_the_clock_in_whole_seconds() {
    let corpus = corpus();
    let zone = Fixed {
        offset_minutes: 0,
        now: corpus.now,
    };
    assert_eq!(now_seconds(&zone), Some(corpus.now_seconds.to_string()));
}
