//! What a Tool does with a comparison once its logic has made one, and that
//! every comparator Tool does alike: the rows it hands the shell, the notices
//! beside them, and the words for a comparison that cannot be made. `ui` has no
//! logic crate (ADR-0035 §2), so the one step that names the logic's own types,
//! the copy of its rows into the shell's, is [`comparison!`](crate::comparison),
//! which the Tool invokes. Everything else is here, once.

use super::diff::{Diff, DiffRow};

/// The most runs of words the rows may mark in all. Each is a node of the
/// page, and a text of many small changes in every line has far more of them
/// than it has rows: the rows past it are drawn with no words marked.
pub(super) const MAX_MARKED_RUNS: usize = 20_000;

/// What a comparison said besides its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// How many rows the texts have in all: more than the rows it kept when
    /// they have more than the logic keeps.
    pub total_rows: usize,
    /// Whether the diff is the shortest the texts have.
    pub minimal: bool,
}

/// How much of the texts there is to compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// More than this many bytes, both texts together.
    Bytes(usize),
    /// More than this many lines, both texts together.
    Lines(usize),
}

impl Diff {
    /// The diff the shell draws from a comparison's `rows`, `unified` diff and
    /// [`Shape`]. Words are marked in the rows that fit [`MAX_MARKED_RUNS`]
    /// runs in all, and the notices say what the rows leave out.
    pub fn assemble(rows: Vec<DiffRow>, unified: String, shape: Shape) -> Self {
        let mut notices = notices(&rows, shape);
        let (mut runs, mut unmarked_from) = (0, None);
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(place, mut row)| {
                let wanted = row.left.run_count() + row.right.run_count();
                if unmarked_from.is_none() && runs + wanted <= MAX_MARKED_RUNS {
                    runs += wanted;
                } else {
                    unmarked_from.get_or_insert(place);
                    row.left.spans = None;
                    row.right.spans = None;
                }
                row
            })
            .collect();
        if let Some(place) = unmarked_from {
            notices.push(format!(
                "The words that changed are marked in the first {} rows only.",
                thousands(place)
            ));
        }
        Self {
            rows,
            unified,
            notices,
        }
    }
}

/// What is true of the diff, and is not in it.
fn notices(rows: &[DiffRow], shape: Shape) -> Vec<String> {
    let mut notices = Vec::new();
    if !shape.minimal {
        notices.push(
            "The texts differ in so many places that this diff may not be the shortest: everything \
             between the lines they start and end with in common is shown as removed, then added."
                .to_owned(),
        );
    }
    if shape.total_rows > rows.len() {
        notices.push(format!(
            "Showing the first {} of {} rows. Copy has the whole unified diff.",
            thousands(rows.len()),
            thousands(shape.total_rows)
        ));
    }
    notices
}

/// Why two texts are not compared: `label` is what the Tool says it was unable
/// to do (`main`'s `errorLabel` or `errorFallback`), then how much there was.
pub fn too_large(label: &str, over: Over) -> String {
    match over {
        Over::Bytes(max) => format!(
            "{label} — the two texts together are over {} MiB",
            max / (1024 * 1024)
        ),
        Over::Lines(max) => format!(
            "{label} — the two texts together are over {} lines",
            thousands(max)
        ),
    }
}

/// `n` with a comma between thousands.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut grouped = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// Writes `fn compared(label, original, modified)` in the Tool's module:
/// `original` against `modified` by the logic crate `$logic` (`logic_diff`),
/// as the [`Diff`](crate::shells::comparator::Diff) the shell draws, or, when
/// there is too much to compare, `label` and how much there is.
///
/// It is a macro because `ui` may not depend on the logic crate whose rows it
/// copies, and the copy, field by field, is the same for every comparator Tool:
/// `$logic` must be `logic_diff`.
#[macro_export]
macro_rules! comparison {
    ($logic:ident) => {
        fn compared(
            label: &str,
            original: &str,
            modified: &str,
        ) -> ::core::result::Result<$crate::shells::comparator::Diff, ::std::string::String> {
            use $crate::shells::comparator::{
                Change, Diff, DiffCell, DiffRow, DiffSpan, Mark, Over, Shape, too_large,
            };

            fn span(span: $logic::Span) -> DiffSpan {
                DiffSpan {
                    text: span.text,
                    change: match span.kind {
                        $logic::SpanKind::Equal => Change::Equal,
                        $logic::SpanKind::Added => Change::Added,
                        $logic::SpanKind::Removed => Change::Removed,
                    },
                }
            }

            fn cell(cell: $logic::Cell) -> DiffCell {
                DiffCell {
                    number: cell.number,
                    text: cell.text,
                    spans: cell
                        .spans
                        .map(|spans| spans.into_iter().map(span).collect()),
                    mark: match cell.kind {
                        $logic::Kind::Unchanged => Mark::Unchanged,
                        $logic::Kind::Added => Mark::Added,
                        $logic::Kind::Removed => Mark::Removed,
                        $logic::Kind::Empty => Mark::Empty,
                    },
                }
            }

            let compared = $logic::compare(original, modified).map_err(|limit| match limit {
                $logic::TooLarge::Bytes => too_large(label, Over::Bytes($logic::MAX_BYTES)),
                $logic::TooLarge::Lines => too_large(label, Over::Lines($logic::MAX_LINES)),
            })?;
            let rows = compared
                .rows
                .into_iter()
                .map(|row| DiffRow {
                    left: cell(row.left),
                    right: cell(row.right),
                })
                .collect();
            let shape = Shape {
                total_rows: compared.total_rows,
                minimal: compared.minimal,
            };
            Ok(Diff::assemble(rows, compared.unified, shape))
        }
    };
}

#[cfg(test)]
mod tests;
