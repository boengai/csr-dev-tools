//! Every case in `main`'s `src/utils/word-counter.spec.ts`, with its input and
//! its answer, and the edges of the counts.

use super::*;

#[test]
fn empty_text_counts_zero() {
    let stats = count_text_stats("");
    assert_eq!(stats.characters, 0);
    assert_eq!(stats.characters_no_spaces, 0);
    assert_eq!(stats.words, 0);
    assert_eq!(stats.sentences, 0);
    assert_eq!(stats.paragraphs, 0);
    assert_eq!(stats.lines, 0);
    assert_eq!(stats.reading_time, "0 min");
    assert_eq!(stats.speaking_time, "0 min");
}

#[test]
fn characters_are_counted_with_and_without_spaces() {
    let stats = count_text_stats("hello world");
    assert_eq!(stats.characters, 11);
    assert_eq!(stats.characters_no_spaces, 10);
}

#[test]
fn words_are_counted() {
    assert_eq!(count_text_stats("hello world test").words, 3);
}

#[test]
fn sentences_are_counted() {
    assert_eq!(
        count_text_stats("Hello world. This is a test. Great!").sentences,
        3
    );
}

#[test]
fn paragraphs_are_counted() {
    assert_eq!(
        count_text_stats("First paragraph.\n\nSecond paragraph.\n\nThird paragraph.").paragraphs,
        3
    );
}

#[test]
fn lines_are_counted() {
    assert_eq!(count_text_stats("line 1\nline 2\nline 3").lines, 3);
}

#[test]
fn reading_time_is_rounded_up_to_the_minute() {
    let words = ["word"; 400].join(" ");
    let stats = count_text_stats(&words);
    assert_eq!(stats.reading_time, "2 min");
    assert_eq!(stats.speaking_time, "4 min");
}

#[test]
fn whitespace_only_text_has_no_words() {
    let stats = count_text_stats("   ");
    assert_eq!(stats.words, 0);
    assert_eq!(stats.characters, 3);
    assert_eq!(stats.characters_no_spaces, 0);
    assert_eq!(stats.reading_time, "0 min");
}

#[test]
fn a_time_under_a_minute_reads_less_than_one() {
    let stats = count_text_stats(&["w"; 199].join(" "));
    assert_eq!(stats.reading_time, "< 1 min");
    assert_eq!(stats.speaking_time, "2 min");
    assert_eq!(count_text_stats("one").reading_time, "< 1 min");
    assert_eq!(
        count_text_stats(&["w"; 129].join(" ")).speaking_time,
        "< 1 min"
    );
}

#[test]
fn a_time_on_the_minute_is_not_rounded_up_again() {
    assert_eq!(
        count_text_stats(&["w"; 200].join(" ")).reading_time,
        "1 min"
    );
    assert_eq!(
        count_text_stats(&["w"; 201].join(" ")).reading_time,
        "2 min"
    );
    assert_eq!(
        count_text_stats(&["w"; 130].join(" ")).speaking_time,
        "1 min"
    );
    assert_eq!(
        count_text_stats(&["w"; 131].join(" ")).speaking_time,
        "2 min"
    );
}

/// `String.length` counts UTF-16 code units: a character outside the BMP is
/// two.
#[test]
fn characters_are_utf16_code_units() {
    let stats = count_text_stats("😀 a");
    assert_eq!(stats.characters, 4);
    assert_eq!(stats.characters_no_spaces, 3);
}

/// `\s` holds U+FEFF and U+00A0, and not U+0085.
#[test]
fn whitespace_is_what_javascript_calls_whitespace() {
    assert_eq!(count_text_stats("a\u{feff}b").words, 2);
    assert_eq!(count_text_stats("a\u{a0}b").words, 2);
    assert_eq!(count_text_stats("a\u{3000}b").words, 2);
    assert_eq!(count_text_stats("a\u{85}b").words, 1);
    assert_eq!(count_text_stats("a\u{85}b").characters_no_spaces, 3);
}

#[test]
fn a_run_of_terminators_ends_one_sentence() {
    assert_eq!(count_text_stats("Wait... What?! Yes.").sentences, 3);
}

#[test]
fn text_with_no_terminator_is_one_sentence() {
    assert_eq!(count_text_stats("no end").sentences, 1);
}

#[test]
fn terminators_alone_are_no_sentence() {
    assert_eq!(count_text_stats("...").sentences, 0);
    assert_eq!(count_text_stats(". . . ?").sentences, 0);
}

#[test]
fn a_blank_line_with_spaces_still_separates_paragraphs() {
    assert_eq!(count_text_stats("a\n  \nb").paragraphs, 2);
    assert_eq!(count_text_stats("a\n\n\n\nb").paragraphs, 2);
    assert_eq!(count_text_stats("a\r\n\r\nb").paragraphs, 2);
}

#[test]
fn one_line_break_does_not_separate_paragraphs() {
    assert_eq!(count_text_stats("a\nb").paragraphs, 1);
    assert_eq!(count_text_stats("a \n b").paragraphs, 1);
}

#[test]
fn blank_lines_around_the_text_are_no_paragraph() {
    assert_eq!(count_text_stats("\n\na\n\n").paragraphs, 1);
    assert_eq!(count_text_stats("\n\n\n").paragraphs, 0);
}

#[test]
fn every_line_feed_adds_a_line() {
    assert_eq!(count_text_stats("a\n").lines, 2);
    assert_eq!(count_text_stats("\n").lines, 2);
    assert_eq!(count_text_stats("a\r\nb").lines, 2);
    assert_eq!(count_text_stats("one line").lines, 1);
}
