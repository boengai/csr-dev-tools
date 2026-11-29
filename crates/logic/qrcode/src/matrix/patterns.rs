//! The function patterns: finders, separators, alignment and timing patterns,
//! and the cells held back for format and version information.

use super::{Cell, QrMatrix, matrix_size};

/// Alignment pattern center coordinates per version (2-40).
/// Version 1 has no alignment patterns.
const ALIGNMENT_POSITIONS: [&[usize]; 40] = [
    &[],                             // V1
    &[6, 18],                        // V2
    &[6, 22],                        // V3
    &[6, 26],                        // V4
    &[6, 30],                        // V5
    &[6, 34],                        // V6
    &[6, 22, 38],                    // V7
    &[6, 24, 42],                    // V8
    &[6, 26, 46],                    // V9
    &[6, 28, 50],                    // V10
    &[6, 30, 54],                    // V11
    &[6, 32, 58],                    // V12
    &[6, 34, 62],                    // V13
    &[6, 26, 46, 66],                // V14
    &[6, 26, 48, 70],                // V15
    &[6, 26, 50, 74],                // V16
    &[6, 30, 54, 78],                // V17
    &[6, 30, 56, 82],                // V18
    &[6, 30, 58, 86],                // V19
    &[6, 34, 62, 90],                // V20
    &[6, 28, 50, 72, 94],            // V21
    &[6, 26, 50, 74, 98],            // V22
    &[6, 30, 54, 78, 102],           // V23
    &[6, 28, 54, 80, 106],           // V24
    &[6, 32, 58, 84, 110],           // V25
    &[6, 30, 58, 86, 114],           // V26
    &[6, 34, 62, 90, 118],           // V27
    &[6, 26, 50, 74, 98, 122],       // V28
    &[6, 30, 54, 78, 102, 126],      // V29
    &[6, 26, 52, 78, 104, 130],      // V30
    &[6, 30, 56, 82, 108, 134],      // V31
    &[6, 34, 60, 86, 112, 138],      // V32
    &[6, 30, 58, 86, 114, 142],      // V33
    &[6, 34, 62, 90, 118, 146],      // V34
    &[6, 30, 54, 78, 102, 126, 150], // V35
    &[6, 24, 50, 76, 102, 128, 154], // V36
    &[6, 28, 54, 80, 106, 132, 158], // V37
    &[6, 32, 58, 84, 110, 136, 162], // V38
    &[6, 26, 54, 82, 110, 138, 166], // V39
    &[6, 30, 58, 86, 114, 142, 170], // V40
];

impl QrMatrix {
    /// A matrix with every function pattern in place. The cells left empty
    /// are the data cells.
    pub(super) fn function_patterns(version: usize) -> Self {
        let size = matrix_size(version);
        let mut matrix = QrMatrix::new(size);
        matrix.place_finder(0, 0);
        matrix.place_finder(0, size - 7);
        matrix.place_finder(size - 7, 0);
        matrix.place_separators();
        matrix.place_alignment(version);
        matrix.place_timing();
        matrix.reserve_format();
        matrix.reserve_version(version);
        matrix
    }

    /// Place a 7x7 finder pattern with top-left at (row, col).
    fn place_finder(&mut self, row: usize, col: usize) {
        for r in 0..7 {
            for c in 0..7 {
                let dark = r == 0
                    || r == 6
                    || c == 0
                    || c == 6
                    || ((2..=4).contains(&r) && (2..=4).contains(&c));
                self.set(row + r, col + c, Cell::module(dark));
            }
        }
    }

    /// Place separators around finder patterns.
    fn place_separators(&mut self) {
        // The row or column just inside the far finders
        let far = self.size - 8;
        for i in 0..8 {
            // Around top-left finder
            self.set_if_empty(7, i, Cell::Light); // bottom
            self.set_if_empty(i, 7, Cell::Light); // right
            // Around top-right finder
            self.set_if_empty(7, far + i, Cell::Light); // bottom
            self.set_if_empty(i, far, Cell::Light); // left
            // Around bottom-left finder
            self.set_if_empty(far, i, Cell::Light); // top
            self.set_if_empty(far + i, 7, Cell::Light); // right
        }
    }

    /// Place alignment patterns.
    fn place_alignment(&mut self, version: usize) {
        let positions = ALIGNMENT_POSITIONS[version - 1];
        for &row in positions {
            for &col in positions {
                // Skip if overlapping with finder patterns
                if self.get(row, col) != Cell::Empty {
                    continue;
                }
                for r in 0..5 {
                    for c in 0..5 {
                        let dark = r == 0 || r == 4 || c == 0 || c == 4 || (r == 2 && c == 2);
                        self.set(row - 2 + r, col - 2 + c, Cell::module(dark));
                    }
                }
            }
        }
    }

