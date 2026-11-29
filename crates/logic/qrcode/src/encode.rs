//! Byte-mode data encoding, version selection and block interleaving.

mod ec_table;

use crate::ec;
use ec_table::EC_TABLE;

/// One version and level of the block table: the error correction codewords
/// per block, then each group's `(block count, data codewords per block)`.
type Blocks = (usize, &'static [(usize, usize)]);

/// Error correction level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum EcLevel {
    L,
    M,
    Q,
    H,
}

impl EcLevel {
    /// `L`, `M`, `Q` or `H`, in either case.
    pub(crate) fn parse(name: &str) -> Option<EcLevel> {
        match name.to_uppercase().as_str() {
            "L" => Some(EcLevel::L),
            "M" => Some(EcLevel::M),
            "Q" => Some(EcLevel::Q),
            "H" => Some(EcLevel::H),
            _ => None,
        }
    }

    fn index(self) -> usize {
        match self {
            EcLevel::L => 0,
            EcLevel::M => 1,
            EcLevel::Q => 2,
            EcLevel::H => 3,
        }
    }
}

/// Byte-mode data capacity for versions 1-40 at EC levels [L, M, Q, H].
const BYTE_CAPACITY: [[usize; 4]; 40] = [
    [17, 14, 11, 7],          // V1
    [32, 26, 20, 14],         // V2
    [53, 42, 32, 24],         // V3
    [78, 62, 46, 34],         // V4
    [106, 84, 60, 44],        // V5
    [134, 106, 74, 58],       // V6
    [154, 122, 86, 64],       // V7
    [192, 152, 108, 84],      // V8
    [230, 180, 130, 98],      // V9
    [271, 213, 151, 119],     // V10
    [321, 251, 177, 137],     // V11
    [367, 287, 203, 155],     // V12
    [425, 331, 241, 177],     // V13
    [458, 362, 258, 194],     // V14
    [520, 412, 292, 220],     // V15
    [586, 450, 322, 250],     // V16
    [644, 504, 364, 280],     // V17
    [718, 560, 394, 310],     // V18
    [792, 624, 442, 338],     // V19
    [858, 666, 482, 382],     // V20
    [929, 711, 509, 403],     // V21
    [1003, 779, 565, 439],    // V22
    [1091, 857, 611, 461],    // V23
    [1171, 911, 661, 511],    // V24
    [1273, 997, 715, 535],    // V25
    [1367, 1059, 751, 593],   // V26
    [1465, 1125, 805, 625],   // V27
    [1528, 1190, 868, 658],   // V28
    [1628, 1264, 908, 698],   // V29
    [1732, 1370, 982, 742],   // V30
    [1840, 1452, 1030, 790],  // V31
    [1952, 1538, 1112, 842],  // V32
    [2068, 1628, 1168, 898],  // V33
    [2188, 1722, 1228, 958],  // V34
    [2303, 1809, 1283, 983],  // V35
    [2431, 1911, 1351, 1051], // V36
    [2563, 1989, 1423, 1093], // V37
    [2699, 2099, 1499, 1139], // V38
    [2809, 2213, 1579, 1219], // V39
    [2953, 2331, 1663, 1273], // V40
];

/// Find the smallest QR version that can hold `data_len` bytes at the given EC level.
fn select_version(data_len: usize, ec: EcLevel) -> Option<usize> {
    BYTE_CAPACITY
        .iter()
        .position(|capacity| capacity[ec.index()] >= data_len)
        .map(|row| row + 1)
}

fn data_codeword_count(version: usize, ec: EcLevel) -> usize {
    let (_, groups) = EC_TABLE[version - 1][ec.index()];
    groups.iter().map(|&(count, length)| count * length).sum()
}

/// Encode data in byte mode. Returns (version, codewords) or None if too large.
pub(crate) fn encode_data(data: &[u8], ec: EcLevel) -> Option<(usize, Vec<u8>)> {
    let version = select_version(data.len(), ec)?;

    // Mode indicator: 0100 (byte mode)
    let mut bits = vec![false, true, false, false];

    // Character count indicator
    let cc_bits = if version <= 9 { 8 } else { 16 };
    bits.extend((0..cc_bits).rev().map(|i| (data.len() >> i) & 1 == 1));

    // Data
    bits.extend(
        data.iter()
            .flat_map(|&byte| (0..8).rev().map(move |i| (byte >> i) & 1 == 1)),
    );

    // Terminator. Every capacity leaves room for all four bits, and they end
    // the stream on a byte: 4 + 8 or 16 + 8 per byte of data + 4.
    bits.extend([false; 4]);

    let mut codewords: Vec<u8> = bits
        .chunks(8)
        .map(|byte| byte.iter().fold(0, |value, &bit| value * 2 + u8::from(bit)))
        .collect();

    // Pad with alternating 0xEC, 0x11
    let missing = data_codeword_count(version, ec) - codewords.len();
    codewords.extend([0xEC, 0x11].into_iter().cycle().take(missing));

    Some((version, codewords))
}

