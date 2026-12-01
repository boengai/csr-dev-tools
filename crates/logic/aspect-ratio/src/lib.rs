//! Aspect Ratio Calculator's arithmetic, `main`'s `src/utils/aspect-ratio.ts`:
//! the simplest form of a width and a height, the side a ratio gives, and the
//! fields a change to one of the three boxes leaves.

mod number;

pub use number::{round, to_js_string, to_number, trim_js};

/// A side of the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dimension {
    Width,
    Height,
}

/// A ratio as a width over a height. A decimal such as `1.778` is `w` over 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ratio {
    pub w: f64,
    pub h: f64,
}

/// Which box was changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Width,
    Height,
    Ratio,
}

/// The three boxes as typed, and what decides which of them follows a change:
/// the lock, and the box edited last. `main`'s `AspectRatioInput`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub source: Source,
    pub width: String,
    pub height: String,
    pub ratio: String,
    pub locked: Option<Dimension>,
    pub last_edited: Dimension,
}

/// The three boxes after a solve. `main`'s `AspectRatioOutput`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub width: String,
    pub height: String,
    pub ratio: String,
}

/// Why a solve gave no output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidWidth,
    InvalidHeight,
    InvalidRatio,
    /// A dimension that is infinite: `main`'s Euclid recursion never ends on
    /// it, and V8 gives up with this message.
    CallStackExceeded,
}

impl Error {
    /// The message `main` shows.
    pub const fn message(self) -> &'static str {
        match self {
            Self::InvalidWidth => "Enter a valid width (e.g., 1920)",
            Self::InvalidHeight => "Enter a valid height (e.g., 1080)",
            Self::InvalidRatio => "Enter a valid ratio (e.g., 16:9 or 1.778)",
            Self::CallStackExceeded => "Maximum call stack size exceeded",
        }
    }
}

/// Whether `text` is empty once JavaScript's `trim` has run: what `main`
/// reads as a cleared box.
pub fn is_blank(text: &str) -> bool {
    trim_js(text).is_empty()
}

/// How many remainders Euclid's algorithm takes on two floats at most: a
/// pair of finite floats ends in under 1,500, and `main`'s recursion would
/// run out of stack long before this many.
const MAX_STEPS: usize = 10_000;

/// The greatest common divisor, by Euclid's remainders on numbers, as `main`'s
/// recursion runs them: the remainder of an infinite number, or by NaN, is
/// NaN, which is never 0, so the recursion never ends.
fn gcd(mut a: f64, mut b: f64) -> Result<f64, Error> {
    for _ in 0..MAX_STEPS {
        if b == 0.0 {
            return Ok(a);
        }
        let rest = a % b;
        if rest.is_nan() {
            break;
        }
        (a, b) = (b, rest);
    }
    Err(Error::CallStackExceeded)
}

/// `width:height` in lowest terms, from the dimensions rounded; empty when
/// either rounds to nothing or below. (`main` also tests each for `<= 0`
/// first, which rounding to `<= 0` makes no different.)
pub fn simplify_ratio(width: f64, height: f64) -> Result<String, Error> {
    let (w, h) = (round(width), round(height));
    if w <= 0.0 || h <= 0.0 {
        return Ok(String::new());
    }
    let divisor = gcd(w, h)?;
    Ok(format!(
        "{}:{}",
        to_js_string(w / divisor),
        to_js_string(h / divisor)
    ))
}

/// The side `solve_for` of a picture whose other side is `known`, at the ratio
/// `ratio_w`:`ratio_h`; 0 when any of the three is not above 0.
pub fn calculate_dimension(known: f64, ratio_w: f64, ratio_h: f64, solve_for: Dimension) -> f64 {
    if ratio_w <= 0.0 || ratio_h <= 0.0 || known <= 0.0 {
        return 0.0;
    }
    match solve_for {
        Dimension::Height => (known / ratio_w) * ratio_h,
        Dimension::Width => (known / ratio_h) * ratio_w,
    }
}

/// `16:9` or a decimal such as `1.778`; `None` for anything else, a side that
/// is not above 0, or more than one colon.
pub fn parse_ratio(input: &str) -> Option<Ratio> {
    let trimmed = trim_js(input);
    if trimmed.is_empty() {
        return None;
    }
    let (w, h) = if trimmed.contains(':') {
        let mut parts = trimmed.split(':');
        let (w, h) = (parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        (to_number(w), to_number(h))
    } else {
        (to_number(trimmed), 1.0)
    };
    // `!(x > 0.0)` is `isNaN(x) || x <= 0`.
    (w > 0.0 && h > 0.0).then_some(Ratio { w, h })
}

/// A dimension box read as a number above 0.
fn positive(text: &str) -> Option<f64> {
    let number = to_number(text);
    (number > 0.0).then_some(number)
}

/// The other side at `ratio`, rounded and as text.
fn side_at(known: f64, ratio: Ratio, solve_for: Dimension) -> String {
    to_js_string(round(calculate_dimension(
        known, ratio.w, ratio.h, solve_for,
    )))
}

/// What the three boxes hold after `input.source`'s box was changed.
///
/// # Errors
///
/// The changed dimension is not a number above 0, or the changed ratio is
/// not a ratio, or a dimension is infinite when a ratio is made from it.
pub fn solve(input: &Input) -> Result<Output, Error> {
    let kept = || Output {
        width: input.width.clone(),
        height: input.height.clone(),
        ratio: input.ratio.clone(),
    };
    match input.source {
        Source::Width | Source::Height => {
            let (this, other, error) = if input.source == Source::Width {
                (&input.width, &input.height, Error::InvalidWidth)
            } else {
                (&input.height, &input.width, Error::InvalidHeight)
            };
            let known = positive(this).ok_or(error)?;
            let mut output = kept();
            if !is_blank(&input.ratio) {
                if let Some(ratio) = parse_ratio(&input.ratio) {
                    if input.source == Source::Width {
                        output.height = side_at(known, ratio, Dimension::Height);
                    } else {
                        output.width = side_at(known, ratio, Dimension::Width);
                    }
                }
            } else if !is_blank(other)
                && let Some(other) = positive(other)
            {
                let (w, h) = if input.source == Source::Width {
                    (known, other)
                } else {
                    (other, known)
                };
                output.ratio = simplify_ratio(w, h)?;
            }
            Ok(output)
        }
        Source::Ratio => {
            let ratio = parse_ratio(&input.ratio).ok_or(Error::InvalidRatio)?;
            let mut output = kept();
            match recomputed(input) {
                Some(Dimension::Height) => {
                    if let Some(width) = positive(&input.width) {
                        output.height = side_at(width, ratio, Dimension::Height);
                    }
                }
                Some(Dimension::Width) => {
                    if let Some(height) = positive(&input.height) {
                        output.width = side_at(height, ratio, Dimension::Width);
                    }
                }
                None => {}
            }
            Ok(output)
        }
    }
}

/// The side a changed ratio rewrites: the one the lock leaves free, else the
/// one beside the box edited last, and only when the other has something in it.
fn recomputed(input: &Input) -> Option<Dimension> {
    let filled = |side| match side {
        Dimension::Width => !is_blank(&input.width),
        Dimension::Height => !is_blank(&input.height),
    };
    let beside = |side| match side {
        Dimension::Width => Dimension::Height,
        Dimension::Height => Dimension::Width,
    };
    [input.locked, Some(input.last_edited)]
        .into_iter()
        .flatten()
        .find(|side| filled(*side))
        .map(beside)
}

#[cfg(test)]
mod tests;
