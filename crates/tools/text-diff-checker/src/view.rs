//! A comparison as the shell draws it, and what is said beside it.

use logic_diff::{Cell, Comparison, Kind, Row, Span, SpanKind};
use ui::shells::comparator::{Change, Diff, DiffCell, DiffRow, DiffSpan, Mark};

use super::thousands;

pub(super) fn diff_of(compared: Comparison) -> Diff {
    let notices = notices(&compared);
    Diff {
        rows: compared.rows.into_iter().map(row).collect(),
        unified: compared.unified,
        notices,
    }
}

/// What is true of the diff, and is not in it.
fn notices(compared: &Comparison) -> Vec<String> {
    let mut notices = Vec::new();
    if !compared.minimal {
        notices.push(
            "The texts differ in so many places that this is not the shortest diff: everything \
             between the lines they start and end with in common is shown as removed, then added."
                .to_owned(),
        );
    }
    if compared.total_rows > compared.rows.len() {
        notices.push(format!(
            "Showing the first {} of {} rows. Copy has the whole unified diff.",
            thousands(compared.rows.len()),
            thousands(compared.total_rows)
        ));
    }
    notices
}

fn row(row: Row) -> DiffRow {
    DiffRow {
        left: cell(row.left),
        right: cell(row.right),
    }
}

fn cell(cell: Cell) -> DiffCell {
    DiffCell {
        number: cell.number,
        text: cell.text,
        spans: cell
            .spans
            .map(|spans| spans.into_iter().map(span).collect()),
        mark: match cell.kind {
            Kind::Unchanged => Mark::Unchanged,
            Kind::Added => Mark::Added,
            Kind::Removed => Mark::Removed,
            Kind::Empty => Mark::Empty,
        },
    }
}

fn span(span: Span) -> DiffSpan {
    DiffSpan {
        text: span.text,
        change: match span.kind {
            SpanKind::Equal => Change::Equal,
            SpanKind::Added => Change::Added,
            SpanKind::Removed => Change::Removed,
        },
    }
}
