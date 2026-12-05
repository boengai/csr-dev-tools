//! A comparison as the shell draws it, and what is said beside it.

use logic_diff::{Cell, Comparison, Kind, Row, Span, SpanKind};
use ui::shells::comparator::{Change, Diff, DiffCell, DiffRow, DiffSpan, Mark};

use super::thousands;

/// The most runs of words the rows may mark in all. Each is a node of the
/// page, and a text of many small changes in every line has far more of them
/// than it has rows: the rows past it are drawn with no words marked.
const MAX_MARKED_RUNS: usize = 20_000;

pub(super) fn diff_of(compared: Comparison) -> Diff {
    let mut notices = notices(&compared);
    let (mut runs, mut unmarked_from) = (0, None);
    let rows = compared
        .rows
        .into_iter()
        .enumerate()
        .map(|(place, row)| {
            let wanted = runs_of(&row.left) + runs_of(&row.right);
            let marked = unmarked_from.is_none() && runs + wanted <= MAX_MARKED_RUNS;
            if marked {
                runs += wanted;
            } else {
                unmarked_from.get_or_insert(place);
            }
            self::row(row, marked)
        })
        .collect();
    if let Some(place) = unmarked_from {
        notices.push(format!(
            "The words that changed are marked in the first {} rows only.",
            thousands(place)
        ));
    }
    Diff {
        rows,
        unified: compared.unified,
        notices,
    }
}

fn runs_of(cell: &Cell) -> usize {
    cell.spans.as_ref().map_or(0, Vec::len)
}

/// What is true of the diff, and is not in it.
fn notices(compared: &Comparison) -> Vec<String> {
    let mut notices = Vec::new();
    if !compared.minimal {
        notices.push(
            "The texts differ in so many places that this diff may not be the shortest: everything \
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

fn row(row: Row, marked: bool) -> DiffRow {
    DiffRow {
        left: cell(row.left, marked),
        right: cell(row.right, marked),
    }
}

fn cell(cell: Cell, marked: bool) -> DiffCell {
    DiffCell {
        number: cell.number,
        text: cell.text,
        spans: cell
            .spans
            .filter(|_| marked)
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
