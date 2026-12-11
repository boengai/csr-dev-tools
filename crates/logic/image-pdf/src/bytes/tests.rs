use super::*;

#[test]
fn numbers_are_read_big_endian_and_a_short_file_has_none() {
    let bytes = [1, 2, 3, 4, 5];
    assert_eq!(be16(&bytes, 0), Some(0x0102));
    assert_eq!(be16(&bytes, 3), Some(0x0405));
    assert_eq!(be16(&bytes, 4), None);
    assert_eq!(be16(&bytes, usize::MAX), None);
    assert_eq!(be32(&bytes, 0), Some(0x0102_0304));
    assert_eq!(be32(&bytes, 1), Some(0x0203_0405));
    assert_eq!(be32(&bytes, 2), None);
    assert_eq!(be32(&bytes, usize::MAX), None);
}

#[test]
fn text_is_found_only_where_it_all_fits() {
    let bytes = b"abcde";
    assert!(has(bytes, 0, b"abc"));
    assert!(has(bytes, 2, b"cde"));
    assert!(has(bytes, 5, b""));
    assert!(!has(bytes, 3, b"cde"));
    assert!(!has(bytes, 0, b"abd"));
    assert!(!has(bytes, 1, b"abc"));
    assert!(!has(bytes, usize::MAX, b"a"));
}