/// Interleave data and EC blocks per QR spec.
pub(crate) fn interleave(version: usize, ec: EcLevel, data_codewords: &[u8]) -> Vec<u8> {
    let (ec_per_block, groups) = EC_TABLE[version - 1][ec.index()];

    // Split data into blocks
    let mut blocks_data = Vec::new();
    let mut rest = data_codewords;
    for &(count, length) in groups {
        for _ in 0..count {
            let (block, after) = rest.split_at(length);
            blocks_data.push(block);
            rest = after;
        }
    }

    // Generate EC for each block
    let blocks_ec: Vec<Vec<u8>> = blocks_data
        .iter()
        .map(|block| ec::rs_encode(block, ec_per_block))
        .collect();

    let mut result = by_column(&blocks_data);
    result.extend(by_column(&blocks_ec));
    result
}

/// Each block's first byte, then each block's second, and so on. A shorter
/// block drops out once it is used up.
fn by_column(blocks: &[impl AsRef<[u8]>]) -> Vec<u8> {
    let longest = blocks.iter().map(|block| block.as_ref().len()).max();
    (0..longest.unwrap_or(0))
        .flat_map(|i| blocks.iter().filter_map(move |block| block.as_ref().get(i)))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: [EcLevel; 4] = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];

    #[test]
    fn levels_parse_in_either_case() {
        for (name, level) in ["L", "M", "Q", "H"].into_iter().zip(LEVELS) {
            assert_eq!(EcLevel::parse(name), Some(level));
            assert_eq!(EcLevel::parse(&name.to_lowercase()), Some(level));
        }
        for name in ["", "X", "LL", "medium", "m "] {
            assert_eq!(EcLevel::parse(name), None, "{name:?}");
        }
    }

    #[test]
    fn version_selection_small() {
        assert_eq!(select_version(5, EcLevel::M), Some(1));
    }

    #[test]
    fn version_selection_medium() {
        assert_eq!(select_version(100, EcLevel::L), Some(5));
    }

    #[test]
    fn version_selection_too_large() {
        assert_eq!(select_version(5000, EcLevel::L), None);
    }

    #[test]
    fn a_version_takes_up_to_its_capacity() {
        assert_eq!(select_version(0, EcLevel::L), Some(1));
        assert_eq!(select_version(17, EcLevel::L), Some(1));
        assert_eq!(select_version(18, EcLevel::L), Some(2));
        assert_eq!(select_version(2953, EcLevel::L), Some(40));
        assert_eq!(select_version(2954, EcLevel::L), None);
        assert_eq!(select_version(1274, EcLevel::H), None);
    }

    #[test]
    fn each_capacity_is_what_its_data_codewords_hold() {
        for version in 1..=40 {
            for level in LEVELS {
                let count_bits = if version <= 9 { 8 } else { 16 };
                let bits = data_codeword_count(version, level) * 8;
                assert_eq!(
                    BYTE_CAPACITY[version - 1][level.index()],
                    (bits - 4 - count_bits) / 8,
                    "version {version} {level:?}"
                );
            }
        }
    }

    /// The blocks of each row add up to what the symbol has room for: its
    /// modules, less the function patterns (ISO/IEC 18004 table 1).
    #[test]
    fn each_row_of_blocks_fills_its_symbol() {
        for version in 1..=40 {
            let mut room = (16 * version + 128) * version + 64;
            if version >= 2 {
                let alignments = version / 7 + 2;
                room -= (25 * alignments - 10) * alignments - 55;
            }
            if version >= 7 {
                room -= 36;
            }
            for level in LEVELS {
                let (ec_per_block, groups) = EC_TABLE[version - 1][level.index()];
                let blocks: usize = groups.iter().map(|&(count, _)| count).sum();
                assert_eq!(
                    data_codeword_count(version, level) + ec_per_block * blocks,
                    room / 8,
                    "version {version} {level:?}"
                );
            }
        }
    }

    #[test]
    fn encode_data_hello_v1m() {
        let (version, codewords) = encode_data(b"Hello", EcLevel::M).unwrap();
        assert_eq!(version, 1);
        // Mode 0100, count 5, "Hello", four zero bits, then EC and 11 in turn.
        assert_eq!(
            codewords,
            [
                0x40, 0x54, 0x86, 0x56, 0xC6, 0xC6, 0xF0, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC,
                0x11, 0xEC,
            ]
        );
    }

    #[test]
    fn the_count_takes_16_bits_from_version_10() {
        let (version, codewords) = encode_data(&[b'a'; 180], EcLevel::M).unwrap();
        assert_eq!(version, 9);
        assert_eq!(codewords[..3], [0x4B, 0x46, 0x16]);

        let (version, codewords) = encode_data(&[b'a'; 200], EcLevel::M).unwrap();
        assert_eq!(version, 10);
        assert_eq!(codewords[..4], [0x40, 0x0C, 0x86, 0x16]);
    }

    #[test]
    fn data_past_the_largest_version_is_refused() {
        assert_eq!(encode_data(&[0; 1274], EcLevel::H), None);
    }

    #[test]
    fn interleave_takes_one_byte_of_each_block_in_turn() {
        // Version 5 Q: two blocks of 15, then two of 16, with 18 EC each.
        let data: Vec<u8> = (0..62).collect();
        let blocks = [&data[..15], &data[15..30], &data[30..46], &data[46..]];

        let mut expected = Vec::new();
        for i in 0..15 {
            expected.extend(blocks.map(|block| block[i]));
        }
        expected.extend([blocks[2][15], blocks[3][15]]);
        let corrections = blocks.map(|block| ec::rs_encode(block, 18));
        for i in 0..18 {
            expected.extend(corrections.iter().map(|correction| correction[i]));
        }

        assert_eq!(interleave(5, EcLevel::Q, &data), expected);
    }
}
