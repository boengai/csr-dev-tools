//! The side-by-side rows of a line diff: `main`'s `computeSideBySideDiff`
//! (`src/utils/diff.ts`). Each run of removed lines sits beside the run of
//! added lines that follows it, line for line, with the words that changed
//! marked inside each pair.

use crate::budget::Budget;
use crate::changes::words;
use crate::types::DiffChange;

/// The most bytes, of a removed line and the added line beside it together,
/// whose words are marked. A pair of longer lines is drawn with none marked:
/// the diff of the words is a token and a step for every word of both.
pub const MAX_MARKED_BYTES: usize = 64 * 1024;

/// What a cell holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unchanged,
    Added,
    Removed,
    /// No line: the other side of a line that has no partner.
    Empty,
}

/// What a run of words in a changed line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanKind {
    Equal,
    Added,
    Removed,
}

/// A run of words of a changed line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub kind: SpanKind,
}

/// One side of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// The line's place in its text, counting from 1. `None` for an empty cell.
    pub number: Option<usize>,
    pub text: String,
    /// The words of a line that has a partner, `None` for a line that has not
    /// and for an unchanged one.
    pub spans: Option<Vec<Span>>,
    pub kind: Kind,
}

/// The old line and the new line of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub left: Cell,
    pub right: Cell,
}

/// The rows of `changes`, the first `limit` of them, and how many there are in
/// all. The words of every pair of lines are diffed within one `budget`, so a
/// text of many long changed lines is not a long wait: the pairs after it runs
/// out are marked from their common head and tail alone.
pub(crate) fn side_by_side(
    changes: &[DiffChange],
    limit: usize,
    budget: &mut Budget,
) -> (Vec<Row>, usize) {
    let mut rows = Builder {
        rows: Vec::new(),
        total: 0,
        limit,
        numbers: (1, 1),
        removed: Vec::new(),
        budget,
    };
    for change in changes {
        let lines = lines_of(&change.value);
        if change.removed {
            rows.removed.extend(lines);
        } else if change.added {
            rows.pair(&lines);
        } else {
            rows.pair(&[]);
            for line in lines {
                rows.unchanged(line);
            }
        }
    }
    rows.pair(&[]);
    (rows.rows, rows.total)
}

/// The lines of a run, as `value.split('\n')` gives them, without the empty
/// piece after the last newline.
fn lines_of(value: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = value.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

struct Builder<'a, 'b> {
    rows: Vec<Row>,
    total: usize,
    limit: usize,
    /// The next line of each side.
    numbers: (usize, usize),
    /// The removed lines that wait for the added ones.
    removed: Vec<&'a str>,
    budget: &'b mut Budget,
}

impl Builder<'_, '_> {
    /// Whether the next row is one that is kept.
    fn keeps(&mut self) -> bool {
        self.total += 1;
        self.total <= self.limit
    }

    fn unchanged(&mut self, line: &str) {
        let (left, right) = self.numbers;
        self.numbers = (left + 1, right + 1);
        if self.keeps() {
            self.rows.push(Row {
                left: cell(Some(left), line, None, Kind::Unchanged),
                right: cell(Some(right), line, None, Kind::Unchanged),
            });
        }
    }

    /// The removed lines waiting, beside `added`, line for line: a line with
    /// no partner has an empty cell opposite. Takes the waiting lines.
    fn pair(&mut self, added: &[&str]) {
        let removed = std::mem::take(&mut self.removed);
        let paired = removed.len().min(added.len());
        for (old, new) in removed.iter().zip(added) {
            let (left, right) = self.numbers;
            self.numbers = (left + 1, right + 1);
            if self.keeps() {
                let row = self.changed(left, right, old, new);
                self.rows.push(row);
            }
        }
        for old in &removed[paired..] {
            let (left, right) = self.numbers;
            self.numbers = (left + 1, right);
            if self.keeps() {
                self.rows.push(Row {
                    left: cell(Some(left), old, None, Kind::Removed),
                    right: cell(None, "", None, Kind::Empty),
                });
            }
        }
        for new in &added[paired..] {
            let (left, right) = self.numbers;
            self.numbers = (left, right + 1);
            if self.keeps() {
                self.rows.push(Row {
                    left: cell(None, "", None, Kind::Empty),
                    right: cell(Some(right), new, None, Kind::Added),
                });
            }
        }
    }

    /// A removed line beside an added one, the words that changed marked.
    fn changed(&mut self, left: usize, right: usize, old: &str, new: &str) -> Row {
        // Marking words keeps a token, and a step of the diff, for every word of
        // both lines: past this a line is drawn as it is, with no words marked.
        if old.len() + new.len() > MAX_MARKED_BYTES {
            return Row {
                left: cell(Some(left), old, None, Kind::Removed),
                right: cell(Some(right), new, None, Kind::Added),
            };
        }
        let (mut old_spans, mut new_spans) = (Vec::new(), Vec::new());
        for part in words(old, new, self.budget) {
            if part.added {
                new_spans.push(span(&part.value, SpanKind::Added));
            } else if part.removed {
                old_spans.push(span(&part.value, SpanKind::Removed));
            } else {
                old_spans.push(span(&part.value, SpanKind::Equal));
                new_spans.push(span(&part.value, SpanKind::Equal));
            }
        }
        Row {
            left: cell(Some(left), old, Some(old_spans), Kind::Removed),
            right: cell(Some(right), new, Some(new_spans), Kind::Added),
        }
    }
}

fn cell(number: Option<usize>, text: &str, spans: Option<Vec<Span>>, kind: Kind) -> Cell {
    Cell {
        number,
        text: text.to_owned(),
        spans,
        kind,
    }
}

fn span(text: &str, kind: SpanKind) -> Span {
    Span {
        text: text.to_owned(),
        kind,
    }
}
