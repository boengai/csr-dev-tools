//! The differential test: `convert_base` and `is_valid_for_base` against what `main`'s
//! `src/utils/number-base.ts` (the `wasm/pkg/number-base` package) answered in Node, and the four
//! boxes of `NumberBaseConverter.tsx` after each box typed in, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. It covers what a visitor types where JavaScript's
//! `trim` and Rust's differ, each base's digits, case, signs and prefixes, leading zeros,
//! numbers either side of 2^53 and `u128::MAX`, and a session of several boxes typed in turn.

use logic_number_base::{Field, Fields, convert_base, is_valid_for_base};
use serde::Deserialize;

#[derive(Deserialize)]
struct Convert {
    value: String,
    from: u32,
    to: u32,
    /// What it gave; `None` where `convertBase` threw.
    out: Option<String>,
    /// The message of what it threw.
    error: Option<String>,
}

#[derive(Deserialize)]
struct Judged {
    value: String,
    base: u32,
    valid: bool,
}

#[derive(Deserialize)]
struct Step {
    index: usize,
    value: String,
    boxes: [String; 4],
    error: Option<String>,
}

#[derive(Deserialize)]
struct Corpus {
    converts: Vec<Convert>,
    sessions: Vec<Vec<Step>>,
    valids: Vec<Judged>,
}

/// The corpus, read in the test that holds it to account.
macro_rules! corpus {
    () => {
        serde_json::from_str::<Corpus>(include_str!("javascript/corpus.json")).unwrap()
    };
}

#[test]
fn every_conversion_is_as_javascript_gives_it() {
    let corpus = corpus!();
    assert!(corpus.converts.len() > 10_000, "the corpus lost its inputs");
    assert!(corpus.converts.iter().any(|answer| answer.out.is_some()));
    assert!(corpus.converts.iter().any(|answer| answer.error.is_some()));
    for answer in corpus.converts {
        let expected = answer
            .out
            .ok_or_else(|| answer.error.clone().unwrap_or_default());
        assert_eq!(
            convert_base(&answer.value, answer.from, answer.to),
            expected,
            "{:?} from base {} to base {}",
            answer.value,
            answer.from,
            answer.to
        );
    }
}

#[test]
fn every_text_is_as_valid_as_javascript_judges_it() {
    let corpus = corpus!();
    assert!(corpus.valids.len() > 3000, "the corpus lost its inputs");
    assert!(corpus.valids.iter().any(|answer| answer.valid));
    assert!(corpus.valids.iter().any(|answer| !answer.valid));
    for answer in corpus.valids {
        assert_eq!(
            is_valid_for_base(&answer.value, answer.base),
            answer.valid,
            "{:?} in base {}",
            answer.value,
            answer.base
        );
    }
}

#[test]
fn every_box_typed_in_leaves_the_boxes_main_leaves() {
    let corpus = corpus!();
    assert!(corpus.sessions.len() > 2000, "the corpus lost its sessions");
    let steps: Vec<_> = corpus.sessions.iter().flatten().collect();
    assert!(
        steps
            .iter()
            .any(|step| step.error.is_none() && !step.boxes[0].is_empty())
    );
    assert!(steps.iter().any(|step| {
        step.error
            .as_deref()
            .is_some_and(|e| e.starts_with("Invalid"))
    }));
    assert!(steps.iter().any(|step| {
        step.error
            .as_deref()
            .is_some_and(|e| e.starts_with("Conversion"))
    }));
    for session in corpus.sessions {
        let mut fields = Fields::default();
        for (turn, step) in session.iter().enumerate() {
            let field = Field::ALL[step.index];
            if let Some(job) = fields.type_into(field, step.value.clone()) {
                fields.solved(&job);
            }
            let shown = Field::ALL.map(|field| fields.value(field).to_owned());
            assert_eq!(
                shown, step.boxes,
                "boxes after step {turn} (box {}): {:?}",
                step.index, step.value
            );
            assert_eq!(
                fields.error(),
                step.error.as_deref(),
                "error after step {turn}: {:?}",
                step.value
            );
        }
    }
}
