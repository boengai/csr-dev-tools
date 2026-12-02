//! What the boxes say and how the handlers rewrite them, beyond the React
//! spec: blanks that are not trimmed, the start, the modes, the presets, and
//! the writing of the result.

use super::*;

fn boxes(cidr: &str, ip: &str, mask: &str, mode: Mode) -> Input {
    Input {
        cidr: cidr.to_owned(),
        ip: ip.to_owned(),
        mask: mask.to_owned(),
        mode,
    }
}

#[test]
fn blank_boxes_are_empty_and_text_is_not_trimmed_for_the_rest() {
    assert_eq!(
        boxes(" \t\n\u{feff}", "", "", Mode::Cidr).compute(),
        Computation::Empty
    );
    assert_eq!(
        boxes(" 10.0.0.0/8", "", "", Mode::Cidr).compute(),
        Computation::Invalid(Error::InvalidCidr)
    );
    assert_eq!(
        boxes("10.0.0.0/8 ", "", "", Mode::Cidr).compute(),
        Computation::Invalid(Error::InvalidCidr)
    );
    // A box of another mode is not read.
    assert_eq!(
        boxes("", "x", "y", Mode::Cidr).compute(),
        Computation::Empty
    );
    assert_eq!(
        boxes("x", "", "", Mode::IpMask).compute(),
        Computation::Empty
    );
    // One blank box is an error for the mode that reads both.
    assert_eq!(
        boxes("", "", "255.0.0.0", Mode::IpMask).compute(),
        Computation::Invalid(Error::InvalidAddress)
    );
    assert_eq!(
        boxes("", "10.0.0.1", "", Mode::IpMask).compute(),
        Computation::Invalid(Error::InvalidMask)
    );
    assert_eq!(
        boxes("", " 10.0.0.1", "255.0.0.0", Mode::IpMask).compute(),
        Computation::Invalid(Error::InvalidAddress)
    );
    assert_eq!(
        boxes("", "10.0.0.1", "255.0.0.0 ", Mode::IpMask).compute(),
        Computation::Invalid(Error::InvalidMask)
    );
}

#[test]
fn the_tool_starts_on_the_default_cidr() {
    let input = Input::default();
    assert_eq!(input, boxes("192.168.1.0/24", "", "", Mode::Cidr));
    assert_eq!(DEFAULT_CIDR, "192.168.1.0/24");
    assert_eq!(
        input.compute().result().map(|result| result.total_hosts),
        Some(254)
    );
}

#[test]
fn a_mode_has_a_value_it_is_found_by() {
    assert_eq!(Mode::Cidr.value(), "cidr");
    assert_eq!(Mode::IpMask.value(), "ip-mask");
    assert_eq!(Mode::from_value("cidr"), Some(Mode::Cidr));
    assert_eq!(Mode::from_value("ip-mask"), Some(Mode::IpMask));
    assert_eq!(Mode::from_value("CIDR"), None);
    assert_eq!(Mode::from_value(""), None);
}

#[test]
fn the_computation_says_its_error_or_its_result_and_not_both() {
    let ok = boxes("10.0.0.0/8", "", "", Mode::Cidr).compute();
    assert!(ok.result().is_some() && ok.error().is_none());
    let bad = boxes("x", "", "", Mode::Cidr).compute();
    assert!(bad.result().is_none() && bad.error() == Some(Error::InvalidCidr));
    let empty = Computation::Empty;
    assert!(empty.result().is_none() && empty.error().is_none());
}

#[test]
fn going_to_ip_and_mask_fills_them_from_the_result() {
    let next = boxes("192.168.1.77/24", "old", "old", Mode::Cidr).switched_to(Mode::IpMask);
    assert_eq!(
        next,
        boxes(
            "192.168.1.77/24",
            "192.168.1.0",
            "255.255.255.0",
            Mode::IpMask
        )
    );
}

#[test]
fn going_to_cidr_writes_the_network_and_prefix_of_the_result() {
    let next = boxes("old", "10.1.2.3", "255.255.0.0", Mode::IpMask).switched_to(Mode::Cidr);
    assert_eq!(
        next,
        boxes("10.1.0.0/16", "10.1.2.3", "255.255.0.0", Mode::Cidr)
    );
}

