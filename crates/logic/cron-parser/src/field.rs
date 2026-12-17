//! One field of an expression, as `parseField` in `main` reads it, with what
//! JavaScript's `parseInt` and `\s` make of the text.

use std::collections::BTreeSet;

/// What a field is: its name, the values it takes and the names it gives them.
pub(crate) struct Field {
    pub(crate) name: &'static str,
    pub(crate) min: i64,
    pub(crate) max: i64,
    /// The word for a value, by value, or none where a value is only a number.
    pub(crate) names: &'static [&'static str],
}

pub(crate) const MINUTE: Field = Field {
    name: "minute",
    min: 0,
    max: 59,
    names: &[],
};
pub(crate) const HOUR: Field = Field {
    name: "hour",
    min: 0,
    max: 23,
    names: &[],
};
pub(crate) const DAY_OF_MONTH: Field = Field {
    name: "day of month",
    min: 1,
    max: 31,
    names: &[],
};
pub(crate) const MONTH: Field = Field {
    name: "month",
    min: 1,
    max: 12,
    names: &[
        "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
};
pub(crate) const DAY_OF_WEEK: Field = Field {
    name: "day of week",
    min: 0,
    max: 6,
    names: &["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
};

/// What `\s` matches: Rust's `White_Space` without U+0085, and with U+FEFF.
pub(crate) fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

impl Field {
    /// The values of `raw`, or `main`'s error for it.
    pub(crate) fn read(&self, raw: &str) -> Result<Vec<i64>, String> {
        self.parse(raw)
            .ok_or_else(|| format!("Invalid {} field: \"{raw}\"", self.name))
    }

    /// The values `field` holds, in order, or `None` where it is not one of a
    /// comma-separated list of `*`, a number or a range, each with an optional
    /// `/step`.
    pub(crate) fn parse(&self, field: &str) -> Option<Vec<i64>> {
        let mut values = BTreeSet::new();
        for part in field.split(',') {
            let (range, step) = split_step(part);
            let stepped = step.is_some();
            let step = step.unwrap_or(1);
            if step < 1 {
                return None;
            }
            let (start, end) = if range == "*" {
                (self.min, self.max)
            } else if range.contains('-') {
                let (first, last) = range.split_once('-')?;
                // "1-2-3" is no range: the tail is not dropped.
                if last.contains('-') {
                    return None;
                }
                let (a, b) = (parse_int(first)?, parse_int(last)?);
                if a < self.min || b > self.max || a > b {
                    return None;
                }
                (a, b)
            } else {
                let n = parse_int(range)?;
                if n < self.min || n > self.max {
                    return None;
                }
                (n, if stepped { self.max } else { n })
            };
            // Never past the field's own largest value, however large a step or a
            // bound was written.
            let step = usize::try_from(step).unwrap_or(usize::MAX);
            values.extend((start..=end.min(self.max)).step_by(step));
        }
        Some(values.into_iter().collect())
    }
}

/// A part's range and its step: the digits after its last `/`, which the range
/// before them (at least one character) leaves to the step.
fn split_step(part: &str) -> (&str, Option<i64>) {
    match part.rsplit_once('/') {
        Some((range, digits))
            if !range.is_empty()
                && !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit()) =>
        {
            (range, Some(digits_value(digits)))
        }
        _ => (part, None),
    }
}

/// `parseInt(text, 10)` of a text with no whitespace and no `-`: an optional
/// `+` and the digits that follow it, however much follows them. `None` where
/// there are no digits.
fn parse_int(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('+').unwrap_or(text);
    let end = digits
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(digits.len());
    let digits = digits.get(..end).filter(|digits| !digits.is_empty())?;
    Some(digits_value(digits))
}

/// The value of ASCII digits, which stops at the largest number: every bound
/// is far below it, so a larger one is read as the same too-large number.
fn digits_value(digits: &str) -> i64 {
    digits.bytes().fold(0_i64, |value, digit| {
        value
            .saturating_mul(10)
            .saturating_add(i64::from(digit - b'0'))
    })
}
