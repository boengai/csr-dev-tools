//! What the Tool holds, and how each thing the visitor does changes it: the
//! handlers of `main`'s `ChmodCalculator.tsx`, apart from the drawing.

use logic_chmod_calculator::{
    Bit, ChmodState, Group, Permission, octal_to_state, state_to_description, state_to_octal,
    state_to_symbolic, symbolic_to_state,
};

pub(crate) const OCTAL_ERROR: &str = "Enter a 3-digit octal number (each digit 0-7)";
pub(crate) const SYMBOLIC_ERROR: &str = "Enter 9 characters using r, w, x, or - (e.g., rwxr-xr-x)";

/// What the Tool starts as, and what a reset brings back: 755.
const DEFAULT_STATE: ChmodState = ChmodState {
    owner: Permission {
        read: true,
        write: true,
        execute: true,
    },
    group: Permission {
        read: true,
        write: false,
        execute: true,
    },
    other: Permission {
        read: true,
        write: false,
        execute: true,
    },
};

/// The presets, in the order `main` lists them.
pub(crate) const PRESETS: [&str; 5] = ["644", "755", "777", "600", "400"];

/// The mode, and the two boxes it is typed in. A box holds what was typed even
/// when that is not a mode, so the mode and the boxes can differ until the
/// visitor types a valid one. Each box has its own error, as on `main`; the
/// octal one is read first.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Form {
    state: ChmodState,
    octal: String,
    symbolic: String,
    octal_error: Option<&'static str>,
    symbolic_error: Option<&'static str>,
}

impl Default for Form {
    fn default() -> Self {
        Self::from_state(DEFAULT_STATE)
    }
}

impl Form {
    /// Both boxes show `state`, and no error stands: `main`'s `updateFromState`.
    fn from_state(state: ChmodState) -> Self {
        Self {
            state,
            octal: state_to_octal(&state),
            symbolic: state_to_symbolic(&state),
            octal_error: None,
            symbolic_error: None,
        }
    }

    pub(crate) fn state(&self) -> ChmodState {
        self.state
    }

    pub(crate) fn octal(&self) -> &str {
        &self.octal
    }

    pub(crate) fn symbolic(&self) -> &str {
        &self.symbolic
    }

    pub(crate) fn error(&self) -> Option<&'static str> {
        self.octal_error.or(self.symbolic_error)
    }

    pub(crate) fn description(&self) -> String {
        state_to_description(&self.state)
    }

    pub(crate) fn command(&self) -> String {
        format!("chmod {} filename", state_to_octal(&self.state))
    }

    /// The octal box was typed in. An empty box clears its error and changes
    /// nothing else; a valid one sets the mode and the symbolic box; an
    /// invalid one says so and leaves the mode and the symbolic box.
    pub(crate) fn type_octal(&mut self, value: String) {
        self.octal = value;
        if self.octal.is_empty() {
            self.octal_error = None;
        } else if let Some(state) = octal_to_state(&self.octal) {
            self.state = state;
            self.symbolic = state_to_symbolic(&state);
            self.octal_error = None;
            self.symbolic_error = None;
        } else {
            self.octal_error = Some(OCTAL_ERROR);
        }
    }

    /// The symbolic box was typed in, as [`type_octal`](Self::type_octal).
    pub(crate) fn type_symbolic(&mut self, value: String) {
        self.symbolic = value;
        if self.symbolic.is_empty() {
            self.symbolic_error = None;
        } else if let Some(state) = symbolic_to_state(&self.symbolic) {
            self.state = state;
            self.octal = state_to_octal(&state);
            self.symbolic_error = None;
            self.octal_error = None;
        } else {
            self.symbolic_error = Some(SYMBOLIC_ERROR);
        }
    }

    /// A checkbox was flipped: both boxes follow it, and any error is cleared.
    pub(crate) fn toggle(&mut self, group: Group, bit: Bit) {
        *self = Self::from_state(self.state.toggled(group, bit));
    }

    /// A preset was pressed. `octal` is one of [`PRESETS`].
    pub(crate) fn preset(&mut self, octal: &str) {
        if let Some(state) = octal_to_state(octal) {
            *self = Self::from_state(state);
        }
    }
}

#[cfg(test)]
mod tests;
