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
    /// Write the format information into both of its copies, ISO/IEC 18004
    /// §7.9.1, figure 25.
    ///
    /// Bit `b` is the one worth 2^b, so bit 14 is the most significant.
    pub(super) fn write_format(&mut self, ec: EcLevel, mask_id: u8) {
        let size = self.size;
        let bits = format_bits(ec, mask_id);

        for b in 0..15usize {
            let cell = Cell::module((bits >> b) & 1 == 1);

            // The copy around the top-left finder, as (row, column).
            let (row, col) = match b {
                0..=5 => (b, 8),
                6 => (7, 8),
                7 => (8, 8),
                8 => (8, 7),
                _ => (8, 14 - b),
            };
            self.set(row, col, cell);

            // The other copy is split: bits 0 to 7 run along row 8 under the
            // top-right finder, and bits 8 to 14 along column 8 beside the
            // bottom-left one.
            let (row, col) = if b < 8 {
                (8, size - 1 - b)
            } else {
                (size - 15 + b, 8)
            };
            self.set(row, col, cell);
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

    /// Where bit `b` of the format information sits in the copy around the
    /// top-left finder, from the figure in the standard.
    fn around(b: usize) -> (usize, usize) {
        match b {
            0..=5 => (b, 8),
            6 => (7, 8),
            7 => (8, 8),
            8 => (8, 7),
            _ => (8, 14 - b),
        }
    }

    /// The same for the copy split between the other two finders.
    fn beside(b: usize, size: usize) -> (usize, usize) {
        if b < 8 {
            (8, size - 1 - b)
        } else {
            (size - 15 + b, 8)
        }
    }

    fn read_format(matrix: &QrMatrix, place: impl Fn(usize) -> (usize, usize)) -> u32 {
        (0..15).fold(0, |word, b| {
            let (row, col) = place(b);
            word | (u32::from(matrix.get(row, col) == Cell::Dark) << b)
        })
    }

    #[test]
    fn both_copies_hold_the_format_word_for_every_level_and_mask() {
        for version in [1, 2, 10, 40] {
            let size = 4 * version + 17;
            for level in [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H] {
                for mask_id in 0..8 {
                    let mut matrix = QrMatrix::function_patterns(version);
                    matrix.write_format(level, mask_id);
                    let word = format_bits(level, mask_id);
                    let case = format!("{level:?} mask {mask_id}, version {version}");
                    assert_eq!(read_format(&matrix, around), word, "around, {case}");
                    assert_eq!(
                        read_format(&matrix, |b| beside(b, size)),
                        word,
                        "beside, {case}"
                    );
                    // The dark module is no format bit.
                    assert_eq!(matrix.get(size - 8, 8), Cell::Dark, "{case}");
                }
            }
        }
    }

    /// ISO/IEC 18004 Annex C's words for mask 0, each level; one more way to
    /// hold the encoder to the standard, apart from the 32-entry table above.
    #[test]
    fn the_first_mask_words_are_the_annex_c_ones() {
        for (level, word) in [
            (EcLevel::L, 0b111_0111_1100_0100),
            (EcLevel::M, 0b101_0100_0001_0010),
            (EcLevel::Q, 0b011_0101_0101_1111),
            (EcLevel::H, 0b001_0110_1000_1001),
        ] {
            let mut matrix = QrMatrix::function_patterns(1);
            matrix.write_format(level, 0);
            assert_eq!(read_format(&matrix, around), word, "{level:?}");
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
