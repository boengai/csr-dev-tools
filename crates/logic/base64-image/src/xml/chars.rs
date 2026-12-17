//! What XML says of characters, names and references.

use std::collections::HashSet;

/// Which characters XML 1.0 allows.
pub(super) fn is_char(letter: char) -> bool {
    matches!(letter, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// Where the name at the start of `text` ends, or `None` if none starts it.
pub(super) fn name_end(text: &str) -> Option<usize> {
    let mut letters = text.char_indices();
    let (_, first) = letters.next()?;
    if !(first.is_alphabetic() || matches!(first, '_' | ':')) {
        return None;
    }
    let continues = |letter: char| {
        letter.is_alphanumeric() || matches!(letter, '_' | ':' | '-' | '.' | '\u{b7}')
    };
    Some(
        letters
            .find(|&(_, letter)| !continues(letter))
            .map_or(text.len(), |(at, _)| at),
    )
}

/// A name of one part or of a prefix and a part, none of them empty.
pub(super) fn qualified(name: &str) -> bool {
    let mut parts = name.split(':');
    let (first, second) = (parts.next(), parts.next());
    parts.next().is_none()
        && first.is_some_and(|part| !part.is_empty())
        && second.is_none_or(|part| !part.is_empty())
}

pub(super) fn blank(letter: &str) -> bool {
    letter.starts_with([' ', '\t', '\r', '\n'])
}

/// `xmlns` and `xmlns:prefix` of an element's attributes.
pub(super) fn declarations<'a>(attributes: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    attributes
        .iter()
        .filter_map(|&(key, value)| match key.strip_prefix("xmlns") {
            Some("") => Some(("", value)),
            Some(prefixed) => prefixed.strip_prefix(':').map(|prefix| (prefix, value)),
            None => None,
        })
        .collect()
}

/// A character reference's digits, in `radix`, of a character XML allows.
fn numeric(digits: &str, radix: u32) -> bool {
    !digits.is_empty()
        && digits.chars().all(|digit| digit.is_digit(radix))
        && u32::from_str_radix(digits, radix)
            .ok()
            .and_then(char::from_u32)
            .is_some_and(is_char)
}

/// Every `&` of `text` starts a reference that is one of the five, a character
/// that XML allows or an entity the document type declared.
pub(super) fn references_ok(text: &str, entities: &HashSet<&str>) -> bool {
    text.split('&').skip(1).all(|after| {
        let Some((reference, _)) = after.split_once(';') else {
            return false;
        };
        if let Some(digits) = reference.strip_prefix("#x") {
            numeric(digits, 16)
        } else if let Some(digits) = reference.strip_prefix('#') {
            numeric(digits, 10)
        } else {
            matches!(reference, "lt" | "gt" | "amp" | "apos" | "quot")
                || entities.contains(reference)
        }
    })
}
