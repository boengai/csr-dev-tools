//! What the Tool holds, and how each thing the visitor does changes it: the
//! handlers of `main`'s `AspectRatioCalculator.tsx`, apart from the drawing and
//! the timer.
//!
//! A change to a box that is not cleared is solved 300 ms later, as `main`'s
//! Tool computation pipeline does. A handler returns what is to be solved
//! then, or `None` when nothing is, and either way the run it replaces is
//! cancelled by the owner.

use logic_aspect_ratio::{Dimension, Error, Input, Output, Source, is_blank, solve};

/// The ratio presets, in the order `main` lists them: the label, then the two
/// sides.
pub(crate) const PRESETS: [(&str, u32, u32); 5] = [
    ("16:9", 16, 9),
    ("4:3", 4, 3),
    ("1:1", 1, 1),
    ("21:9", 21, 9),
    ("9:16", 9, 16),
];

/// The three boxes as typed, the lock, the box edited last, and the message of
/// the solve that failed last. The boxes hold what was typed even when it is
/// not a number, so they can differ from what was last solved until the
/// visitor types a valid one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Form {
    width: String,
    height: String,
    ratio: String,
    last_edited: Dimension,
    locked: Option<Dimension>,
    error: Option<Error>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            width: String::new(),
            height: String::new(),
            ratio: String::new(),
            last_edited: Dimension::Width,
            locked: None,
            error: None,
        }
    }
}

impl Form {
    pub(crate) fn width(&self) -> &str {
        &self.width
    }

    pub(crate) fn height(&self) -> &str {
        &self.height
    }

    pub(crate) fn ratio(&self) -> &str {
        &self.ratio
    }

    pub(crate) fn locked(&self) -> Option<Dimension> {
        self.locked
    }

    /// What the status slot says: the last solve's failure, until a solve
    /// succeeds or a box is cleared.
    pub(crate) fn error(&self) -> Option<&'static str> {
        self.error.map(Error::message)
    }

    /// What solving `source` would be given, from the boxes as they are.
    fn input(&self, source: Source) -> Input {
        Input {
            source,
            width: self.width.clone(),
            height: self.height.clone(),
            ratio: self.ratio.clone(),
            locked: self.locked,
            last_edited: self.last_edited,
        }
    }

    /// The width box was typed in. Cleared, it clears the ratio and the
    /// height too, unless the height is locked; the error goes. Otherwise it
    /// is solved after the pause.
    pub(crate) fn type_width(&mut self, value: String) -> Option<Input> {
        let input = Input {
            width: value.clone(),
            last_edited: Dimension::Width,
            ..self.input(Source::Width)
        };
        self.last_edited = Dimension::Width;
        if is_blank(&value) {
            if self.locked != Some(Dimension::Height) {
                self.height.clear();
            }
            self.ratio.clear();
            self.width.clear();
            self.error = None;
            return None;
        }
        self.width = value;
        Some(input)
    }

    /// The height box was typed in, as [`type_width`](Self::type_width), with
    /// the width kept when it is the one locked.
    pub(crate) fn type_height(&mut self, value: String) -> Option<Input> {
        let input = Input {
            height: value.clone(),
            last_edited: Dimension::Height,
            ..self.input(Source::Height)
        };
        self.last_edited = Dimension::Height;
        if is_blank(&value) {
            if self.locked != Some(Dimension::Width) {
                self.width.clear();
            }
            self.ratio.clear();
            self.height.clear();
            self.error = None;
            return None;
        }
        self.height = value;
        Some(input)
    }

    /// The ratio box was typed in. Cleared, it only clears the error; the
    /// boxes beside it stay, and the box edited last is still that one.
    pub(crate) fn type_ratio(&mut self, value: String) -> Option<Input> {
        self.ratio = value;
        if is_blank(&self.ratio) {
            self.error = None;
            return None;
        }
        Some(self.input(Source::Ratio))
    }

    /// A preset was pressed: the ratio box takes its label, and the side the
    /// ratio decides is solved at once.
    pub(crate) fn preset(&mut self, label: &str) {
        label.clone_into(&mut self.ratio);
        let input = self.input(Source::Ratio);
        self.solved(&input);
    }

    /// A lock was pressed: it locks that side, or unlocks it when it is the
    /// one locked.
    pub(crate) fn toggle_lock(&mut self, side: Dimension) {
        self.locked = (self.locked != Some(side)).then_some(side);
    }

    /// The boxes after `input` is solved: all three take the answer, or the
    /// failure is kept and the boxes stay as typed.
    pub(crate) fn solved(&mut self, input: &Input) {
        match solve(input) {
            Ok(Output {
                width,
                height,
                ratio,
            }) => {
                (self.width, self.height, self.ratio) = (width, height, ratio);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

#[cfg(test)]
mod tests;
