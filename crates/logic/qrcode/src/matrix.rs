//! QR matrix construction: the function patterns, the data, and the best of
//! the eight masks.

mod data;
mod info;
mod patterns;
mod penalty;

use crate::encode::EcLevel;

/// Compute matrix size for a given version.
pub(crate) fn matrix_size(version: usize) -> usize {
    4 * version + 17
}

/// Cell state in the QR matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Reserved,
    Dark,
    Light,
}

impl Cell {
    fn module(dark: bool) -> Self {
        if dark { Cell::Dark } else { Cell::Light }
    }
}

/// QR matrix builder.
#[derive(Clone)]
pub(crate) struct QrMatrix {
    cells: Vec<Cell>,
    size: usize,
}

impl QrMatrix {
    fn new(size: usize) -> Self {
        QrMatrix {
            cells: vec![Cell::Empty; size * size],
            size,
        }
    }

    fn get(&self, row: usize, col: usize) -> Cell {
        self.cells[row * self.size + col]
    }

    fn set(&mut self, row: usize, col: usize, cell: Cell) {
        self.cells[row * self.size + col] = cell;
    }

    fn set_if_empty(&mut self, row: usize, col: usize, cell: Cell) {
        if self.get(row, col) == Cell::Empty {
            self.set(row, col, cell);
        }
    }

    /// The cells row by row; `true` is dark. A reserved cell is light.
    fn modules(&self) -> Vec<bool> {
        self.cells.iter().map(|&cell| cell == Cell::Dark).collect()
    }

    /// Build the complete QR matrix. Returns a flat `Vec<bool>` (true = dark).
    pub(crate) fn build(version: usize, ec: EcLevel, data: &[u8]) -> Vec<bool> {
        // 1. Place function patterns
        let functions = Self::function_patterns(version);

        // 2. Place data
        let mut unmasked = functions.clone();
        unmasked.place_data(data);

        // 3. Try all 8 masks; the first with the lowest penalty wins
        (0..8u8)
            .map(|mask_id| {
                let mut masked = unmasked.clone();
                masked.apply_mask(mask_id, &functions);
                masked.write_format(ec, mask_id);
                masked.write_version(version);
                masked.modules()
            })
            .min_by_key(|modules| penalty::score(modules, functions.size))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_size_v1() {
        assert_eq!(matrix_size(1), 21);
    }

    #[test]
    fn matrix_size_v10() {
        assert_eq!(matrix_size(10), 57);
    }

    #[test]
    fn build_v1_produces_correct_count() {
        // V1-M "Hello" - we just need some valid data
        let data = vec![0u8; 26]; // enough for V1
        let modules = QrMatrix::build(1, EcLevel::M, &data);
        assert_eq!(modules.len(), 21 * 21);
    }

    #[test]
    fn finder_pattern_corners_are_dark() {
        let data = vec![0u8; 26];
        let modules = QrMatrix::build(1, EcLevel::M, &data);
        let size = 21;
        // Top-left finder: corners at (0,0), (0,6), (6,0), (6,6)
        assert!(modules[0], "top-left corner should be dark");
        assert!(modules[6], "top-right of TL finder should be dark");
        assert!(modules[6 * size], "bottom-left of TL finder should be dark");
        assert!(
            modules[6 * size + 6],
            "bottom-right of TL finder should be dark"
        );
    }
}
