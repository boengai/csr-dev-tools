//! The `ip-subnet` cases of `main`'s `ip-subnet.spec.ts`, down to `ipToBinary`.

use super::*;

#[test]
fn validate_ipv4_is_true_for_valid_addresses() {
    for ip in ["192.168.1.0", "0.0.0.0", "255.255.255.255", "10.0.0.1"] {
        assert!(validate_ipv4(ip), "{ip}");
    }
}

#[test]
fn validate_ipv4_is_false_for_invalid_addresses() {
    for ip in [
        "256.1.1.1",
        "1.2.3",
        "1.2.3.4.5",
        "abc.def.ghi.jkl",
        "01.02.03.04",
        "",
        "-1.0.0.0",
        "1.2.3.256",
    ] {
        assert!(!validate_ipv4(ip), "{ip}");
    }
}

#[test]
fn validate_subnet_mask_is_true_for_valid_masks() {
    for mask in [
        "255.255.255.0",
        "255.255.0.0",
        "255.0.0.0",
        "255.255.255.128",
        "255.255.255.252",
        "255.255.255.255",
        "0.0.0.0",
    ] {
        assert!(validate_subnet_mask(mask), "{mask}");
    }
}

#[test]
fn validate_subnet_mask_is_false_for_invalid_masks() {
    for mask in ["255.255.128.128", "255.0.255.0", "128.255.0.0"] {
        assert!(!validate_subnet_mask(mask), "{mask}");
    }
}

#[test]
fn validate_prefix_length_is_true_for_valid_prefixes() {
    for prefix in [0.0, 1.0, 8.0, 16.0, 24.0, 31.0, 32.0] {
        assert!(validate_prefix_length(prefix), "{prefix}");
    }
}

#[test]
fn validate_prefix_length_is_false_for_invalid_prefixes() {
    for prefix in [-1.0, 33.0, 1.5, f64::NAN] {
        assert!(!validate_prefix_length(prefix), "{prefix}");
    }
}

fn cidr(ip: &str, prefix_length: u8) -> ParsedCidr<'_> {
    ParsedCidr { ip, prefix_length }
}

#[test]
fn parse_cidr_parses_192_168_1_0_24() {
    assert_eq!(parse_cidr("192.168.1.0/24"), Some(cidr("192.168.1.0", 24)));
}

#[test]
fn parse_cidr_parses_10_0_0_0_8() {
    assert_eq!(parse_cidr("10.0.0.0/8"), Some(cidr("10.0.0.0", 8)));
}

#[test]
fn parse_cidr_returns_none_for_192_168_1_0_33() {
    assert_eq!(parse_cidr("192.168.1.0/33"), None);
}

#[test]
fn parse_cidr_returns_none_for_not_an_ip_24() {
    assert_eq!(parse_cidr("not-an-ip/24"), None);
}

#[test]
fn parse_cidr_returns_none_for_192_168_1_0_with_no_prefix() {
    assert_eq!(parse_cidr("192.168.1.0"), None);
}

const PAIRS: [(u8, &str); 7] = [
    (0, "0.0.0.0"),
    (8, "255.0.0.0"),
    (16, "255.255.0.0"),
    (24, "255.255.255.0"),
    (25, "255.255.255.128"),
    (30, "255.255.255.252"),
    (32, "255.255.255.255"),
];

#[test]
fn prefix_to_mask_gives_each_mask() {
    for (prefix, mask) in PAIRS {
        assert_eq!(prefix_to_mask(prefix), mask, "{prefix}");
    }
}

#[test]
fn mask_to_prefix_gives_each_prefix() {
    for (prefix, mask) in PAIRS {
        assert_eq!(mask_to_prefix(mask), prefix, "{mask}");
    }
}

#[test]
fn ip_to_number_converts_192_168_1_0() {
    assert_eq!(ip_to_number("192.168.1.0"), 3_232_235_776);
}

#[test]
fn ip_to_number_converts_0_0_0_0() {
    assert_eq!(ip_to_number("0.0.0.0"), 0);
}

#[test]
fn ip_to_number_converts_255_255_255_255() {
    assert_eq!(ip_to_number("255.255.255.255"), 4_294_967_295);
}

#[test]
fn number_to_ip_converts_back_to_192_168_1_0() {
    assert_eq!(number_to_ip(3_232_235_776), "192.168.1.0");
}

#[test]
fn number_to_ip_converts_0_back() {
    assert_eq!(number_to_ip(0), "0.0.0.0");
}

#[test]
fn number_to_ip_converts_4294967295_back() {
    assert_eq!(number_to_ip(4_294_967_295), "255.255.255.255");
}

#[test]
fn ip_to_binary_converts_192_168_1_0() {
    assert_eq!(
        ip_to_binary("192.168.1.0"),
        "11000000.10101000.00000001.00000000"
    );
}

#[test]
fn ip_to_binary_converts_255_255_255_0() {
    assert_eq!(
        ip_to_binary("255.255.255.0"),
        "11111111.11111111.11111111.00000000"
    );
}

#[test]
fn ip_to_binary_converts_0_0_0_0() {
    assert_eq!(
        ip_to_binary("0.0.0.0"),
        "00000000.00000000.00000000.00000000"
    );
}

#[test]
fn ip_to_binary_converts_255_255_255_255() {
    assert_eq!(
        ip_to_binary("255.255.255.255"),
        "11111111.11111111.11111111.11111111"
    );
}
