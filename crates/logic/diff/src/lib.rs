//! Line, word and unified-format text diffs, and the rows Text Diff and JSON
//! Diff show them in.

mod budget;
mod changes;
mod compare;
mod myers;
mod rows;
mod tokens;
mod types;
mod unified;

pub use changes::{diff_lines, diff_words};
pub use compare::{Comparison, MAX_BYTES, MAX_LINES, MAX_ROWS, TooLarge, compare};
pub use rows::{Cell, Kind, MAX_MARKED_BYTES, Row, Span, SpanKind};
pub use types::DiffChange;
pub use unified::create_unified_diff;
