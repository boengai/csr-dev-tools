//! The differential test for the lines: `sort_and_process_text` against what
//! `main`'s `src/utils/text-sort.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's strings and Rust's differ: which characters are
//! whitespace, what `length` counts, what `parseFloat` reads, and how the
//! collator orders text.
//!
//! `localeCompare` is the browser's, so the corpus holds a rank for each line
//! it can sort (lines the browser calls equal share one), and the test hands
//! the logic a comparison made of them.

use std::cmp::Ordering;
use std::collections::HashMap;

use logic_text_sort::{SortMode, SortOptions, count_lines, sort_and_process_text};
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    ranks: Vec<(String, u32)>,
    /// The input, the options as bits (dedupe, no empty, trim, then the sort
    /// mode times eight), the output, and the line counts before and after.
    cases: Vec<(String, u8, String, usize, usize)>,
}

const MODES: [SortMode; 5] = [
    SortMode::Az,
    SortMode::Za,
    SortMode::LengthAsc,
    SortMode::LengthDesc,
    SortMode::Numeric,
];

#[test]
fn every_text_sorts_as_javascript_sorts_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 2000, "the corpus lost its cases");
    let ranks: HashMap<String, u32> = corpus.ranks.into_iter().collect();
    let rank = |line: &str| *ranks.get(line).expect(line);
    let locale_compare = |a: &str, b: &str| rank(a).cmp(&rank(b));
    for (input, flags, output, before, after) in corpus.cases {
        let options = SortOptions {
            remove_duplicates: flags & 1 != 0,
            remove_empty: flags & 2 != 0,
            sort_mode: MODES[usize::from(flags >> 3)],
            trim_lines: flags & 4 != 0,
        };
        let sorted = sort_and_process_text(&input, options, locale_compare);
        let case = format!("{input:?} with {options:?}");
        assert_eq!(sorted.output, output, "the output of {case}");
        assert_eq!(sorted.line_count_before, before, "lines before {case}");
        assert_eq!(sorted.line_count_after, after, "lines after {case}");
        // The Tool's note counts the lines of the source and of the output,
        // and shows only for an output that is not empty (no lines left is
        // none, where an empty text counts one).
        assert_eq!(count_lines(&input), before, "counted lines of {input:?}");
        if !output.is_empty() {
            assert_eq!(count_lines(&output), after, "counted lines of {output:?}");
        }
    }
}

/// The ranks stand for the browser's order: a few pairs it is known to give.
#[test]
fn the_corpus_holds_the_browsers_collation() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    let ranks: HashMap<String, u32> = corpus.ranks.into_iter().collect();
    let order = |a: &str, b: &str| ranks[a].cmp(&ranks[b]);
    // Lower case first, but a letter before the next letter's either case.
    assert_eq!(order("a", "A"), Ordering::Less);
    assert_eq!(order("A", "b"), Ordering::Less);
    assert_eq!(order("b", "B"), Ordering::Less);
    // An accent is a tie-break after the letters.
    assert_eq!(order("ecole", "école"), Ordering::Less);
    assert_eq!(order("école", "zoo"), Ordering::Less);
    // A soft hyphen is ignored.
    assert_eq!(order("a\u{ad}", "a"), Ordering::Equal);
}
