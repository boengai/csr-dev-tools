//! What each part does alone, beyond the React spec: edge prefixes, what
//! `main`'s hand-written checks refuse that `std::net` takes (and the other way
//! round), and the prefixes.

use super::*;

#[test]
fn a_leading_zero_on_a_part_is_refused_but_a_lone_zero_is_not() {
    assert!(!validate_ipv4("01.2.3.4"));
    assert!(!validate_ipv4("1.2.3.04"));
    assert!(!validate_ipv4("1.2.3.00"));
    assert!(!validate_ipv4("0001.2.3.4"));
    assert!(validate_ipv4("0.0.0.0"));
    assert!(validate_ipv4("10.20.30.40"));
}

#[test]
fn a_part_is_all_ascii_digits_and_at_most_255() {
    for ip in [
        "1.2.3.4 ",
        " 1.2.3.4",
        "1.2.3.4\n",
        "1.2.3.+4",
        "1.2.3.٤",
        "1.2.3.４",
        "1.2..4",
        ".1.2.3",
        "1.2.3.",
        "1.2.3.1000",
        "1.2.3.99999999999999999999",
        "1.2.3.256",
        "1.2.3.-0",
        "1.2.3.0x1",
        "1.2.3.1e1",
        "1,2,3,4",
    ] {
        assert!(!validate_ipv4(ip), "{ip:?}");
    }
    assert_eq!(parse_ipv4("255.255.255.255"), Some(u32::MAX));
    assert_eq!(parse_ipv4("1.2.3.255"), Some(0x0102_03FF));
}

#[test]
fn an_address_has_exactly_four_parts() {
    assert!(!validate_ipv4("1.2.3"));
    assert!(!validate_ipv4("1.2.3.4.5"));
    assert!(!validate_ipv4("1"));
    assert!(!validate_ipv4("."));
}

#[test]
fn a_mask_is_ones_and_then_zeros() {
    for prefix in 0..=32 {
        assert!(validate_subnet_mask(&prefix_to_mask(prefix)), "{prefix}");
        assert_eq!(mask_to_prefix(&prefix_to_mask(prefix)), prefix);
    }
    for mask in [
        "0.0.0.1",
        "127.0.0.0",
        "255.255.255.1",
        "255.255.255.253",
        "255.255.255.129",
        "0.255.255.255",
        "1.0.0.0",
        "255.255.255",
        "255.255.255.00",
    ] {
        assert!(!validate_subnet_mask(mask), "{mask}");
    }
}

#[test]
fn a_prefix_is_an_integer_from_0_to_32() {
    assert!(validate_prefix_length(0.0));
    assert!(validate_prefix_length(32.0));
    assert!(!validate_prefix_length(-0.5));
    assert!(!validate_prefix_length(32.5));
    assert!(!validate_prefix_length(f64::INFINITY));
    assert!(!validate_prefix_length(f64::NEG_INFINITY));
}

#[test]
fn a_cidr_prefix_is_digits_and_may_have_leading_zeros() {
    let prefix = |text: &str| parse_cidr(text).map(|parsed| parsed.prefix_length);
    assert_eq!(prefix("1.2.3.4/0"), Some(0));
    assert_eq!(prefix("1.2.3.4/00"), Some(0));
    assert_eq!(prefix("1.2.3.4/000000000000000000000000"), Some(0));
    assert_eq!(prefix("1.2.3.4/024"), Some(24));
    assert_eq!(prefix("1.2.3.4/0000000000000000000032"), Some(32));
    assert_eq!(prefix("1.2.3.4/32"), Some(32));
    assert_eq!(prefix("1.2.3.4/33"), None);
    assert_eq!(prefix("1.2.3.4/100"), None);
    assert_eq!(prefix("1.2.3.4/256"), None);
    assert_eq!(prefix("1.2.3.4/99999999999999999999999"), None);
    for text in [
        "1.2.3.4/",
        "1.2.3.4/-1",
        "1.2.3.4/+1",
        "1.2.3.4/1.5",
        "1.2.3.4/ 1",
        "1.2.3.4/1 ",
        "1.2.3.4/1\n",
        "1.2.3.4/٢٤",
        "1.2.3.4//24",
        "1.2.3.4/24/",
        "1.2.3.4/24/8",
        "/24",
        " 1.2.3.4/24",
        "1.2.3.4 /24",
        "1.2.3.04/24",
        "",
        "/",
    ] {
        assert_eq!(parse_cidr(text), None, "{text:?}");
    }
}

#[test]
fn the_address_of_a_cidr_is_kept_as_typed() {
    assert_eq!(
        parse_cidr("10.0.0.5/8").map(|parsed| parsed.ip),
        Some("10.0.0.5")
    );
}

#[test]
fn every_prefix_from_0_to_32_has_its_mask_and_counts() {
    for prefix in 0..=32_u8 {
        let result = calculate_subnet("192.168.77.123", prefix);
        let mask = if prefix == 0 {
            0
        } else {
            u32::MAX << (32 - prefix)
        };
        assert_eq!(result.subnet_mask, number_to_ip(mask), "{prefix}");
        assert_eq!(result.wildcard_mask, number_to_ip(!mask), "{prefix}");
        assert_eq!(result.prefix_length, prefix);
        assert_eq!(result.cidr, format!("{}/{prefix}", result.network_address));
        let expected = match prefix {
            32 => 1,
            31 => 2,
            _ => (1_u64 << (32 - prefix)) - 2,
        };
        assert_eq!(result.total_hosts, expected, "{prefix}");
        assert_eq!(result.binary_mask, ip_to_binary(&result.subnet_mask));
        assert_eq!(result.binary_ip, ip_to_binary("192.168.77.123"));
    }
}

#[test]
fn the_edge_prefixes_have_no_usable_hosts_to_give_up_or_all_of_them() {
    let r32 = calculate_subnet("255.255.255.255", 32);
    assert_eq!(r32.first_usable_host, "255.255.255.255");
    assert_eq!(r32.last_usable_host, "255.255.255.255");
    assert_eq!(r32.wildcard_mask, "0.0.0.0");
    let r31 = calculate_subnet("255.255.255.255", 31);
    assert_eq!(r31.network_address, "255.255.255.254");
    assert_eq!(r31.broadcast_address, "255.255.255.255");
    assert_eq!(r31.first_usable_host, "255.255.255.254");
    let r30 = calculate_subnet("1.2.3.7", 30);
    assert_eq!(r30.network_address, "1.2.3.4");
    assert_eq!(r30.first_usable_host, "1.2.3.5");
    assert_eq!(r30.last_usable_host, "1.2.3.6");
    assert_eq!(r30.broadcast_address, "1.2.3.7");
}
