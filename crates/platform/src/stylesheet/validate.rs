//! What a name, an offset, a property and a value must be before the browser
//! sees them.

use super::Invalid;

/// The longest name, property or value text taken.
const MAX_LEN: usize = 256;

/// Words that cannot name a `@keyframes` rule.
const RESERVED: [&str; 7] = [
    "none",
    "default",
    "initial",
    "inherit",
    "unset",
    "revert",
    "revert-layer",
];

fn invalid(what: &'static str) -> Invalid {
    Invalid { what }
}

/// A plain identifier: an ASCII letter or `_` first (after one optional `-`),
/// then ASCII letters, digits, `_` and `-`, and not a reserved word.
pub(super) fn name(text: &str) -> Result<String, Invalid> {
    let body = text.strip_prefix('-').unwrap_or(text);
    let mut chars = body.chars();
    let starts = chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_');
    let rest = chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !starts || !rest || text.len() > MAX_LEN {
        return Err(invalid("a keyframes name that is not a plain identifier"));
    }
    if RESERVED.iter().any(|word| text.eq_ignore_ascii_case(word)) {
        return Err(invalid("a keyframes name that is a reserved word"));
    }
    Ok(text.to_owned())
}

/// A percentage: finite, from 0 to 100, written as Rust writes it, which
/// never uses an exponent. A negative zero is a zero.
pub(super) fn offset(percent: f64) -> Result<String, Invalid> {
    if !percent.is_finite() || !(0.0..=100.0).contains(&percent) {
        return Err(invalid("a keyframe offset outside 0 to 100"));
    }
    Ok(format!("{}%", percent + 0.0))
}

/// A property name: ASCII lowercase letters and hyphens, a letter first.
pub(super) fn property(text: &str) -> Result<String, Invalid> {
    let starts = text.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    let rest = text.chars().all(|c| c.is_ascii_lowercase() || c == '-');
    if !starts || !rest || text.len() > MAX_LEN {
        return Err(invalid(
            "a property name that is not lowercase letters and hyphens",
        ));
    }
    Ok(text.to_owned())
}

/// A value: not blank, and with nothing that could end a declaration or a rule.
/// The browser parses what is left as the value of one property and drops it
/// when it is not one.
pub(super) fn value(text: &str) -> Result<String, Invalid> {
    if text.trim().is_empty() || text.len() > MAX_LEN {
        return Err(invalid("a blank or over-long value"));
    }
    if text.contains(['{', '}', ';']) || text.contains("/*") {
        return Err(invalid("a value that could end its declaration or rule"));
    }
    Ok(text.to_owned())
}
