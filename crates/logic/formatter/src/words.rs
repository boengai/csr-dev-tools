//! The characters of a name or a number, as the minifier's tokens read them.

/// Whether a character is whitespace to JavaScript and is not to `char::is_whitespace`.
pub(crate) fn is_bom(c: char) -> bool {
    c == '\u{feff}'
}

/// A character of a name or a number.
pub(crate) fn is_word(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#' | '\\')
    } else {
        !c.is_whitespace() && !is_bom(c)
    }
}

/// How many of `chars` are the word or number that starts them. A number takes
/// one `.` (`1.`, `1.5`; in `1..toString` the second is a member's), a name none
/// (`a.b` is two words). An exponent's sign is no part of it: the `+` is read as
/// an operator and the digits after it as an operand, which ends the same way.
pub(crate) fn word_len(chars: &[char]) -> usize {
    let mut dot = !chars.first().is_some_and(char::is_ascii_digit);
    chars
        .iter()
        .take_while(|&&c| is_word(c) || (c == '.' && !std::mem::replace(&mut dot, true)))
        .count()
}
