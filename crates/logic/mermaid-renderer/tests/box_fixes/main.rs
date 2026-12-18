//! The `box` rule over many sources: the cases in `box_fixes.json`, which the
//! real Mermaid parses too (`javascript/box-fixes.dom.spec.ts`), and sources
//! that are made up and checked against what they were made from.

mod cases;
mod lossless;

use std::collections::HashMap;

use logic_mermaid_renderer::{Rule, suggest_fix};

/// What the `box` rule rewrites `code` to, if it does; never `code` itself.
fn box_fix(code: &str) -> Option<String> {
    let fix = suggest_fix(code, "boom").filter(|fix| fix.rule == Rule::BoxWithMessages)?;
    assert_ne!(
        fix.source, code,
        "{code:?} was offered a fix that changes nothing"
    );
    Some(fix.source)
}

/// How many times each word (a run of letters and digits) is in `text`.
fn words(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        *counts.entry(word).or_default() += 1;
    }
    counts
}

/// The words of `source`, `box` apart, that `fixed` has fewer times.
fn lost_words<'a>(source: &'a str, fixed: &str) -> Vec<&'a str> {
    let kept = words(fixed);
    let mut lost: Vec<&str> = words(source)
        .into_iter()
        .filter(|(word, count)| {
            !word.eq_ignore_ascii_case("box") && kept.get(word).copied().unwrap_or(0) < *count
        })
        .map(|(word, _)| word)
        .collect();
    lost.sort_unstable();
    lost
}
