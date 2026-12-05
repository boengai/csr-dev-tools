//! The sources whose Minify answer is not `main`'s on purpose (#750). `main`
//! minifies every whitespace run outside a string or template to a space, so a
//! tab inside a regular-expression literal becomes a space and the literal
//! matches something else (the bug on `main` is #751). `logic-formatter` keeps
//! that tab; this list is where the difference is held, each answering as
//! stated, with the corpus holding `main`'s answer. Every other source, and
//! every other setting of these two, still answers as `main`.

use super::javascript::{answers, corpus};
use super::*;

struct Difference {
    source: &'static str,
    /// What `main` answered under Minify, as the corpus holds it.
    main: &'static str,
    /// What the Tool answers under Minify.
    ours: &'static str,
    /// The note under the result, which both answers share (a tab and a space
    /// are one byte).
    note: &'static str,
    reason: &'static str,
}

const DIFFERENCES: [Difference; 2] = [
    Difference {
        source: "${|%${/\t/b//\t\u{2028}'\"%\r\n,",
        main: "${|%${/ /b '\"%\r\n,",
        ours: "${|%${/\t/b '\"%\r\n,",
        note: "22 B → 17 B (22.7% savings)",
        reason: "the tab of the regex /<TAB>/ is kept",
    },
    Difference {
        source: "é😀(${\u{a0}/|😀*`${a}`\t/re/g}b]\u{a0}",
        main: "é😀(${ /|😀*`${a}` /re/g}b]",
        ours: "é😀(${ /|😀*`${a}`\t/re/g}b]",
        note: "35 B → 32 B (8.6% savings)",
        reason: "the tab inside the regex after `${` is kept",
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
        assert_eq!(case.minify_note, difference.note, "{context}");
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
    for difference in &DIFFERENCES {
        assert_eq!(
            difference.ours.replace('\t', " "),
            difference.main,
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
