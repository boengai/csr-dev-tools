//! The differential test: the word list, the count's hold and the text itself
//! against `main`'s `src/utils/lorem-ipsum.ts` and `LoremIpsumGenerator.tsx` as
//! Node runs them, over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus. The text has no randomness to share: it is a function of
//! the count, the unit and the opener. A count is written as text in the
//! corpus, as `String` writes it.

use logic_lorem_ipsum::{Unit, count, generate, word_list};
use serde::Deserialize;

#[derive(Deserialize)]
struct Count {
    input: String,
    count: u32,
}

#[derive(Deserialize)]
struct Answer {
    count: u32,
    opener: bool,
    text: String,
    unit: Unit,
}

#[derive(Deserialize)]
struct Corpus {
    words: Vec<String>,
    counts: Vec<Count>,
    texts: Vec<Answer>,
}

#[test]
fn the_word_list_is_main_s_in_its_order() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert_eq!(word_list(), corpus.words);
}

#[test]
fn every_count_is_held_as_main_holds_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.counts.len() > 150, "the corpus lost its counts");
    for answer in corpus.counts {
        let input = &answer.input;
        assert_eq!(count(input.parse().unwrap()), answer.count, "{input:?}");
    }
}

#[test]
fn every_text_is_main_s_to_the_letter() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.texts.len() > 250, "the corpus lost its texts");
    for answer in corpus.texts {
        let Answer {
            count,
            opener,
            text,
            unit,
        } = answer;
        assert_eq!(
            generate(count, unit, opener),
            text,
            "{count} {unit:?} {opener}"
        );
    }
}
