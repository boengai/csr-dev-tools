//! The `calculateSubnet` and `computeSubnet` cases of `main`'s `ip-subnet.spec.ts`.

use super::*;

#[test]
fn calculates_192_168_1_0_24() {
    let result = calculate_subnet("192.168.1.0", 24);
    assert_eq!(result.network_address, "192.168.1.0");
    assert_eq!(result.broadcast_address, "192.168.1.255");
    assert_eq!(result.subnet_mask, "255.255.255.0");
    assert_eq!(result.wildcard_mask, "0.0.0.255");
    assert_eq!(result.first_usable_host, "192.168.1.1");
    assert_eq!(result.last_usable_host, "192.168.1.254");
    assert_eq!(result.total_hosts, 254);
}

#[test]
fn calculates_10_0_0_0_8() {
    let result = calculate_subnet("10.0.0.0", 8);
    assert_eq!(result.network_address, "10.0.0.0");
    assert_eq!(result.broadcast_address, "10.255.255.255");
    assert_eq!(result.first_usable_host, "10.0.0.1");
    assert_eq!(result.last_usable_host, "10.255.255.254");
    assert_eq!(result.total_hosts, 16_777_214);
}

#[test]
fn calculates_172_16_0_0_12() {
    let result = calculate_subnet("172.16.0.0", 12);
    assert_eq!(result.network_address, "172.16.0.0");
    assert_eq!(result.broadcast_address, "172.31.255.255");
}

#[test]
fn a_32_is_a_single_host() {
    let result = calculate_subnet("10.0.0.1", 32);
    assert_eq!(result.network_address, "10.0.0.1");
    assert_eq!(result.broadcast_address, "10.0.0.1");
    assert_eq!(result.first_usable_host, "10.0.0.1");
    assert_eq!(result.last_usable_host, "10.0.0.1");
    assert_eq!(result.total_hosts, 1);
}

#[test]
fn a_31_is_point_to_point() {
    let result = calculate_subnet("10.0.0.0", 31);
    assert_eq!(result.network_address, "10.0.0.0");
    assert_eq!(result.broadcast_address, "10.0.0.1");
    assert_eq!(result.first_usable_host, "10.0.0.0");
    assert_eq!(result.last_usable_host, "10.0.0.1");
    assert_eq!(result.total_hosts, 2);
}

#[test]
fn a_30_is_the_smallest_usable_subnet() {
    assert_eq!(calculate_subnet("10.0.0.0", 30).total_hosts, 2);
}

#[test]
fn a_0_is_the_entire_ipv4_space() {
    let result = calculate_subnet("0.0.0.0", 0);
    assert_eq!(result.network_address, "0.0.0.0");
    assert_eq!(result.broadcast_address, "255.255.255.255");
    assert_eq!(result.subnet_mask, "0.0.0.0");
    assert_eq!(result.wildcard_mask, "255.255.255.255");
    assert_eq!(result.first_usable_host, "0.0.0.1");
    assert_eq!(result.last_usable_host, "255.255.255.254");
    assert_eq!(result.total_hosts, 4_294_967_294);
}

#[test]
fn the_network_address_strips_the_host_bits() {
    let result = calculate_subnet("192.168.1.100", 24);
    assert_eq!(result.network_address, "192.168.1.0");
}

fn boxes(cidr: &str, ip: &str, mask: &str, mode: Mode) -> Input {
    Input {
        cidr: cidr.to_owned(),
        ip: ip.to_owned(),
        mask: mask.to_owned(),
        mode,
    }
}

fn result_of(input: &Input) -> Option<SubnetResult> {
    match input.compute() {
        Computation::Subnet(result) => Some(*result),
        _ => None,
    }
}

#[test]
fn computes_from_cidr_in_cidr_mode() {
    let input = boxes("10.0.0.0/8", "", "", Mode::Cidr);
    assert_eq!(
        result_of(&input).map(|result| result.subnet_mask),
        Some("255.0.0.0".to_owned())
    );
}

#[test]
fn reports_invalid_cidr() {
    let computation = boxes("nope", "", "", Mode::Cidr).compute();
    assert_eq!(computation, Computation::Invalid(Error::InvalidCidr));
    assert_eq!(
        Error::InvalidCidr.message(),
        "Invalid CIDR notation — expected format: x.x.x.x/y"
    );
}

#[test]
fn computes_from_ip_and_mask_in_ip_mask_mode_and_validates_both() {
    let ok = boxes("", "10.0.0.1", "255.255.0.0", Mode::IpMask);
    assert_eq!(
        result_of(&ok).map(|result| result.cidr),
        Some("10.0.0.0/16".to_owned())
    );
    let bad_ip = boxes("", "x", "255.255.0.0", Mode::IpMask).compute();
    assert_eq!(
        bad_ip.error().map(Error::message),
        Some("Invalid IPv4 address")
    );
    let bad_mask = boxes("", "10.0.0.1", "255.0.255.0", Mode::IpMask).compute();
    assert_eq!(
        bad_mask.error().map(Error::message),
        Some("Invalid subnet mask — mask must be contiguous")
    );
}

#[test]
fn returns_an_empty_result_for_empty_input() {
    assert_eq!(boxes("", "", "", Mode::Cidr).compute(), Computation::Empty);
    assert_eq!(
        boxes("", "", "", Mode::IpMask).compute(),
        Computation::Empty
    );
}
