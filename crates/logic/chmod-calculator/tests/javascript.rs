//! The differential test for the conversions: each function against what
//! `main`'s `src/utils/chmod-calculator.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's regular expressions and Rust's strings differ:
//! lengths, which characters are a digit or a letter, and line breaks.

use logic_chmod_calculator::{
    Bit, ChmodState, Group, Permission, digit_to_permission, is_valid_octal, is_valid_symbolic,
    octal_to_state, permission_to_digit, state_to_description, state_to_octal, state_to_symbolic,
    symbolic_to_state,
};
use serde::Deserialize;

/// A state as the corpus writes it: nine 0 and 1 in the grid's order, owner
/// then group then other, each read, write, execute.
fn bits(state: Option<ChmodState>) -> Option<String> {
    state.map(|state| {
        Group::ALL
            .into_iter()
            .flat_map(|group| Bit::ALL.into_iter().map(move |bit| (group, bit)))
            .map(|(group, bit)| if state.allows(group, bit) { '1' } else { '0' })
            .collect()
    })
}

fn state_of(bits: &str) -> ChmodState {
    let on: Vec<bool> = bits.chars().map(|bit| bit == '1').collect();
    let set = |at: usize| Permission {
        read: on[at],
        write: on[at + 1],
        execute: on[at + 2],
    };
    ChmodState {
        owner: set(0),
        group: set(3),
        other: set(6),
    }
}

#[derive(Deserialize)]
struct Parse {
    input: String,
    valid: bool,
    state: Option<String>,
}

#[derive(Deserialize)]
struct Render {
    state: String,
    octal: String,
    symbolic: String,
    description: String,
}

#[derive(Deserialize)]
struct Bits {
    digit: u8,
    permission: String,
    back: u8,
}

#[derive(Deserialize)]
struct Corpus {
    octals: Vec<Parse>,
    symbolics: Vec<Parse>,
    states: Vec<Render>,
    digits: Vec<Bits>,
}

#[test]
fn every_octal_reads_as_javascript_reads_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.octals.len() > 500, "the corpus lost its inputs");
    for answer in corpus.octals {
        let input = &answer.input;
        assert_eq!(is_valid_octal(input), answer.valid, "validity of {input:?}");
        assert_eq!(
            bits(octal_to_state(input)),
            answer.state,
            "state of {input:?}"
        );
    }
}

#[test]
fn every_symbolic_reads_as_javascript_reads_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.symbolics.len() > 500, "the corpus lost its inputs");
    for answer in corpus.symbolics {
        let input = &answer.input;
        assert_eq!(
            is_valid_symbolic(input),
            answer.valid,
            "validity of {input:?}"
        );
        assert_eq!(
            bits(symbolic_to_state(input)),
            answer.state,
            "state of {input:?}"
        );
    }
}

#[test]
fn every_state_is_written_as_javascript_writes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert_eq!(corpus.states.len(), 512, "the corpus lost its states");
    for answer in corpus.states {
        let state = state_of(&answer.state);
        assert_eq!(state_to_octal(&state), answer.octal, "{}", answer.state);
        assert_eq!(
            state_to_symbolic(&state),
            answer.symbolic,
            "{}",
            answer.state
        );
        assert_eq!(
            state_to_description(&state),
            answer.description,
            "{}",
            answer.state
        );
    }
}

#[test]
fn every_digit_is_a_permission_as_javascript_has_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert_eq!(corpus.digits.len(), 64, "the corpus lost its digits");
    for answer in corpus.digits {
        let permission = digit_to_permission(answer.digit);
        assert_eq!(
            state_of(&format!("{}000000", answer.permission)).owner,
            permission,
            "digit {}",
            answer.digit
        );
        assert_eq!(
            permission_to_digit(permission),
            answer.back,
            "digit {}",
            answer.digit
        );
    }
}
