//! The sources whose Minify answer is not `main`'s on purpose (#750, #785).
//! `main` minifies every whitespace run outside a string or template to a
//! space, so a tab inside a regular-expression literal becomes a space and the
//! literal matches something else (the bug on `main` is #751). `logic-formatter`
//! keeps that tab; this list is where the difference is held, each answering as
//! stated, with the corpus holding `main`'s answer. `main` also reads the
//! closing `/` of a regex and a `*` after it as the start of a comment, and so
//! drops what follows; `logic-formatter` reads the regex and then what follows
//! it, as JavaScript does. Every other source, and every other setting of
//! these, still answers as `main`.

use super::javascript::{answers, corpus};
use super::*;

struct Difference {
    source: &'static str,
    /// What `main` answered under Minify, as the corpus holds it.
    main: &'static str,
    /// What the Tool answers under Minify.
    ours: &'static str,
    /// What `main` showed under its result, as the corpus holds it.
    main_note: &'static str,
    /// The note under the Tool's result: the same as `main`'s when the only
    /// difference is a tab for a space (one byte each).
    note: &'static str,
    /// Whether the answers differ only by that tab: `ours` with each tab a space
    /// is `main`'s answer.
    tab_only: bool,
    reason: &'static str,
}

const DIFFERENCES: [Difference; 3] = [
    Difference {
        source: "${|%${/\t/b//\t\u{2028}'\"%\r\n,",
        main: "${|%${/ /b '\"%\r\n,",
        ours: "${|%${/\t/b '\"%\r\n,",
        main_note: "22 B → 17 B (22.7% savings)",
        note: "22 B → 17 B (22.7% savings)",
        reason: "the tab of the regex /<TAB>/ is kept",
        tab_only: true,
    },
    Difference {
        source: "é😀(${\u{a0}/|😀*`${a}`\t/re/g}b]\u{a0}",
        main: "é😀(${ /|😀*`${a}` /re/g}b]",
        ours: "é😀(${ /|😀*`${a}`\t/re/g}b]",
        main_note: "35 B → 32 B (8.6% savings)",
        note: "35 B → 32 B (8.6% savings)",
        reason: "the tab inside the regex after `${` is kept",
        tab_only: true,
    },
    Difference {
        source: "${/b&@<areturn=> \t-/*",
        main: "${/b&@<areturn=> -",
        ours: "${/b&@<areturn=> \t-/*",
        main_note: "21 B → 18 B (14.3% savings)",
        note: "21 B → 21 B (0.0% savings)",
        reason: "the tab of the regex /b&@<areturn=> <TAB>-/ is kept, and the `*` after it is not a comment that drops the rest",
        tab_only: false,
    },
];

/// Whether `source` is one of the listed differences.
pub(super) fn is_listed(source: &str) -> bool {
    DIFFERENCES
        .iter()
        .any(|difference| difference.source == source)
}

#[test]
fn each_difference_comes_out_as_stated() {
    let cases = corpus().cases;
    for difference in &DIFFERENCES {
        let case = cases
            .iter()
            .find(|case| case.source == difference.source)
            .unwrap_or_else(|| panic!("not in the corpus: {:?}", difference.source));
        let context = format!("{:?}: {}", difference.source, difference.reason);
        assert_eq!(case.minify, difference.main, "{context}");
        assert_eq!(case.minify_note, difference.main_note, "{context}");
        let made = &answers(difference.source)[0];
        assert_eq!(made, difference.ours, "{context}");
        assert_eq!(savings::note(difference.source, made), difference.note);
        assert_ne!(difference.main, difference.ours, "{context}");
    }
}

/// The only change is the tab: the two answers are the same text with a space
/// where the Tool keeps a tab.
#[test]
fn the_tab_is_the_only_difference() {
    for difference in DIFFERENCES.iter().filter(|difference| difference.tab_only) {
        assert_eq!(
            difference.ours.replace('\t', " "),
            difference.main,
            "{}",
            difference.reason
        );
        assert_eq!(
            difference.note, difference.main_note,
            "{}",
            difference.reason
        );
    }
}

/// The other three settings answer as `main` for the listed sources: the
/// shared loop holds them to the corpus.
#[test]
fn the_listed_sources_are_in_the_corpus_once() {
    let cases = corpus().cases;
    for difference in &DIFFERENCES {
        let found = cases
            .iter()
            .filter(|case| case.source == difference.source)
            .count();
        assert_eq!(found, 1, "{:?}", difference.source);
    }
}

/// The third is the other kind: a regex whose closing `/` a `*` follows. `main`
/// reads `/*` as a block comment that never ends, so it drops the rest of the
/// source; the Tool reads the regex, which holds a tab, and then a `*`, so the
/// source is kept whole.
#[test]
fn a_regex_that_a_comment_touches_is_read_before_the_comment() {
    let difference = &DIFFERENCES[2];
    assert!(!difference.tab_only);
    assert_eq!(difference.ours, difference.source);
    assert!(difference.main.len() < difference.source.len());
    assert!(
        difference
            .source
            .starts_with(difference.main.trim_end_matches('-'))
    );
}
