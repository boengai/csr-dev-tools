//! The differential test for the counts: `count_text_stats` against what
//! `main`'s `src/utils/word-counter.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's strings and Rust's differ: which characters are
//! whitespace, what `length` counts, and how a text splits into pieces.

use logic_word_counter::count_text_stats;
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    texts: Vec<Answer>,
}

#[derive(Deserialize)]
struct Answer {
    input: String,
    characters: usize,
    #[serde(rename = "charactersNoSpaces")]
    characters_no_spaces: usize,
    lines: usize,
    paragraphs: usize,
    #[serde(rename = "readingTime")]
    reading_time: String,
    sentences: usize,
    #[serde(rename = "speakingTime")]
    speaking_time: String,
    words: usize,
}

#[test]
fn every_text_counts_as_javascript_counts_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.texts.len() > 400, "the corpus lost its inputs");
    for answer in corpus.texts {
        let stats = count_text_stats(&answer.input);
        let input = &answer.input;
        assert_eq!(
            stats.characters, answer.characters,
            "characters of {input:?}"
        );
        assert_eq!(
            stats.characters_no_spaces, answer.characters_no_spaces,
            "characters without spaces of {input:?}"
        );
        assert_eq!(stats.lines, answer.lines, "lines of {input:?}");
        assert_eq!(
            stats.paragraphs, answer.paragraphs,
            "paragraphs of {input:?}"
        );
        assert_eq!(
            stats.reading_time, answer.reading_time,
            "reading time of {input:?}"
        );
        assert_eq!(stats.sentences, answer.sentences, "sentences of {input:?}");
        assert_eq!(
            stats.speaking_time, answer.speaking_time,
            "speaking time of {input:?}"
        );
        assert_eq!(stats.words, answer.words, "words of {input:?}");
    }
}
