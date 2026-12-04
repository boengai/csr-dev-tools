//! What XML says of characters, names and references.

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
pub(super) fn numeric(digits: &str, radix: u32) -> bool {
    !digits.is_empty()
        && digits.chars().all(|digit| digit.is_digit(radix))
        && u32::from_str_radix(digits, radix)
            .ok()
            .and_then(char::from_u32)
            .is_some_and(is_char)
}
