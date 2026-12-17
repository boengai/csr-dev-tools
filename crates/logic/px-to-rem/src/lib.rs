//! PX to REM's arithmetic, `main`'s `src/utils/unit.ts`: a length in pixels
//! as a length in root font sizes, and back, and the boxes a change to one of
//! the three leaves.
//!
//! The numbers are read, rounded and written as JavaScript does, with the
//! helpers `logic-aspect-ratio` already has for that.

mod fixed;

pub use fixed::round_to_micro;
pub use logic_aspect_ratio::{is_blank, to_js_string, to_number};

/// Which box was changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Px,
    Rem,
    Base,
}

/// A length box: the one edited last decides which follows a change of the
/// base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Px,
    Rem,
}

/// The three boxes as typed. `main`'s `PxRemInput`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub source: Source,
    pub px: String,
    pub rem: String,
    pub base: String,
    pub last_edited: Side,
}

/// The three boxes after a solve. `main`'s `PxRemOutput`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub px: String,
    pub rem: String,
    pub base: String,
}

/// Why a solve gave no output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Base,
    Px,
    Rem,
}

impl Error {
    /// The message `main` shows.
    pub const fn message(self) -> &'static str {
        match self {
            Self::Base => "Base font size must be a positive number (e.g., 16)",
            Self::Px => "Enter a valid PX value (e.g., 16)",
            Self::Rem => "Enter a valid REM value (e.g., 1)",
        }
    }
}

/// `px` pixels as root font sizes, to 6 places.
pub fn px_to_rem(px: f64, base: f64) -> f64 {
    round_to_micro(px / base)
}

/// `rem` root font sizes as pixels, to 6 places.
pub fn rem_to_px(rem: f64, base: f64) -> f64 {
    round_to_micro(rem * base)
}

/// The boxes with the REM one worked out from the PX one.
fn from_px(input: &Input, base: f64) -> Result<Output, Error> {
    let px = to_number(&input.px);
    if px.is_nan() {
        return Err(Error::Px);
    }
    Ok(Output {
        px: input.px.clone(),
        rem: to_js_string(px_to_rem(px, base)),
        base: input.base.clone(),
    })
}

/// The boxes with the PX one worked out from the REM one.
fn from_rem(input: &Input, base: f64) -> Result<Output, Error> {
    let rem = to_number(&input.rem);
    if rem.is_nan() {
        return Err(Error::Rem);
    }
    Ok(Output {
        px: to_js_string(rem_to_px(rem, base)),
        rem: input.rem.clone(),
        base: input.base.clone(),
    })
}

/// What the three boxes hold after `input.source`'s box was changed. A change
/// of the base works the other length out again from the one edited last, if
/// that one has something in it.
///
/// # Errors
///
/// The base is not a number above 0, or the box worked from is not a number.
pub fn solve(input: &Input) -> Result<Output, Error> {
    // A blank base reads as 0, so it is not above 0 either.
    let base = Some(to_number(&input.base))
        .filter(|base| *base > 0.0)
        .ok_or(Error::Base)?;
    match (input.source, input.last_edited) {
        (Source::Px, _) => from_px(input, base),
        (Source::Rem, _) => from_rem(input, base),
        (Source::Base, Side::Px) if !is_blank(&input.px) => from_px(input, base),
        (Source::Base, Side::Rem) if !is_blank(&input.rem) => from_rem(input, base),
        (Source::Base, _) => Ok(Output {
            px: input.px.clone(),
            rem: input.rem.clone(),
            base: input.base.clone(),
        }),
    }
}

#[cfg(test)]
mod tests;
