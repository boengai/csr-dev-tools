//! `JSON.stringify` writes half an emoji as a lone `\ud83d` escape, which no
//! Rust string can hold and `serde_json` refuses with the whole document
//! (ADR-0032 decision 4).

use std::ops::RangeInclusive;

const HIGH: RangeInclusive<u16> = 0xD800..=0xDBFF;
const LOW: RangeInclusive<u16> = 0xDC00..=0xDFFF;

/// The code unit a `\uXXXX` escape names, `text` starting after its `\`.
fn code_unit(text: &str) -> Option<u16> {
    let hex = text.strip_prefix('u')?.get(..4)?;
    let all_hex = hex.bytes().all(|digit| digit.is_ascii_hexdigit());
    all_hex.then(|| u16::from_str_radix(hex, 16).ok()).flatten()
}

/// `text` with each unpaired surrogate escape rewritten to U+FFFD. Every
/// other escape, an escaped backslash among them, is left as it is.
pub(crate) fn replace_lone_surrogates(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('\\') {
        out.push_str(before);
        out.push('\\');
        // How many bytes after the `\` this escape, or pair of them, takes.
        let (taken, lone) = match code_unit(after) {
            Some(unit) if HIGH.contains(&unit) => {
                let next = after.get(5..).and_then(|next| next.strip_prefix('\\'));
                let paired = next
                    .and_then(code_unit)
                    .is_some_and(|unit| LOW.contains(&unit));
                if paired { (11, false) } else { (5, true) }
            }
            Some(unit) => (5, LOW.contains(&unit)),
            // Any other escape is its one character: `\\`, `\n`, `\"`.
            None => (after.chars().next().map_or(0, char::len_utf8), false),
        };
        let (escape, tail) = after.split_at_checked(taken).unwrap_or((after, ""));
        out.push_str(if lone { "ufffd" } else { escape });
        rest = tail;
    }
    out.push_str(rest);
    out
}
