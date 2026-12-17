//! What the Tool holds, and how each thing the visitor does changes it: the
//! handlers of `main`'s `UnitPxToRem.tsx`, apart from the drawing and the
//! timer.
//!
//! A change to a box that is not cleared is solved 300 ms later, as `main`'s
//! Tool computation pipeline does. A handler returns what is to be solved
//! then, or `None` when nothing is, and either way the run it replaces is
//! cancelled by the owner.

use logic_px_to_rem::{Error, Input, Output, Side, Source, is_blank, solve, to_number};

/// The base `main` starts on, in pixels.
const DEFAULT_BASE: &str = "16";

/// The two lengths and the base as typed, the length edited last, and the
/// message of the solve that failed last. The boxes hold what was typed even
/// when it is not a number, until the solve gives an answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Form {
    px: String,
    rem: String,
    base: String,
    last_edited: Side,
    error: Option<Error>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            px: String::new(),
            rem: String::new(),
            base: DEFAULT_BASE.to_owned(),
            last_edited: Side::Px,
            error: None,
        }
    }
}

impl Form {
    pub(crate) fn px(&self) -> &str {
        &self.px
    }

    pub(crate) fn rem(&self) -> &str {
        &self.rem
    }

    pub(crate) fn base(&self) -> &str {
        &self.base
    }

    /// What the status slot says: the last solve's failure, until a solve
    /// succeeds or a length is cleared.
    pub(crate) fn error(&self) -> Option<&'static str> {
        self.error.map(Error::message)
    }

    /// Whether the line under the boxes, which names the base, is shown: only
    /// for a base above 0.
    pub(crate) fn base_is_usable(&self) -> bool {
        to_number(&self.base) > 0.0
    }

    /// What solving `source` would be given, from the boxes as they are.
    fn input(&self, source: Source) -> Input {
        Input {
            source,
            px: self.px.clone(),
            rem: self.rem.clone(),
            base: self.base.clone(),
            last_edited: self.last_edited,
        }
    }

    /// The PX box was typed in. Cleared, it clears the REM box too and the
    /// error goes. Otherwise it is solved after the pause.
    pub(crate) fn type_px(&mut self, value: String) -> Option<Input> {
        self.last_edited = Side::Px;
        let cleared = is_blank(&value);
        self.px = value;
        if cleared {
            self.rem.clear();
            self.error = None;
            return None;
        }
        Some(self.input(Source::Px))
    }

    /// The REM box was typed in, as [`type_px`](Self::type_px).
    pub(crate) fn type_rem(&mut self, value: String) -> Option<Input> {
        self.last_edited = Side::Rem;
        let cleared = is_blank(&value);
        self.rem = value;
        if cleared {
            self.px.clear();
            self.error = None;
            return None;
        }
        Some(self.input(Source::Rem))
    }

    /// The base box was typed in. Cleared or not, it is solved after the
    /// pause: a base that is not above 0 is the solve's to report.
    pub(crate) fn type_base(&mut self, value: String) -> Input {
        self.base = value;
        self.input(Source::Base)
    }

    /// The boxes after `input` is solved: all three take the answer, or the
    /// failure is kept, the length that was not typed in is cleared, and the
    /// boxes stay as typed.
    pub(crate) fn solved(&mut self, input: &Input) {
        match solve(input) {
            Ok(Output { px, rem, base }) => {
                (self.px, self.rem, self.base) = (px, rem, base);
                self.error = None;
            }
            Err(error) => {
                let typed = match input.source {
                    Source::Px => Side::Px,
                    Source::Rem => Side::Rem,
                    Source::Base => input.last_edited,
                };
                match typed {
                    Side::Px => self.rem.clear(),
                    Side::Rem => self.px.clear(),
                }
                self.error = Some(error);
            }
        }
    }
}

#[cfg(test)]
mod tests;
