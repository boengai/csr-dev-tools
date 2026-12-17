//! The differential test: the logic against what `main`'s Timezone Converter
//! answered in Node (full ICU), over `tests/javascript/corpus.json`.
//! `tests/javascript/corpus.mjs` writes it, from `main`'s own functions.
//!
//! A zone's clock, name and offset are the browser's data, which no Rust here
//! can know: the corpus holds each one a case asks for, and [`Replay`] hands it
//! back. A zone the corpus holds nothing for fails the test, so a case cannot
//! pass for want of an answer. The same answers, asked of the browser itself
//! in Chromium, are what the Tool's journey checks.

mod corpus;

use std::collections::HashMap;

use self::corpus::{Answer, Corpus, Fixed, corpus};
use crate::{
    INVALID, Local, Name, Zones, build_index, city_of, compute, convert, initial_targets,
    parse_date_time, parse_offset_to_minutes, search, zone_list,
};

// The browser's answers, as Node gave them. The one zone no browser knows
// answers nothing, as a browser does.
struct Replay(HashMap<String, Answer>);

impl Replay {
    fn answer(&self, zone: &str, ms: i64) -> Option<&Answer> {
        if zone == "Mars/Olympus" {
            return None;
        }
        let key = format!("{zone}|{ms}");
        Some(
            self.0
                .get(&key)
                .unwrap_or_else(|| panic!("the corpus holds no answer for {key}")),
        )
    }
}

impl Zones for Replay {
    fn time(&self, zone: &str, ms: i64) -> Option<Local> {
        let answer = self.answer(zone, ms)?;
        if answer.bc {
            return None;
        }
        let [year, month, day, hour, minute, second] = answer.time;
        Some(Local {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    fn name(&self, zone: &str, ms: i64) -> Option<Name> {
        let answer = self.answer(zone, ms)?;
        Some(Name {
            abbreviation: answer.abbreviation.clone(),
            offset: answer.offset.clone(),
        })
    }
}

fn replay(corpus: &mut Corpus) -> Replay {
    Replay(std::mem::take(&mut corpus.answers))
}

#[test]
fn a_date_and_time_in_a_zone_is_the_moment_main_gives() {
    let mut corpus = corpus();
    let zones = replay(&mut corpus);
    for case in &corpus.parse {
        let got = parse_date_time(&case.date, &case.time, &case.zone, &zones);
        let want = match (&case.fixed, &case.error) {
            (
                Some(Fixed {
                    error: Some(error), ..
                }),
                _,
            )
            | (None, Some(error)) => Err(error.clone()),
            (Some(Fixed { value, .. }), _) => Ok(*value),
            (None, None) => Ok(case.value),
        };
        assert_eq!(got, want, "{} {} in {}", case.date, case.time, case.zone);
    }
    assert!(corpus.parse.len() > 1_000);
}

// The deliberate difference "Now in the second pass": `main` reads no offset
// after the time, so a source with one is no date and time to it. The rows
// whose only answer from `main` is that, and which have the reference's own
// (checked by `the_rows_are_the_ones_the_component_makes`), are those sources.
#[test]
fn a_source_with_an_offset_is_one_main_does_not_read() {
    let corpus = corpus();
    let named: Vec<_> = corpus
        .compute
        .iter()
        .filter(|case| case.value.is_none() && case.fixed.is_some())
        .collect();
    assert!(named.len() > 1_000);
    for case in named {
        assert_eq!(case.error.as_deref(), Some(INVALID), "{:?}", case.source);
        assert!(
            case.source.ends_with(|c: char| c.is_ascii_digit()) && case.source.contains(':'),
            "{:?}",
            case.source
        );
    }
}

#[test]
fn a_moment_in_a_zone_is_the_date_and_time_main_gives() {
    let mut corpus = corpus();
    let zones = replay(&mut corpus);
    for case in &corpus.convert {
        let got = convert(case.ms, &case.zone, &zones);
        let (value, error) = match &case.fixed {
            Some(fixed) => (&fixed.value, &fixed.error),
            None => (&case.value, &case.error),
        };
        let want = match (value, error) {
            (Some(c), _) => Ok((
                c.abbreviation.clone(),
                c.date.clone(),
                c.offset.clone(),
                c.time.clone(),
                c.timezone.clone(),
            )),
            (None, error) => Err(error.clone().unwrap_or_default()),
        };
        let got = got.map(|c| (c.abbreviation, c.date, c.offset, c.time, c.timezone));
        assert_eq!(got, want, "{} in {}", case.ms, case.zone);
    }
}

#[test]
fn the_rows_are_the_ones_the_component_makes() {
    let mut corpus = corpus();
    let zones = replay(&mut corpus);
    for case in &corpus.compute {
        let targets: Vec<&str> = case.targets.iter().map(String::as_str).collect();
        let got = compute(case.source.trim(), &case.source_tz, &targets, &zones).map(|rows| {
            rows.into_iter()
                .map(|row| (row.label, row.value))
                .collect::<Vec<_>>()
        });
        let (value, error) = match &case.fixed {
            Some(fixed) => (&fixed.value, &fixed.error),
            None => (&case.value, &case.error),
        };
        let want = match (value, error) {
            (Some(lines), _) => Ok(lines
                .iter()
                .map(|l| (l.label.clone(), l.value.clone()))
                .collect()),
            (None, error) => Err(error.clone().unwrap_or_default()),
        };
        assert_eq!(got, want, "{:?} in {}", case.source, case.source_tz);
    }
    assert!(corpus.compute.len() > 500);
}

#[test]
fn the_list_and_its_index_are_main_s() {
    let mut corpus = corpus();
    let zones = replay(&mut corpus);
    let ids = zone_list(corpus.list.supported.clone());
    assert_eq!(ids, corpus.list.ids);
    let index = build_index(ids, corpus.now, &zones);
    assert_eq!(index.len(), corpus.index.len());
    for (got, want) in index.iter().zip(&corpus.index) {
        assert_eq!(got.id, want.id);
        assert_eq!(got.abbreviation, want.abbreviation, "{}", want.id);
        assert_eq!(got.city, want.city, "{}", want.id);
        assert_eq!(got.label, want.label, "{}", want.id);
        assert_eq!(got.offset, want.offset, "{}", want.id);
        assert_eq!(got.offset_minutes, want.offset_minutes, "{}", want.id);
        assert_eq!(got.region, want.region, "{}", want.id);
        assert_eq!(got.search_tokens, want.tokens, "{}", want.id);
    }
}

#[test]
fn a_search_finds_what_main_finds_in_the_same_order() {
    let mut corpus = corpus();
    let zones = replay(&mut corpus);
    let index = build_index(zone_list(corpus.list.supported.clone()), corpus.now, &zones);
    for case in &corpus.search {
        let found: Vec<&str> = search(&case.query, &index)
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(found, case.ids, "{:?}", case.query);
    }
}

#[test]
fn an_offset_is_the_minutes_main_reads() {
    for case in &corpus().offsets {
        assert_eq!(
            parse_offset_to_minutes(&case.text),
            case.minutes,
            "{:?}",
            case.text
        );
    }
}

#[test]
fn the_helpers_of_the_component_agree() {
    let corpus = corpus();
    for case in &corpus.initial {
        assert_eq!(
            initial_targets(&case.local),
            case.targets,
            "{:?}",
            case.local
        );
    }
    for case in &corpus.cities {
        assert_eq!(city_of(&case.id), case.city, "{}", case.id);
    }
}
