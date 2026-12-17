//! The differential test for the cases: each against what `main`'s
//! `src/utils/text-case.ts` answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. It covers where JavaScript's
//! strings and Rust's differ: which characters are whitespace, how a character
//! changes case, and a character outside the BMP.

use logic_text_case::{
    camel_case, constant_case, dot_case, kebab_case, lower_case, pascal_case, path_case,
    sentence_case, snake_case, title_case, upper_case,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Answer>,
}

#[derive(Deserialize)]
struct Answer {
    input: String,
    camel: String,
    constant: String,
    dot: String,
    kebab: String,
    lower: String,
    pascal: String,
    path: String,
    sentence: String,
    snake: String,
    title: String,
    upper: String,
}

#[test]
fn every_case_answers_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 400, "the corpus lost its inputs");
    for answer in corpus.cases {
        let input = answer.input.as_str();
        let got = [
            camel_case(input),
            constant_case(input),
            dot_case(input),
            kebab_case(input),
            lower_case(input),
            pascal_case(input),
            path_case(input),
            sentence_case(input),
            snake_case(input),
            title_case(input),
            upper_case(input),
        ];
        let expected = [
            &answer.camel,
            &answer.constant,
            &answer.dot,
            &answer.kebab,
            &answer.lower,
            &answer.pascal,
            &answer.path,
            &answer.sentence,
            &answer.snake,
            &answer.title,
            &answer.upper,
        ];
        let names = [
            "camel", "constant", "dot", "kebab", "lower", "pascal", "path", "sentence", "snake",
            "title", "upper",
        ];
        for ((got, expected), name) in got.iter().zip(expected).zip(names) {
            assert_eq!(got, expected, "{name} of {input:?}");
        }
    }
}
