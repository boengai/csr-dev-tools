//! Markdown Table Generator's table, `main`'s `src/utils/markdown-table.ts`,
//! and the grid editor's edits (`MarkdownTableGenerator.tsx`), in [`Table`].

mod table;

use serde::{Deserialize, Serialize};

pub use self::table::{COLS, ROWS, Table};

/// How a column's text sits, `main`'s `ColumnAlignment`. A click on its button
/// goes left, center, right, left.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl Align {
    /// What a click on the column's button makes it.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Left => Self::Center,
            Self::Center => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// The word the button says and `main` names the alignment by.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// `text` without the whitespace JavaScript's `String.prototype.trim` removes:
/// its `WhiteSpace` and `LineTerminator`. That is Rust's, less U+0085 and with
/// U+FEFF.
fn trim_js(text: &str) -> &str {
    text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// `text.length` in JavaScript: UTF-16 code units, which is how `main` counts a
/// cell's width, so an emoji is two and a combining mark is one.
fn width(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.padEnd(to)`: spaces up to `to` code units, and none if it is as long.
fn pad_end(text: &str, to: usize) -> String {
    let mut padded = text.to_owned();
    padded.extend(std::iter::repeat_n(' ', to.saturating_sub(width(text))));
    padded
}

/// The separator under a header cell of `width` (3 or more) characters.
fn separator(align: Align, width: usize) -> String {
    let dashes = |n: usize| "-".repeat(n);
    match align {
        Align::Left => format!(":{}", dashes(width - 1)),
        Align::Center => format!(":{}:", dashes(width - 2)),
        Align::Right => format!("{}:", dashes(width - 1)),
    }
}

/// One row: its cells padded to their columns' widths, a cell past the
/// header's columns left as it is, joined as `| a | b |`.
fn row(cells: &[String], widths: &[usize]) -> String {
    let padded: Vec<String> = cells
        .iter()
        .enumerate()
        .map(|(column, cell)| pad_end(cell, widths.get(column).copied().unwrap_or(0)))
        .collect();
    format!("| {} |", padded.join(" | "))
}

/// The Markdown table of `data`, whose first row is the header, `main`'s
/// `generateMarkdownTable`. Each cell is trimmed and its `|` escaped; each
/// column is as wide as its widest cell, but at least 3. A row shorter than the
/// header stays short, and a column with no alignment is left. No header is no
/// table.
#[must_use]
pub fn generate(data: &[Vec<String>], alignments: &[Align]) -> String {
    let escaped: Vec<Vec<String>> = data
        .iter()
        .map(|cells| {
            cells
                .iter()
                .map(|cell| trim_js(cell).replace('|', "\\|"))
                .collect()
        })
        .collect();
    let Some(header) = escaped.first().filter(|header| !header.is_empty()) else {
        return String::new();
    };
    let widths: Vec<usize> = (0..header.len())
        .map(|column| {
            let longest = escaped
                .iter()
                .map(|cells| cells.get(column).map_or(0, |cell| width(cell)))
                .max();
            longest.unwrap_or(0).max(3)
        })
        .collect();
    let rule: Vec<String> = widths
        .iter()
        .enumerate()
        .map(|(column, wide)| separator(alignments.get(column).copied().unwrap_or_default(), *wide))
        .collect();
    let mut lines = vec![row(header, &widths), format!("| {} |", rule.join(" | "))];
    lines.extend(escaped[1..].iter().map(|cells| row(cells, &widths)));
    lines.join("\n")
}

#[cfg(test)]
mod tests;
