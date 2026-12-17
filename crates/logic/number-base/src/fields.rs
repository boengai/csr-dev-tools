//! The four boxes of the Number Base Converter, `main`'s
//! `NumberBaseConverter.tsx`: what typing in one of them leaves in all four,
//! apart from the drawing and the 300 ms pause before a change is solved.
//!
//! `main` checks the typed box's digits with [`is_valid_for_base`], then
//! writes the number in the other three bases with [`convert_base`], so the
//! limit of [`convert_base`] (`u128::MAX`) is this Tool's.

use logic_aspect_ratio::is_blank;

use crate::{convert_base, is_valid_for_base};

/// What the status slot says when a number cannot be written in the other
/// bases.
const CONVERSION_FAILED: &str = "Conversion failed — please check your input";

/// A box, in the order `main` lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Binary,
    Octal,
    Decimal,
    Hex,
}

impl Field {
    /// Every box, top to bottom.
    pub const ALL: [Self; 4] = [Self::Binary, Self::Octal, Self::Decimal, Self::Hex];

    /// The base the box is read and written in.
    pub const fn base(self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Octal => 8,
            Self::Decimal => 10,
            Self::Hex => 16,
        }
    }

    /// The label's first word.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Binary => "Binary",
            Self::Octal => "Octal",
            Self::Decimal => "Decimal",
            Self::Hex => "Hexadecimal",
        }
    }

    /// The input's `name`, which the specs find it by.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Binary => "binary",
            Self::Octal => "octal",
            Self::Decimal => "decimal",
            Self::Hex => "hex",
        }
    }

    /// What the empty box shows.
    pub const fn placeholder(self) -> &'static str {
        match self {
            Self::Binary => "101010",
            Self::Octal => "52",
            Self::Decimal => "42",
            Self::Hex => "2a",
        }
    }

    /// Where the box's text is in [`Fields::values`].
    const fn index(self) -> usize {
        match self {
            Self::Binary => 0,
            Self::Octal => 1,
            Self::Decimal => 2,
            Self::Hex => 3,
        }
    }
}

/// A box's text, as it was typed, to be solved once the pause is over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    field: Field,
    value: String,
}

/// The four boxes as they show, and the message of the solve that failed
/// last. A box holds what was typed in it even when it is not a number, until
/// the solve gives an answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    values: [String; 4],
    error: Option<String>,
}

impl Fields {
    /// What a box shows.
    pub fn value(&self, field: Field) -> &str {
        &self.values[field.index()]
    }

    /// What the status slot says: the last solve's failure, until a solve
    /// succeeds or a box is cleared.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// A box was typed in. Cleared, it clears all four and the error goes, and
    /// nothing is to be solved. Otherwise the box takes the text as it is, and
    /// the job is solved after the pause: a change in that time replaces it.
    pub fn type_into(&mut self, field: Field, value: String) -> Option<Job> {
        if is_blank(&value) {
            *self = Self::default();
            return None;
        }
        self.values[field.index()].clone_from(&value);
        Some(Job { field, value })
    }

    /// The boxes after `job` is solved. The other three show the number in
    /// their bases and the typed box keeps its text as it was typed, or, when
    /// the solve fails, they are cleared, the typed box keeps its text and the
    /// error says why.
    pub fn solved(&mut self, job: &Job) {
        match solve(&job.value, job.field) {
            Ok(values) => {
                self.values = values;
                self.error = None;
            }
            Err(message) => {
                let typed = std::mem::take(&mut self.values[job.field.index()]);
                self.values = Default::default();
                self.values[job.field.index()] = typed;
                self.error = Some(message);
            }
        }
    }
}

/// `value`, typed into `from`, in all four bases, or why it cannot be. The
/// typed box's own text is returned untouched, spaces and case included.
fn solve(value: &str, from: Field) -> Result<[String; 4], String> {
    if !is_valid_for_base(value, from.base()) {
        return Err(format!("Invalid character for base {}", from.base()));
    }
    let mut values: [String; 4] = Default::default();
    for field in Field::ALL {
        values[field.index()] = if field == from {
            value.to_owned()
        } else {
            convert_base(value, from.base(), field.base())
                .map_err(|_| CONVERSION_FAILED.to_owned())?
        };
    }
    Ok(values)
}

#[cfg(test)]
mod tests;
