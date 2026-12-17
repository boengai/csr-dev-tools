//! The grid the editor keeps, `main`'s `MarkdownTableState`, and the edits its
//! reducer makes. It is what the Tool saves: the alignments, the number of
//! columns, the cells and the number of rows, in the order `main` saves them.

use serde::{Deserialize, Serialize};

use crate::{Align, generate};

/// The rows a table may have, least first: `CHANGE_ROWS` holds the number to it.
pub const ROWS: (u32, u32) = (2, 20);

/// The columns a table may have, least first: `CHANGE_COLS` holds the number
/// to it.
pub const COLS: (u32, u32) = (2, 10);

/// What the Tool says of a saved table that is not a grid, which `main` shows
/// in the status slot.
const DAMAGED: &str = "The saved table is damaged — change any cell to start a new one";

/// The table the editor holds: `rows` rows of `cols` cells, the first row the
/// header, and an alignment for each column.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Table {
    pub alignments: Vec<Align>,
    pub cols: u32,
    pub data: Vec<Vec<String>>,
    pub rows: u32,
}

impl Default for Table {
    /// Three columns and three rows: `Header 1` to `Header 3`, and empty cells.
    fn default() -> Self {
        Self::blank(3, 3)
    }
}

/// `rows` and `cols` as the grid's lengths.
fn length(count: u32) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// `Number(text)` for the number boxes: an empty box is 0, as is anything a
/// number box would not hand over. The count is held to `least..=greatest`,
/// and to a whole number: `main` keeps a fraction, which no grid is as long as.
fn held(text: &str, (least, greatest): (u32, u32)) -> u32 {
    let number = text.trim().parse::<f64>().ok().filter(|n| !n.is_nan());
    let whole = number.unwrap_or(0.0).floor();
    (least..=greatest)
        .find(|count| f64::from(*count) >= whole)
        .unwrap_or(greatest)
}

impl Table {
    /// A new grid of `rows` and `cols`.
    fn blank(rows: u32, cols: u32) -> Self {
        let data = (0..rows)
            .map(|row| {
                (0..cols)
                    .map(|col| {
                        if row == 0 {
                            format!("Header {}", col + 1)
                        } else {
                            String::new()
                        }
                    })
                    .collect()
            })
            .collect();
        Self {
            alignments: vec![Align::Left; length(cols)],
            cols,
            data,
            rows,
        }
    }

    /// Whether this is a table the editor can draw and build: `rows` rows of
    /// `cols` cells and an alignment for each column, with a size the editor
    /// offers. `main` leaves the size to the clamp of its boxes, so a saved
    /// table of a million cells is one it would draw.
    #[must_use]
    pub fn is_grid(&self) -> bool {
        (ROWS.0..=ROWS.1).contains(&self.rows)
            && (COLS.0..=COLS.1).contains(&self.cols)
            && self.data.len() == length(self.rows)
            && self.data.iter().all(|row| row.len() == length(self.cols))
            && self.alignments.len() == length(self.cols)
    }

    /// The table to draw: this one, or a new grid if it is not one.
    #[must_use]
    pub fn shown(&self) -> Self {
        if self.is_grid() {
            self.clone()
        } else {
            Self::default()
        }
    }

    /// The Markdown, or what is wrong with a saved table that is not a grid.
    ///
    /// # Errors
    /// The table is not a grid ([`Table::is_grid`]).
    pub fn markdown(&self) -> Result<String, String> {
        if self.is_grid() {
            Ok(generate(&self.data, &self.alignments))
        } else {
            Err(DAMAGED.to_owned())
        }
    }

    /// A table that is not a grid is replaced by a new one before an edit, as
    /// `main` edits from a fresh grid.
    fn mend(&mut self) {
        if !self.is_grid() {
            *self = Self::default();
        }
    }

    /// `UPDATE_CELL`: what was typed in a cell. A cell that is not there is
    /// left alone.
    pub fn set_cell(&mut self, row: usize, col: usize, value: String) {
        self.mend();
        if let Some(cell) = self.data.get_mut(row).and_then(|cells| cells.get_mut(col)) {
            *cell = value;
        }
    }

    /// `TOGGLE_ALIGN`: the next alignment of a column.
    pub fn toggle_align(&mut self, col: usize) {
        self.mend();
        if let Some(align) = self.alignments.get_mut(col) {
            *align = align.next();
        }
    }

    /// `CHANGE_ROWS`: the rows' number box now says `text`. Rows are added
    /// empty or taken from the end.
    pub fn change_rows(&mut self, text: &str) {
        self.mend();
        let rows = held(text, ROWS);
        let cols = length(self.cols);
        self.data
            .resize_with(length(rows), || vec![String::new(); cols]);
        self.rows = rows;
    }

    /// `CHANGE_COLS`: the columns' number box now says `text`. Columns are
    /// added empty and left-aligned, or taken from the right.
    pub fn change_cols(&mut self, text: &str) {
        self.mend();
        let cols = held(text, COLS);
        for cells in &mut self.data {
            cells.resize(length(cols), String::new());
        }
        self.alignments.resize(length(cols), Align::Left);
        self.cols = cols;
    }
}
