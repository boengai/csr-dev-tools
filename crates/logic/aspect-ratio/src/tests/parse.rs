use super::*;

#[test]
fn parses_colon_format_16_9() {
    assert_eq!(parse_ratio("16:9"), Some(ratio(16.0, 9.0)));
}

#[test]
fn parses_colon_format_4_3() {
    assert_eq!(parse_ratio("4:3"), Some(ratio(4.0, 3.0)));
}

#[test]
fn parses_colon_format_1_1() {
    assert_eq!(parse_ratio("1:1"), Some(ratio(1.0, 1.0)));
}

#[test]
fn parses_decimal_format_1_778_as_w_to_1() {
    assert_eq!(parse_ratio("1.778"), Some(ratio(1.778, 1.0)));
}

#[test]
fn returns_null_for_empty_string() {
    assert_eq!(parse_ratio(""), None);
}

#[test]
fn returns_null_for_whitespace_only_string() {
    assert_eq!(parse_ratio("   "), None);
}

#[test]
fn returns_null_for_invalid_format_abc() {
    assert_eq!(parse_ratio("abc"), None);
}

#[test]
fn returns_null_for_zero_ratio_0_9() {
    assert_eq!(parse_ratio("0:9"), None);
}

#[test]
fn returns_null_for_zero_ratio_16_0() {
    assert_eq!(parse_ratio("16:0"), None);
}

#[test]
fn returns_null_for_negative_ratio_minus_16_9() {
    assert_eq!(parse_ratio("-16:9"), None);
}

#[test]
fn returns_null_for_too_many_colons_16_9_4() {
    assert_eq!(parse_ratio("16:9:4"), None);
}

#[test]
fn trims_whitespace_before_parsing() {
    assert_eq!(parse_ratio("  16:9  "), Some(ratio(16.0, 9.0)));
}

#[test]
fn a_side_is_read_as_javascript_reads_a_number() {
    assert_eq!(parse_ratio(" 16 : 9 "), Some(ratio(16.0, 9.0)));
    assert_eq!(parse_ratio("0x10:9"), Some(ratio(16.0, 9.0)));
    assert_eq!(parse_ratio("1e1:5"), Some(ratio(10.0, 5.0)));
    assert_eq!(parse_ratio(".5"), Some(ratio(0.5, 1.0)));
    assert_eq!(parse_ratio("16:"), None);
    assert_eq!(parse_ratio(":9"), None);
    assert_eq!(parse_ratio("inf"), None);
    assert_eq!(parse_ratio("NaN:9"), None);
}
