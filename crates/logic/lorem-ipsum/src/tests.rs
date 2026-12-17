//! `main`'s `src/utils/lorem-ipsum.spec.ts`, case by case, then the exact text
//! `main` makes for small counts. `tests/javascript.rs` holds the rest to Node.

use super::*;

const FULL_OPENER: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit";

// should return empty string for count 0
#[test]
fn a_count_of_none_is_no_text() {
    assert_eq!(generate(0, Unit::Paragraphs, false), "");
    assert_eq!(generate(0, Unit::Sentences, true), "");
    assert_eq!(generate(0, Unit::Words, true), "");
}

// should generate correct number of words
#[test]
fn it_makes_the_words_asked_for() {
    let text = generate(10, Unit::Words, false);
    assert_eq!(text.split(' ').count(), 10);
}

// should generate correct number of paragraphs
#[test]
fn it_makes_the_paragraphs_asked_for() {
    let text = generate(3, Unit::Paragraphs, false);
    assert_eq!(text.split("\n\n").count(), 3);
}

// should start with Lorem ipsum when enabled
#[test]
fn a_paragraph_starts_with_the_opener_when_asked() {
    assert!(generate(1, Unit::Paragraphs, true).starts_with("Lorem ipsum dolor sit amet"));
}

// should not prepend Lorem ipsum opener when disabled
#[test]
fn nothing_is_prepended_when_it_is_not_asked_for() {
    assert!(!generate(1, Unit::Paragraphs, false).starts_with(FULL_OPENER));
}

// should generate sentences
#[test]
fn it_makes_the_sentences_asked_for() {
    let text = generate(3, Unit::Sentences, false);
    let sentences = text.split('.').filter(|s| !s.trim().is_empty());
    assert!(sentences.count() >= 3);
}

// should start words with Lorem ipsum when enabled and enough words
#[test]
fn words_start_with_the_opener_when_there_are_enough() {
    assert!(generate(10, Unit::Words, true).starts_with("Lorem ipsum dolor sit amet"));
}

#[test]
fn the_same_options_always_give_the_same_text() {
    for unit in [Unit::Paragraphs, Unit::Sentences, Unit::Words] {
        assert_eq!(generate(7, unit, true), generate(7, unit, true));
    }
}

#[test]
fn words_are_picked_by_their_position() {
    assert_eq!(generate(1, Unit::Words, false), "lorem");
    assert_eq!(generate(3, Unit::Words, false), "lorem fugiat cupiditate");
}

/// With the opener on, words are the opener's first, up to its eight.
#[test]
fn fewer_words_than_the_opener_are_its_first() {
    assert_eq!(generate(1, Unit::Words, true), "Lorem");
    assert_eq!(
        generate(5, Unit::Words, true),
        "Lorem ipsum dolor sit amet,"
    );
    assert_eq!(
        generate(7, Unit::Words, true),
        "Lorem ipsum dolor sit amet, consectetur adipiscing"
    );
}

/// `main` joins what is left after the eight words to the opener with a space,
/// so exactly eight words end in one.
#[test]
fn eight_words_are_the_opener_and_the_space_after_it() {
    assert_eq!(generate(8, Unit::Words, true), format!("{FULL_OPENER} "));
    assert_eq!(
        generate(9, Unit::Words, true),
        format!("{FULL_OPENER} nemo")
    );
}

#[test]
fn a_sentence_is_capitalised_and_ends_in_a_full_stop() {
    assert_eq!(
        generate(1, Unit::Sentences, false),
        "Lorem fugiat cupiditate perferendis cumque consectetur occaecat minima."
    );
}

/// The opener is a sentence of its own, before the first.
#[test]
fn the_opener_leads_the_first_sentence() {
    assert_eq!(
        generate(2, Unit::Sentences, true),
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Lorem fugiat cupiditate \
         perferendis cumque consectetur occaecat minima. Nemo sequi eiusmod culpa quod ipsam \
         aspernatur et anim."
    );
}

