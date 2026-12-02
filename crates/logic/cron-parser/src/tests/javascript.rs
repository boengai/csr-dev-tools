//! The differential test: the logic against what `main`'s `parseCron` answered
//! in Node, over `tests/javascript/corpus.json`. `tests/javascript/corpus.mjs`
//! writes it from `main`'s own function, with the clock fixed and in five
//! time zones that all gave the same answers.

use serde::Deserialize;

use crate::Schedule;
use crate::field::is_js_whitespace;

#[derive(Deserialize)]
struct Corpus {
    nows: Vec<i64>,
    whitespace: Vec<u32>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    expression: String,
    error: Option<String>,
    description: Option<String>,
    runs: Option<Vec<Vec<String>>>,
}

fn corpus() -> Corpus {
    let corpus: Corpus = serde_json::from_str(include_str!("../../tests/javascript/corpus.json"))
        .expect("the corpus is JSON");
    assert!(corpus.cases.len() > 1_000, "the corpus lost its cases");
    corpus
}

#[test]
fn every_expression_is_read_as_main_reads_it() {
    for case in corpus().cases {
        let read = Schedule::parse(&case.expression);
        match (&case.error, &read) {
            (Some(error), Err(got)) => assert_eq!(got, error, "{:?}", case.expression),
            (None, Ok(schedule)) => assert_eq!(
                Some(schedule.description()),
                case.description,
                "{:?}",
                case.expression
            ),
            _ => panic!(
                "{:?}: main gave {:?}, the logic {:?}",
                case.expression, case.error, read
            ),
        }
    }
}

#[test]
fn every_schedule_runs_when_main_says_it_does() {
    let corpus = corpus();
    for case in &corpus.cases {
        let (Ok(schedule), Some(runs)) = (Schedule::parse(&case.expression), &case.runs) else {
            continue;
        };
        assert!(runs.len() <= corpus.nows.len());
        for (now, expected) in corpus.nows.iter().zip(runs) {
            assert_eq!(
                &schedule.next_runs(*now, 10),
                expected,
                "{:?} at {now}",
                case.expression
            );
        }
    }
}

#[test]
fn the_corpus_holds_runs_and_impossible_schedules() {
    let cases = corpus().cases;
    let runs = |case: &Case| case.runs.as_ref().map(|runs| runs[0].len());
    assert!(cases.iter().any(|case| runs(case) == Some(10)));
    assert!(cases.iter().any(|case| runs(case) == Some(0)));
    assert!(
        cases
            .iter()
            .any(|case| (1..10).contains(&runs(case).unwrap_or(0)))
    );
}

/// What `\s` matches, for every character there is.
#[test]
fn whitespace_is_every_character_javascript_calls_it() {
    let javascript = corpus().whitespace;
    let rust: Vec<u32> = (0..=0x0010_FFFF)
        .filter(|&code| char::from_u32(code).is_some_and(is_js_whitespace))
        .collect();
    assert_eq!(rust, javascript);
}
