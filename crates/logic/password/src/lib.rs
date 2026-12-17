//! Passwords, `main`'s `src/utils/password.ts`: a length, and the character
//! sets to draw from. With no source of randomness here, the numbers the
//! caller supplies fix the output (ADR-0035 §2), as for `logic-uuid`.

const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{}|;:',./<>?~`";

/// The length of a password whose length is not a number.
const DEFAULT_LENGTH: usize = 16;

/// The range a password's length is held to.
pub const LENGTH: (u8, u8) = (8, 128);

/// The range a number of passwords is held to.
pub const COUNT: (u8, u8) = (1, 20);

/// A set of characters a password may draw from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Uppercase,
    Lowercase,
    Digits,
    Symbols,
}

impl Set {
    fn characters(self) -> &'static [u8] {
        match self {
            Self::Uppercase => UPPERCASE,
            Self::Lowercase => LOWERCASE,
            Self::Digits => DIGITS,
            Self::Symbols => SYMBOLS,
        }
    }
}

/// `value` as a whole number held to `range`: `Math.floor`, then no lower than
/// its first number and no higher than its last. A `value` that is not a
/// number is the last.
fn held(value: f64, (first, last): (u8, u8)) -> usize {
    let whole = value.floor();
    let held = (first..=last).find(|n| f64::from(*n) >= whole);
    usize::from(held.unwrap_or(last))
}

/// How many passwords `count` asks for, held to [`COUNT`].
pub fn count(count: f64) -> usize {
    held(count, COUNT)
}

/// A number from `0` up to `max`, every one as likely as the others: a draw in
/// the uneven tail of 2³² is thrown away, since `% max` would favour the low
/// numbers.
fn below<E>(max: usize, next: &mut impl FnMut() -> Result<u32, E>) -> Result<usize, E> {
    let max = u64::try_from(max).unwrap_or(u64::MAX);
    let limit = (0x1_0000_0000 / max) * max;
    loop {
        let draw = u64::from(next()?);
        if draw < limit {
            return Ok(usize::try_from(draw % max).unwrap_or_default());
        }
    }
}

/// One of `set`, drawn at random. `set` has characters.
fn pick<E>(set: &[u8], next: &mut impl FnMut() -> Result<u32, E>) -> Result<u8, E> {
    let index = below(set.len(), next)?;
    Ok(set.get(index).copied().unwrap_or_default())
}

/// A password of `length` characters, held to [`LENGTH`] (16 when it is not a
/// number), with a character of each of `sets`, in the order given. With no
/// set it draws from the lowercase letters, as `main` does. `next` gives
/// random numbers up to 2³²; its first error is the result. The same numbers
/// give the same password.
pub fn generate<E>(
    length: f64,
    sets: &[Set],
    mut next: impl FnMut() -> Result<u32, E>,
) -> Result<String, E> {
    let length = if length.is_nan() {
        DEFAULT_LENGTH
    } else {
        held(length, LENGTH)
    };
    let sets: Vec<&[u8]> = if sets.is_empty() {
        vec![LOWERCASE]
    } else {
        sets.iter().map(|set| set.characters()).collect()
    };
    let mut chars = Vec::with_capacity(length);
    for set in &sets {
        chars.push(pick(set, &mut next)?);
    }
    let pool = sets.concat();
    while chars.len() < length {
        chars.push(pick(&pool, &mut next)?);
    }
    // Fisher–Yates, from the end.
    for last in (1..chars.len()).rev() {
        let other = below(last + 1, &mut next)?;
        chars.swap(last, other);
    }
    Ok(chars.into_iter().map(char::from).collect())
}

#[cfg(test)]
mod tests;
