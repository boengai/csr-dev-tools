//! What the comparator shell draws: the rows of a diff, one line of each text
//! beside the other, and the unified diff its Copy takes. A Tool builds it from
//! its own logic's output, since `ui` has no logic crate to take it from.

/// What a cell holds, `main`'s `DiffLineType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Unchanged,
    Added,
    Removed,
    /// No line: the other side of a line that has no partner.
    Empty,
}

/// What a run of words in a changed line is, `main`'s `InlineSpan` type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Equal,
    Added,
    Removed,
}

/// A run of words of a changed line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffSpan {
    pub text: String,
    pub change: Change,
}

/// One side of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffCell {
    /// The line's place in its text, counting from 1. `None` for no line.
    pub number: Option<usize>,
    pub text: String,
    /// The words of a line that has a partner. A cell with none is drawn from
    /// its text.
    pub spans: Option<Vec<DiffSpan>>,
    pub mark: Mark,
}

impl DiffCell {
    /// How many runs of words the cell marks.
    pub(super) fn run_count(&self) -> usize {
        self.spans.as_ref().map_or(0, Vec::len)
    }
}

/// The old line and the new line of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffRow {
    pub left: DiffCell,
    pub right: DiffCell,
}

/// What a comparison of the two texts gives: `main`'s `DiffOutput`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diff {
    pub rows: Vec<DiffRow>,
    /// The unified diff, which Copy takes.
    pub unified: String,
    /// What is true of this diff but, as the status slot says it, beside the
    /// diff: that the rows are not all of them, or not the shortest diff. An
    /// input error is no notice: the Tool's `compute` returns it as an `Err`.
    pub notices: Vec<String>,
}