#[test]
fn a_mode_change_with_no_result_keeps_every_box() {
    let bad = boxes("nope", "x", "y", Mode::Cidr);
    assert_eq!(
        bad.switched_to(Mode::IpMask),
        boxes("nope", "x", "y", Mode::IpMask)
    );
    let bad = boxes("nope", "x", "y", Mode::IpMask);
    assert_eq!(
        bad.switched_to(Mode::Cidr),
        boxes("nope", "x", "y", Mode::Cidr)
    );
    let empty = boxes("", "", "", Mode::Cidr);
    assert_eq!(
        empty.switched_to(Mode::IpMask),
        boxes("", "", "", Mode::IpMask)
    );
}

#[test]
fn a_preset_goes_on_the_address_of_the_cidr_or_the_default() {
    let next = boxes("10.0.0.5/8", "", "", Mode::Cidr).with_prefix(16);
    assert_eq!(next.cidr, "10.0.0.5/16");
    let next = boxes("nope", "", "", Mode::Cidr).with_prefix(30);
    assert_eq!(next.cidr, "192.168.1.0/30");
    let next = boxes("", "", "", Mode::Cidr).with_prefix(0);
    assert_eq!(next.cidr, "192.168.1.0/0");
    // The address is kept as typed, leading zeros in the prefix and all.
    let next = boxes("10.0.0.5/008", "", "", Mode::Cidr).with_prefix(24);
    assert_eq!(next.cidr, "10.0.0.5/24");
}

#[test]
fn a_preset_in_ip_and_mask_sets_the_mask_and_fills_a_missing_address() {
    let next = boxes("keep", "10.0.0.9", "255.0.0.0", Mode::IpMask).with_prefix(26);
    assert_eq!(
        next,
        boxes("keep", "10.0.0.9", "255.255.255.192", Mode::IpMask)
    );
    let next = boxes("keep", "", "", Mode::IpMask).with_prefix(24);
    assert_eq!(
        next,
        boxes("keep", "192.168.1.0", "255.255.255.0", Mode::IpMask)
    );
    // An address that is not valid stays, and only the mask is set; spaces are not empty.
    let next = boxes("keep", "bad", "", Mode::IpMask).with_prefix(8);
    assert_eq!(next, boxes("keep", "bad", "255.0.0.0", Mode::IpMask));
    let next = boxes("keep", "  ", "", Mode::IpMask).with_prefix(8);
    assert_eq!(next, boxes("keep", "  ", "255.0.0.0", Mode::IpMask));
}

#[test]
fn thousands_are_grouped_in_threes() {
    for (number, text) in [
        (0, "0"),
        (1, "1"),
        (254, "254"),
        (999, "999"),
        (1_000, "1,000"),
        (65_534, "65,534"),
        (999_999, "999,999"),
        (1_000_000, "1,000,000"),
        (16_777_214, "16,777,214"),
        (4_294_967_294, "4,294,967,294"),
    ] {
        assert_eq!(group_digits(number), text);
    }
}

#[test]
fn binary_is_cut_after_the_prefix_with_its_dots() {
    let binary = "11000000.10101000.00000001.00000000";
    let cut = |prefix| split_binary(binary, prefix);
    assert_eq!(cut(0), (String::new(), binary.to_owned()));
    assert_eq!(cut(32), (binary.to_owned(), String::new()));
    assert_eq!(
        cut(24),
        (
            "11000000.10101000.00000001".to_owned(),
            ".00000000".to_owned()
        )
    );
    assert_eq!(
        cut(20),
        (
            "11000000.10101000.0000".to_owned(),
            "0001.00000000".to_owned()
        )
    );
    assert_eq!(cut(8).0, "11000000");
    assert_eq!(cut(8).1, ".10101000.00000001.00000000");
    assert_eq!(
        cut(1),
        (
            "1".to_owned(),
            "1000000.10101000.00000001.00000000".to_owned()
        )
    );
}

#[test]
fn the_note_counts_the_bits_of_each_kind() {
    assert_eq!(
        bits_note(24),
        " (24 network bits in blue, 8 host bits in yellow)"
    );
    assert_eq!(
        bits_note(0),
        " (0 network bits in blue, 32 host bits in yellow)"
    );
    assert_eq!(
        bits_note(32),
        " (32 network bits in blue, 0 host bits in yellow)"
    );
}
