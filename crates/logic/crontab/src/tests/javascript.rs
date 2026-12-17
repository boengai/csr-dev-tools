//! The differential test: the logic against what `main`'s `crontab.ts` and the
//! Tool's boxes answered in Node, over `tests/javascript/corpus.json`.
//! `tests/javascript/corpus.mjs` writes it from `main`'s own functions, with
//! the clock fixed and in two time zones that gave the same answers.

use serde::Deserialize;

use crate::number::{is_number, js_text, parse_int};
use crate::{Config, Field, describe, next_runs};

#[derive(Deserialize)]
struct Corpus {
    nows: Vec<i64>,
    cases: Vec<Case>,
    numbers: Vec<Written>,
    ints: Vec<Int>,
    editors: Editors,
}

#[derive(Deserialize)]
struct Case {
    config: String,
    expression: String,
    description: String,
    runs: Vec<Vec<String>>,
}

#[derive(Deserialize)]
struct Written {
    text: String,
    written: String,
}

#[derive(Deserialize)]
struct Int {
    text: String,
    parsed: Option<String>,
    number: bool,
}

#[derive(Deserialize)]
struct Editors {
    values: Vec<Values>,
    start: Vec<Start>,
    end: Vec<End>,
    interval: Vec<Interval>,
}

#[derive(Deserialize)]
struct Values {
    text: String,
    min: f64,
    max: f64,
    kept: Vec<f64>,
}

#[derive(Deserialize)]
struct Start {
    text: String,
    min: f64,
    value: String,
}

#[derive(Deserialize)]
struct End {
    text: String,
    max: f64,
    value: String,
}

#[derive(Deserialize)]
struct Interval {
    text: String,
    value: String,
}

fn corpus() -> Corpus {
    let corpus: Corpus = serde_json::from_str(include_str!("../../tests/javascript/corpus.json"))
        .expect("the corpus is JSON");
    assert!(corpus.cases.len() > 700, "the corpus lost its cases");
    corpus
}

#[test]
fn every_config_is_built_and_read_as_main_does() {
    let corpus = corpus();
    let mut invalid = 0;
    for case in &corpus.cases {
        let config: Config = serde_json::from_str(&case.config).expect("a config");
        let expression = config.expression();
        assert_eq!(expression, case.expression, "{}", case.config);
        assert_eq!(describe(&expression), case.description, "{expression}");
        invalid += usize::from(case.description == "Invalid expression");
        for (now, runs) in corpus.nows.iter().zip(&case.runs) {
            assert_eq!(
                &next_runs(&expression, *now, 5),
                runs,
                "{expression} at {now}"
            );
        }
    }
    assert!(invalid > 50 && invalid < 200, "the corpus's mix changed");
}

#[test]
fn every_number_is_written_as_string_writes_it() {
    let corpus = corpus();
    assert!(corpus.numbers.len() > 100, "the corpus lost its numbers");
    for Written { text, written } in corpus.numbers {
        let value: f64 = text.parse().unwrap();
        assert_eq!(js_text(value), written, "{text}");
    }
}

#[test]
fn every_text_is_read_as_parse_int_and_number_read_it() {
    let corpus = corpus();
    assert!(corpus.ints.len() > 150, "the corpus lost its texts");
    for Int {
        text,
        parsed,
        number,
    } in corpus.ints
    {
        assert_eq!(
            parse_int(&text),
            parsed.map(|number| number.parse::<f64>().unwrap()),
            "{text:?}"
        );
        assert_eq!(is_number(&text), number, "{text:?}");
    }
}

/// What a box that holds `text` sets: `main`'s answer, unless it is not a
/// number, which is never handed on.
fn taken(text: &str, value: &str) -> Option<f64> {
    is_number(text).then(|| value.parse().unwrap())
}

#[test]
fn the_boxes_read_what_the_component_reads() {
    let Editors {
        values,
        start,
        end,
        interval,
    } = corpus().editors;
    for Values {
        text,
        min,
        max,
        kept,
    } in values
    {
        let mut field = Field::default();
        field.type_values(&text, min, max);
        assert_eq!(field.values, Some(kept), "{text:?} in {min}..={max}");
    }
    for Start { text, min, value } in start {
        let mut field = Field::default();
        field.type_range_start(&text, min);
        assert_eq!(
            field.range_start,
            taken(&text, &value),
            "{text:?} from {min}"
        );
    }
    for End { text, max, value } in end {
        let mut field = Field::default();
        field.type_range_end(&text, max);
        assert_eq!(field.range_end, taken(&text, &value), "{text:?} to {max}");
    }
    for Interval { text, value } in interval {
        let mut field = Field::default();
        field.type_interval(&text);
        assert_eq!(field.interval, taken(&text, &value), "{text:?}");
    }
}
