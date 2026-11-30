//! The format and version information, with their BCH codes.

use super::{Cell, QrMatrix};
use crate::encode::EcLevel;

/// `data`, `data_bits` long, followed by its `check_bits` BCH remainder.
fn with_bch(data: u32, data_bits: u32, check_bits: u32, generator: u32) -> u32 {
    let shifted = data << check_bits;
    let mut remainder = shifted;
    for i in (0..data_bits).rev() {
        if remainder & (1 << (i + check_bits)) != 0 {
            remainder ^= generator << i;
        }
    }
    shifted + remainder
}

/// The 15 format bits: BCH(15,5) over the level and the mask, then masked.
fn format_bits(ec: EcLevel, mask_id: u8) -> u32 {
    let ec_bits: u32 = match ec {
        EcLevel::L => 0b01,
        EcLevel::M => 0b00,
        EcLevel::Q => 0b11,
        EcLevel::H => 0b10,
    };
    let format_data = ec_bits * 8 + u32::from(mask_id);
    with_bch(format_data, 5, 10, 0b101_0011_0111) ^ 0b101_0100_0001_0010
}

/// The 18 version bits: BCH(18,6) over the version number.
fn version_bits(version: u32) -> u32 {
    with_bch(version, 6, 12, 0b1_1111_0010_0101)
}

impl QrMatrix {
    /// Write the format information, most significant bit first.
    ///
    /// The part along row 8 that ends the second copy starts one bit late and
    /// stops a column short, so only the other copy reads as the standard
    /// writes it. React's package wrote it so, and the split keeps its output.
    pub(super) fn write_format(&mut self, ec: EcLevel, mask_id: u8) {
        let size = self.size;
        let bits = format_bits(ec, mask_id);

        // Row 8, then column 8: where each of the 15 bits goes
        let along_row: [usize; 15] = [
            0,
            1,
            2,
            3,
            4,
            5,
            7,
            8,
            size - 8,
            size - 7,
            size - 6,
            size - 5,
            size - 4,
            size - 3,
            size - 2,
        ];
        let along_column: [usize; 15] = [
            size - 1,
            size - 2,
            size - 3,
            size - 4,
            size - 5,
            size - 6,
            size - 7,
            8,
            7,
            5,
            4,
            3,
            2,
            1,
            0,
        ];

        for (i, (col, row)) in along_row.into_iter().zip(along_column).enumerate() {
            let cell = Cell::module((bits >> (14 - i)) & 1 == 1);
            self.set(8, col, cell);
            self.set(row, 8, cell);
        }
    }

    /// Write the version information (V7+).
    pub(super) fn write_version(&mut self, version: usize) {
        if version < 7 {
            return;
        }
        let bits = version_bits(u32::try_from(version).unwrap_or_default());

        // Place version bits in two 6x3 rectangles
        for i in 0..6 {
            for j in 0..3 {
                let cell = Cell::module((bits >> (i * 3 + j)) & 1 == 1);
                // Bottom-left area
                self.set(self.size - 11 + j, i, cell);
                // Top-right area
                self.set(i, self.size - 11 + j, cell);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ISO/IEC 18004's 32 format strings, masks 0 to 7 for each level.
    #[test]
    fn format_bits_match_the_standard() {
        let table = [
            (
                EcLevel::L,
                [
                    0x77C4, 0x72F3, 0x7DAA, 0x789D, 0x662F, 0x6318, 0x6C41, 0x6976,
                ],
            ),
            (
                EcLevel::M,
                [
                    0x5412, 0x5125, 0x5E7C, 0x5B4B, 0x45F9, 0x40CE, 0x4F97, 0x4AA0,
                ],
            ),
            (
                EcLevel::Q,
                [
                    0x355F, 0x3068, 0x3F31, 0x3A06, 0x24B4, 0x2183, 0x2EDA, 0x2BED,
                ],
            ),
            (
                EcLevel::H,
                [
                    0x1689, 0x13BE, 0x1CE7, 0x19D0, 0x0762, 0x0255, 0x0D0C, 0x083B,
                ],
            ),
        ];
        for (level, expected) in table {
            for (mask_id, bits) in (0u8..).zip(expected) {
                assert_eq!(format_bits(level, mask_id), bits, "{level:?} {mask_id}");
            }
        }
    }

    #[test]
    fn version_bits_match_the_standard() {
        for (version, bits) in [
            (7, 0x07C94),
            (8, 0x085BC),
            (9, 0x09A99),
            (10, 0x0A4D3),
            (21, 0x15683),
            (32, 0x209D5),
            (40, 0x28C69),
        ] {
            assert_eq!(version_bits(version), bits, "version {version}");
        }
    }

    fn bits_at(matrix: &QrMatrix, cells: impl IntoIterator<Item = (usize, usize)>) -> u32 {
        cells.into_iter().fold(0, |bits, (row, col)| {
            bits * 2 + u32::from(matrix.get(row, col) == Cell::Dark)
        })
    }

    #[test]
    fn format_cells_hold_the_bits_most_significant_first() {
        for (level, mask_id) in [(EcLevel::L, 4), (EcLevel::H, 1), (EcLevel::Q, 7)] {
            let mut matrix = QrMatrix::function_patterns(2);
            matrix.write_format(level, mask_id);
            let bits = format_bits(level, mask_id);

            // The copy around the top-left finder.
            let around = [0, 1, 2, 3, 4, 5, 7, 8]
                .map(|col| (8, col))
                .into_iter()
                .chain([7, 5, 4, 3, 2, 1, 0].map(|row| (row, 8)));
            assert_eq!(bits_at(&matrix, around), bits);

            // Column 8 above the bottom-left finder: the first seven bits.
            let below = (0..7).map(|i| (24 - i, 8));
            assert_eq!(bits_at(&matrix, below), bits >> 8);

            // Row 8 under the top-right finder: the last seven bits, a column
            // early, and the last cell is left unwritten (see `write_format`).
            let right = (17..24).map(|col| (8, col));
            assert_eq!(bits_at(&matrix, right), bits & 0x7F);
            assert_eq!(matrix.get(8, 24), Cell::Reserved);
        }
    }

    #[test]
    fn version_cells_hold_the_bits_in_both_blocks() {
        let mut matrix = QrMatrix::function_patterns(7);
        matrix.write_version(7);
        // Least significant bit first, so read from the far end.
        let places = || (0..18).rev().map(|bit| (bit / 3, 34 + bit % 3));
        assert_eq!(bits_at(&matrix, places()), 0x07C94);
        let mirrored = places().map(|(row, col)| (col, row));
        assert_eq!(bits_at(&matrix, mirrored), 0x07C94);
    }

    #[test]
    fn versions_under_7_carry_no_version_information() {
        let mut matrix = QrMatrix::function_patterns(6);
        let before = matrix.cells.clone();
        matrix.write_version(6);
        assert_eq!(matrix.cells, before);
    }
}
