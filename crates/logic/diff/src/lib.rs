//! Line, word and unified-format text diffs.

mod changes;
mod myers;
mod tokens;
mod types;
mod unified;

pub use changes::{diff_lines, diff_words};
pub use types::DiffChange;
pub use unified::create_unified_diff;
