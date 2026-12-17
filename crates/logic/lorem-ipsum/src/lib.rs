//! Lorem Ipsum text, `main`'s `src/utils/lorem-ipsum.ts`. It is deterministic:
//! a word is picked by hashing its position, so the same count, unit and
//! opener always give the same text, with no source of randomness.

mod words;

use serde::{Deserialize, Serialize};

use self::words::WORDS;

/// What `main` starts the text with when asked to.
const OPENER: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit";

/// How many words [`OPENER`] has.
const OPENER_WORDS: u32 = 8;

/// The range a count is held to (`MAX_COUNT` in `LoremIpsumGenerator.tsx`).
pub const COUNT: (u8, u8) = (1, 50);

/// What a count counts.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    #[default]
    Paragraphs,
    Sentences,
    Words,
}

/// How many `count` asks for, as `main` holds it:
/// `Math.min(50, Math.max(1, Math.floor(count)))`. A count that is not a
/// number is the caller's to reject, as `main` does before it holds one.
pub fn count(count: f64) -> u32 {
    let whole = count.floor();
    let held = (COUNT.0..=COUNT.1).find(|n| f64::from(*n) >= whole);
    u32::from(held.unwrap_or(COUNT.1))
}

/// The word at `index`: `(index * 2654435761) >>> 0` picks it from the list,
/// the same product `main` takes (exact in a float up to an index of 3 million).
fn word<'a>(list: &[&'a str], index: u32) -> &'a str {
    list[index.wrapping_mul(2_654_435_761) as usize % list.len()]
}

/// A sentence of `length` words from `start`, capitalised, ending in a full
/// stop.
fn sentence(list: &[&str], length: u32, start: u32) -> String {
    let mut text = String::new();
    for index in start..start + length {
        if index > start {
            text.push(' ');
        }
        text.push_str(word(list, index));
    }
    let mut chars = text.chars();
    let first = chars.next().map(|c| c.to_ascii_uppercase());
    let mut sentence: String = first.into_iter().chain(chars).collect();
    sentence.push('.');
    sentence
}

/// `count` words, picked from position 0 on.
fn words(list: &[&str], count: u32, opener: bool) -> String {
    let pick =
        |range: std::ops::Range<u32>| -> Vec<&str> { range.map(|n| word(list, n)).collect() };
    if !opener {
        return pick(0..count).join(" ");
    }
    if count < OPENER_WORDS {
        // Fewer than the opener's words: the first of them, comma and all.
        let start: Vec<&str> = OPENER.split(' ').zip(0..count).map(|(w, _)| w).collect();
        return start.join(" ");
    }
    // The opener, then what `main` leaves after its eight words: with exactly
    // eight there is none, and the opener keeps the space it was given.
    format!("{OPENER} {}", pick(OPENER_WORDS..count).join(" "))
}

/// `count` sentences of 8 to 14 words, one space between.
fn sentences(list: &[&str], count: u32, opener: bool) -> String {
    let mut at = 0;
    let mut made: Vec<String> = Vec::new();
    for index in 0..count {
        let length = 8 + index % 7;
        made.push(sentence(list, length, at));
        at += length;
    }
    lead(&mut made, opener);
    made.join(" ")
}

/// `count` paragraphs of 4 to 7 sentences, a blank line between.
fn paragraphs(list: &[&str], count: u32, opener: bool) -> String {
    let mut at = 0;
    let mut made: Vec<String> = Vec::new();
    for p in 0..count {
        let sentence_count = 4 + p % 4;
        let mut one: Vec<String> = Vec::new();
        for s in 0..sentence_count {
            let length = 8 + (p * sentence_count + s) % 7;
            one.push(sentence(list, length, at));
            at += length;
        }
        made.push(one.join(" "));
    }
    lead(&mut made, opener);
    made.join("\n\n")
}

/// The opener, as a sentence of its own, before the first part.
fn lead(parts: &mut [String], opener: bool) {
    if let (true, Some(first)) = (opener, parts.first_mut()) {
        *first = format!("{OPENER}. {first}");
    }
}

/// `count` of a `unit`, as `main`'s `generateLoremIpsum` makes them. The caller
/// holds `count` to [`COUNT`] (see [`count`]); here none is no text.
pub fn generate(count: u32, unit: Unit, opener: bool) -> String {
    if count == 0 {
        return String::new();
    }
    let list = word_list();
    match unit {
        Unit::Words => words(&list, count, opener),
        Unit::Sentences => sentences(&list, count, opener),
        Unit::Paragraphs => paragraphs(&list, count, opener),
    }
}

/// The word list, as `main` has it.
pub fn word_list() -> Vec<&'static str> {
    WORDS.split(' ').collect()
}

#[cfg(test)]
mod tests;