    /// Place timing patterns (row 6, col 6).
    fn place_timing(&mut self) {
        for i in 8..self.size - 8 {
            let cell = Cell::module(i.is_multiple_of(2));
            self.set_if_empty(6, i, cell); // horizontal
            self.set_if_empty(i, 6, cell); // vertical
        }
    }

    /// Reserve format info areas (will be written later).
    fn reserve_format(&mut self) {
        // Around top-left finder
        for i in 0..9 {
            self.set_if_empty(8, i, Cell::Reserved);
            self.set_if_empty(i, 8, Cell::Reserved);
        }
        // Around top-right finder
        for i in 0..8 {
            self.set_if_empty(8, self.size - 8 + i, Cell::Reserved);
        }
        // Around bottom-left finder
        for i in 0..7 {
            self.set_if_empty(self.size - 7 + i, 8, Cell::Reserved);
        }
        // Dark module (always present)
        self.set(self.size - 8, 8, Cell::Dark);
    }

    /// Reserve version info areas (V7+).
    fn reserve_version(&mut self, version: usize) {
        if version < 7 {
            return;
        }
        // Bottom-left of top-right finder, and its mirror
        for i in 0..6 {
            for j in 0..3 {
                self.set_if_empty(i, self.size - 11 + j, Cell::Reserved);
                self.set_if_empty(self.size - 11 + j, i, Cell::Reserved);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `#` dark, `.` light, `r` reserved, space for a data cell.
    fn draw(matrix: &QrMatrix) -> Vec<String> {
        (0..matrix.size)
            .map(|row| {
                (0..matrix.size)
                    .map(|col| match matrix.get(row, col) {
                        Cell::Dark => '#',
                        Cell::Light => '.',
                        Cell::Reserved => 'r',
                        Cell::Empty => ' ',
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn version_1_has_finders_separators_timing_and_format_cells() {
        assert_eq!(
            draw(&QrMatrix::function_patterns(1)),
            [
                "#######.r    .#######",
                "#.....#.r    .#.....#",
                "#.###.#.r    .#.###.#",
                "#.###.#.r    .#.###.#",
                "#.###.#.r    .#.###.#",
                "#.....#.r    .#.....#",
                "#######.#.#.#.#######",
                "........r    ........",
                "rrrrrr#rr    rrrrrrrr",
                "      .              ",
                "      #              ",
                "      .              ",
                "      #              ",
                "........#            ",
                "#######.r            ",
                "#.....#.r            ",
                "#.###.#.r            ",
                "#.###.#.r            ",
                "#.###.#.r            ",
                "#.....#.r            ",
                "#######.r            ",
            ]
        );
    }

    #[test]
    fn version_7_adds_alignment_patterns_and_version_cells() {
        let drawn = draw(&QrMatrix::function_patterns(7));
        let slice = |rows: std::ops::Range<usize>, cols: std::ops::Range<usize>| {
            drawn[rows]
                .iter()
                .map(|row| row.chars().skip(cols.start).take(cols.len()).collect())
                .collect::<Vec<String>>()
        };
        // Centred on (22, 22).
        assert_eq!(
            slice(20..25, 20..25),
            ["#####", "#...#", "#.#.#", "#...#", "#####"]
        );
        // Centred on (6, 22), across the timing row.
        assert_eq!(
            slice(4..9, 20..25),
            ["#####", "#...#", "#.#.#", "#...#", "#####"]
        );
        // The version blocks beside the far finders.
        assert_eq!(slice(0..6, 34..37), ["rrr"; 6]);
        assert_eq!(slice(34..37, 0..6), ["rrrrrr"; 3]);
    }

    /// What the function patterns leave free is the room for data that the
    /// standard gives each version (ISO/IEC 18004 table 1).
    #[test]
    fn each_version_leaves_its_data_modules_free() {
        for version in 1..=40 {
            let mut room = (16 * version + 128) * version + 64;
            if version >= 2 {
                let alignments = version / 7 + 2;
                room -= (25 * alignments - 10) * alignments - 55;
            }
            if version >= 7 {
                room -= 36;
            }
            let matrix = QrMatrix::function_patterns(version);
            let free = matrix.cells.iter().filter(|&&cell| cell == Cell::Empty);
            assert_eq!(free.count(), room, "version {version}");
        }
    }
}
