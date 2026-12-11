use super::*;
use crate::tests::fixtures::exif;

/// The block of an Exif segment of `fixtures`, after its `Exif\0\0`.
fn block(value: u16, little: bool) -> Vec<u8> {
    exif(value, little)[10..].to_vec()
}

/// A block of the given byte order whose one IFD holds `entries`, each of
/// `(tag, type, count, value)`.
fn tiff(little: bool, entries: &[(u16, u16, u32, u16)]) -> Vec<u8> {
    let two = |n: u16| {
        if little {
            n.to_le_bytes()
        } else {
            n.to_be_bytes()
        }
    };
    let four = |n: u32| {
        if little {
            n.to_le_bytes()
        } else {
            n.to_be_bytes()
        }
    };
    let mut bytes = vec![if little { b'I' } else { b'M' }; 2];
    bytes.extend(two(42));
    bytes.extend(four(8));
    bytes.extend(two(u16::try_from(entries.len()).unwrap()));
    for &(tag, kind, count, value) in entries {
        bytes.extend(two(tag));
        bytes.extend(two(kind));
        bytes.extend(four(count));
        bytes.extend(two(value));
        bytes.extend([0, 0]);
    }
    bytes.extend([0; 4]);
    bytes
}

#[test]
fn each_orientation_is_read_in_either_byte_order() {
    for little in [true, false] {
        for value in 1..=8 {
            assert_eq!(
                orientation(&block(value, little)),
                u8::try_from(value).unwrap(),
                "{value} {little}"
            );
        }
    }
}

#[test]
fn a_value_out_of_range_is_upright() {
    for value in [0, 9, 255, 256, 0x0600] {
        for little in [true, false] {
            assert_eq!(orientation(&block(value, little)), 1, "{value}");
        }
    }
}

#[test]
fn the_orientation_is_found_among_other_entries() {
    let entries = [(0x010F, 2, 1, 7), (0x0112, 3, 1, 8), (0x0131, 2, 1, 5)];
    assert_eq!(orientation(&tiff(true, &entries)), 8);
    assert_eq!(orientation(&tiff(false, &entries)), 8);
    // Another tag with the right shape is not it.
    assert_eq!(orientation(&tiff(true, &[(0x0113, 3, 1, 6)])), 1);
}

#[test]
fn an_entry_that_is_not_one_short_is_not_an_orientation() {
    assert_eq!(orientation(&tiff(true, &[(0x0112, 4, 1, 6)])), 1, "a LONG");
    assert_eq!(
        orientation(&tiff(true, &[(0x0112, 3, 2, 6)])),
        1,
        "two values"
    );
    assert_eq!(orientation(&tiff(true, &[(0x0112, 3, 0, 6)])), 1, "none");
    assert_eq!(orientation(&tiff(true, &[(0x0112, 3, 1, 6)])), 6);
}

#[test]
fn a_block_that_says_nothing_is_upright() {
    assert_eq!(orientation(&[]), 1);
    assert_eq!(orientation(b"II"), 1);
    // A byte order that is neither.
    let mut other = block(6, true);
    other[..2].copy_from_slice(b"XX");
    assert_eq!(orientation(&other), 1);
    // A first number that is not 42, in either order.
    for (little, at) in [(true, 2), (false, 3)] {
        let mut wrong = block(6, little);
        wrong[at] = 43;
        assert_eq!(orientation(&wrong), 1, "{little}");
    }
    assert_eq!(orientation(&[]), 1);
}

#[test]
fn a_block_that_is_cut_short_is_upright() {
    let whole = block(6, true);
    for length in 0..whole.len() - 4 {
        assert_eq!(orientation(&whole[..length]), 1, "{length}");
    }
    // The cut that leaves the entry whole reads it.
    assert_eq!(orientation(&whole[..whole.len() - 4]), 6);
}

#[test]
fn an_offset_outside_the_block_is_upright() {
    let mut bytes = block(6, false);
    bytes[4..8].copy_from_slice(&[0xFF, 0xFF, 0, 0]);
    assert_eq!(orientation(&bytes), 1);
    bytes[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(orientation(&bytes), 1);
    // An entry count larger than the block.
    let mut many = block(6, false);
    many[8..10].copy_from_slice(&[0xFF, 0xFF]);
    many[10..12].copy_from_slice(&[0x01, 0x0F]);
    assert_eq!(orientation(&many), 1);
}

#[test]
fn the_scan_for_the_entry_is_bound_by_the_block() {
    let entries = vec![(0x0100, 3, 1, 1); 40];
    assert_eq!(orientation(&tiff(true, &entries)), 1);
}
