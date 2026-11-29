//! Writing the data bits into the data cells, and masking them.

use super::{Cell, QrMatrix};

/// Whether mask `mask_id` flips the data cell at (row, col).
fn masks(mask_id: u8, row: usize, col: usize) -> bool {
    match mask_id {
        0 => (row + col).is_multiple_of(2),
        1 => row.is_multiple_of(2),
        2 => col.is_multiple_of(3),
        3 => (row + col).is_multiple_of(3),
        4 => (row / 2 + col / 3).is_multiple_of(2),
        5 => (row * col) % 2 + (row * col) % 3 == 0,
        // The standard asks whether a sum of two remainders is even: that is,
        // whether the two have the same parity.
        6 => (row * col) % 3 % 2 == (row * col) % 2,
        7 => (row * col) % 3 % 2 == (row + col) % 2,
        _ => false,
    }
}

impl QrMatrix {
    /// Fill the empty cells with the data bits, most significant first. Cells
    /// left over once the bits run out are light.
    pub(super) fn place_data(&mut self, data: &[u8]) {
        let size = self.size;
        let mut bits = data
            .iter()
            .flat_map(|&byte| (0..8).rev().map(move |i| (byte >> i) & 1 == 1));

        // Columns go right-to-left in pairs, stepping over the timing column 6
        let rights = (1..size)
            .rev()
            .step_by(2)
            .map(|col| if col <= 6 { col - 1 } else { col });

        for (pair, right) in rights.enumerate() {
            for step in 0..size {
                // The first pair runs upward, the next downward, and so on
                let row = if pair.is_multiple_of(2) {
                    size - 1 - step
                } else {
                    step
                };
                for col in [right, right - 1] {
                    if self.get(row, col) == Cell::Empty {
                        let dark = bits.next().unwrap_or(false);
                        self.set(row, col, Cell::module(dark));
                    }
                }
            }
        }
    }

    /// Flip the data cells that mask `mask_id` covers. The data cells are the
    /// ones still empty in `functions`.
    pub(super) fn apply_mask(&mut self, mask_id: u8, functions: &Self) {
        for row in 0..self.size {
            for col in 0..self.size {
                if functions.get(row, col) == Cell::Empty && masks(mask_id, row, col) {
                    let flipped = Cell::module(self.get(row, col) != Cell::Dark);
                    self.set(row, col, flipped);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mask_covers_its_pattern() {
        // Rows 0 to 5 of columns 0 to 5, from the formulas of ISO/IEC 18004.
        let patterns = [
            "#.#.#./.#.#.#/#.#.#./.#.#.#/#.#.#./.#.#.#",
            "######/....../######/....../######/......",
            "#..#../#..#../#..#../#..#../#..#../#..#..",
            "#..#../..#..#/.#..#./#..#../..#..#/.#..#.",
            "###.../###.../...###/...###/###.../###...",
            "######/#...../#..#../#.#.#./#..#../#.....",
            "######/###.../##.##./#.#.#./#.##.#/#...##",
            "#.#.#./...###/#...##/.#.#.#/###.../.###..",
        ];
        for (mask_id, pattern) in (0u8..).zip(patterns) {
            let drawn: Vec<String> = (0..6)
                .map(|row| {
                    (0..6)
                        .map(|col| if masks(mask_id, row, col) { '#' } else { '.' })
                        .collect()
                })
                .collect();
            assert_eq!(drawn.join("/"), pattern, "mask {mask_id}");
        }
        assert!(!masks(8, 0, 0));
    }

    /// The data cells set dark by `data`, as (row, column).
    fn dark_data_cells(data: &[u8]) -> Vec<(usize, usize)> {
        let functions = QrMatrix::function_patterns(1);
        let mut matrix = functions.clone();
        matrix.place_data(data);
        assert!(!matrix.cells.contains(&Cell::Empty));
        (0..21)
            .flat_map(|row| (0..21).map(move |col| (row, col)))
            .filter(|&(row, col)| {
                functions.get(row, col) == Cell::Empty && matrix.get(row, col) == Cell::Dark
            })
            .collect()
    }

    #[test]
    fn data_starts_at_the_bottom_right_and_climbs_in_pairs() {
        assert_eq!(
            dark_data_cells(&[0b1011_0001]),
            [(17, 19), (19, 19), (19, 20), (20, 20)]
        );
    }

    #[test]
    fn the_second_pair_of_columns_runs_downward() {
        // Version 1's first pair has 12 free rows: 24 bits.
        assert_eq!(dark_data_cells(&[0, 0, 0, 0b1000_0000]), [(9, 18)]);
    }

    #[test]
    fn version_1_takes_208_bits_around_the_timing_column() {
        assert_eq!(dark_data_cells(&[0xFF; 26]).len(), 208);
        // 184 bits fill the pairs right of the timing column, so the next one
        // is the first of columns 5 and 4: the eighth pair, running downward.
        let mut data = [0; 26];
        data[23] = 0x80;
        assert_eq!(dark_data_cells(&data), [(9, 5)]);
    }

    #[test]
    fn a_mask_flips_data_cells_only_and_undoes_itself() {
        let functions = QrMatrix::function_patterns(2);
        let mut placed = functions.clone();
        placed.place_data(&[0xA5; 44]);

        for mask_id in 0..8 {
            let mut masked = placed.clone();
            masked.apply_mask(mask_id, &functions);
            for row in 0..placed.size {
                for col in 0..placed.size {
                    let flipped = masked.get(row, col) != placed.get(row, col);
                    let data = functions.get(row, col) == Cell::Empty;
                    assert_eq!(flipped, data && masks(mask_id, row, col));
                }
            }
            masked.apply_mask(mask_id, &functions);
            assert_eq!(masked.cells, placed.cells);
        }
    }
}