/// Sentences are 8 to 14 words, going 8, 9, ... 14, 8 again.
#[test]
fn sentences_run_from_eight_to_fourteen_words() {
    let text = generate(8, Unit::Sentences, false);
    let lengths: Vec<usize> = text
        .split(". ")
        .map(|sentence| sentence.split(' ').count())
        .collect();
    assert_eq!(lengths, [8, 9, 10, 11, 12, 13, 14, 8]);
}

/// Paragraphs are 4 to 7 sentences, going 4, 5, 6, 7, 4 again, and are
/// separated by a blank line.
#[test]
fn paragraphs_run_from_four_to_seven_sentences() {
    let text = generate(5, Unit::Paragraphs, false);
    let counts: Vec<usize> = text
        .split("\n\n")
        .map(|paragraph| paragraph.matches('.').count())
        .collect();
    assert_eq!(counts, [4, 5, 6, 7, 4]);
}

#[test]
fn two_paragraphs_are_as_main_makes_them() {
    let text = generate(2, Unit::Paragraphs, false);
    let (first, second) = text.split_once("\n\n").unwrap();
    assert!(first.starts_with("Lorem fugiat cupiditate perferendis"));
    assert!(first.ends_with("repudiandae unde magna aute atque tenetur."));
    assert!(second.starts_with("Nam pretium velit molestias maiores"));
    assert!(second.ends_with("obcaecati reiciendis optio amet fugiat animi perferendis."));
    assert_eq!(first.matches('.').count(), 4);
    assert_eq!(second.matches('.').count(), 5);
}

/// The opener leads the first paragraph only.
#[test]
fn the_opener_leads_the_first_paragraph_only() {
    let text = generate(3, Unit::Paragraphs, true);
    let parts: Vec<&str> = text.split("\n\n").collect();
    assert!(parts[0].starts_with(&format!("{FULL_OPENER}. Lorem fugiat")));
    assert!(!parts[1].contains("ipsum dolor sit amet,"));
    assert!(!parts[2].contains("ipsum dolor sit amet,"));
}

#[test]
fn the_word_list_has_198_words_and_repeats_magna() {
    let list = word_list();
    assert_eq!(list.len(), 198);
    assert_eq!(list.iter().filter(|word| **word == "magna").count(), 2);
    assert_eq!(list.first(), Some(&"lorem"));
    assert_eq!(list.last(), Some(&"facilisis"));
    assert!(list.iter().all(|word| !word.is_empty() && word.is_ascii()));
}

#[test]
fn the_opener_is_eight_words() {
    assert_eq!(OPENER.split(' ').count(), OPENER_WORDS as usize);
}

/// `Math.min(50, Math.max(1, Math.floor(count)))`.
#[test]
fn a_count_is_held_to_one_to_fifty() {
    assert_eq!(count(0.0), 1);
    assert_eq!(count(-7.0), 1);
    assert_eq!(count(-0.5), 1);
    assert_eq!(count(1.0), 1);
    assert_eq!(count(1.9), 1);
    assert_eq!(count(2.0), 2);
    assert_eq!(count(3.7), 3);
    assert_eq!(count(49.9), 49);
    assert_eq!(count(50.0), 50);
    assert_eq!(count(50.9), 50);
    assert_eq!(count(51.0), 50);
    assert_eq!(count(1e300), 50);
    assert_eq!(count(f64::INFINITY), 50);
    assert_eq!(count(f64::NEG_INFINITY), 1);
}

#[test]
fn a_unit_is_saved_as_main_saves_it() {
    for (unit, text) in [
        (Unit::Paragraphs, "\"paragraphs\""),
        (Unit::Sentences, "\"sentences\""),
        (Unit::Words, "\"words\""),
    ] {
        assert_eq!(serde_json::to_string(&unit).unwrap(), text);
        assert_eq!(serde_json::from_str::<Unit>(text).unwrap(), unit);
    }
    assert_eq!(Unit::default(), Unit::Paragraphs);
}
