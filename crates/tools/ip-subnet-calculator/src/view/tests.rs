//! What `main`'s `IpSubnetCalculator.tsx` draws that the boxes decide.

use super::*;
use results::{badge, rows};

mod page;

use page::render;

fn boxes(cidr: &str, ip: &str, mask: &str, mode: Mode) -> Input {
    Input {
        cidr: cidr.to_owned(),
        ip: ip.to_owned(),
        mask: mask.to_owned(),
        mode,
    }
}

fn cidr(text: &str) -> Input {
    boxes(text, "", "", Mode::Cidr)
}

#[test]
fn the_page_starts_on_the_default_cidr_with_its_results() {
    let page = render(Input::default());
    assert_eq!(page.attrs("name"), ["cidr-input"]);
    assert_eq!(page.attrs("value"), ["192.168.1.0/24"]);
    for text in [
        "192.168.1.0",
        "192.168.1.255",
        "255.255.255.0",
        "0.0.0.255",
        "192.168.1.1",
        "192.168.1.254",
        "254",
        "192.168.1.0/24",
    ] {
        assert!(page.count(text) >= 1, "{text}");
    }
}

/// `IpSubnetCalculator.dom.spec.tsx`: a typed CIDR shows its results at once.
#[test]
fn shows_results_for_the_typed_cidr() {
    let page = render(cidr("10.1.2.3/30"));
    assert_eq!(page.count("10.1.2.3"), 1);
    assert_eq!(page.count("10.1.2.0/30"), 1);
}

#[test]
fn the_tabs_are_cidr_notation_and_ip_plus_mask_with_the_mode_showing_selected() {
    let page = render(Input::default());
    assert_eq!(page.attrs("aria-selected"), ["true", "false"]);
    // The tab and the box in its panel have the same text.
    assert_eq!(page.count("CIDR Notation"), 3);
    assert_eq!(page.count("IP + Mask"), 1);
    let page = render(boxes("", "10.0.0.1", "255.0.0.0", Mode::IpMask));
    assert_eq!(page.attrs("aria-selected"), ["false", "true"]);
}

#[test]
fn only_the_mode_showing_has_its_boxes() {
    let ip_mask = render(boxes("x", "10.0.0.1", "255.0.0.0", Mode::IpMask));
    // A render creates the boxes of a panel last first.
    let mut names = ip_mask.attrs("name");
    names.sort_unstable();
    assert_eq!(names, ["ip-input", "mask-input"]);
    let mut values = ip_mask.attrs("value");
    values.sort_unstable();
    assert_eq!(values, ["10.0.0.1", "255.0.0.0"]);
    let mut holders = ip_mask.attrs("placeholder");
    holders.sort_unstable();
    assert_eq!(holders, ["192.168.1.0", "255.255.255.0"]);
    assert_eq!(ip_mask.count("IP Address"), 1);
    assert_eq!(ip_mask.count("Subnet Mask"), 2);
    let page = render(Input::default());
    assert_eq!(page.attrs("placeholder"), ["192.168.1.0/24"]);
}

#[test]
fn the_eleven_presets_are_buttons_named_for_their_prefix() {
    let page = render(Input::default());
    let names: Vec<String> = PRESETS
        .iter()
        .map(|prefix| format!("Set prefix length to {prefix}"))
        .collect();
    for (prefix, name) in PRESETS.iter().zip(&names) {
        assert!(page.attrs("aria-label").contains(&name.as_str()), "{name}");
        assert_eq!(page.count(&format!("/{prefix}")), 1);
    }
}

#[test]
fn the_preset_the_result_has_is_pressed_and_no_other() {
    let pressed = |input: Input| -> Vec<u8> {
        let page = render(input);
        let states = page.attrs("data-state");
        PRESETS
            .iter()
            .zip(states)
            .filter(|(_, state)| *state == "active")
            .map(|(prefix, _)| *prefix)
            .collect()
    };
    assert_eq!(pressed(Input::default()), [24]);
    assert_eq!(pressed(cidr("10.0.0.0/8")), [8]);
    assert_eq!(pressed(cidr("10.0.0.0/31")), [31]);
    // A prefix that is no preset, an error and nothing typed press none.
    let none: Vec<u8> = Vec::new();
    assert_eq!(pressed(cidr("10.0.0.0/12")), none);
    assert_eq!(pressed(cidr("nope")), none);
    assert_eq!(pressed(cidr("")), none);
}

#[test]
fn nothing_typed_draws_no_results_and_no_error() {
    let page = render(cidr(""));
    assert_eq!(page.count("Network Address"), 0);
    assert_eq!(page.count("Binary Representation"), 0);
    assert_eq!(page.count("Invalid IPv4 address"), 0);
}

#[test]
fn a_bad_box_draws_its_error_and_no_results() {
    let page = render(cidr("192.168.1.0/33"));
    assert_eq!(
        page.count("Invalid CIDR notation — expected format: x.x.x.x/y"),
        1
    );
    assert_eq!(page.count("Network Address"), 0);
    let page = render(boxes("", "x", "255.0.0.0", Mode::IpMask));
    assert_eq!(page.count("Invalid IPv4 address"), 1);
    let page = render(boxes("", "10.0.0.1", "255.0.255.0", Mode::IpMask));
    assert_eq!(
        page.count("Invalid subnet mask — mask must be contiguous"),
        1
    );
}

#[test]
fn the_grid_has_eight_values_in_mains_order_with_a_copy_button_each() {
    let page = render(cidr("10.0.0.0/8"));
    for label in [
        "Network Address",
        "Broadcast Address",
        "Subnet Mask",
        "Wildcard Mask",
        "First Usable Host",
        "Last Usable Host",
        "Total Hosts",
        "CIDR Notation",
    ] {
        assert!(page.count(label) >= 1, "{label}");
        let copy = format!("Copy {label} to clipboard");
        assert!(page.attrs("aria-label").contains(&copy.as_str()), "{copy}");
    }
    assert_eq!(page.count("16,777,214"), 1);
    assert_eq!(page.count("10.255.255.255"), 1);
}

#[test]
fn the_rows_are_the_result_in_order() {
    let result = Input::default().compute();
    let result = result.result().expect("a result");
    let (labels, values): (Vec<_>, Vec<_>) = rows(result).into_iter().unzip();
    assert_eq!(
        labels,
        [
            "Network Address",
            "Broadcast Address",
            "Subnet Mask",
            "Wildcard Mask",
            "First Usable Host",
            "Last Usable Host",
            "Total Hosts",
            "CIDR Notation",
        ]
    );
    assert_eq!(
        values,
        [
            "192.168.1.0",
            "192.168.1.255",
            "255.255.255.0",
            "0.0.0.255",
            "192.168.1.1",
            "192.168.1.254",
            "254",
            "192.168.1.0/24",
        ]
    );
}

#[test]
fn a_32_and_a_31_say_what_they_are_beside_the_host_count() {
    let single = render(cidr("10.0.0.1/32"));
    assert_eq!(single.count("Single Host"), 1);
    assert_eq!(single.count("Point-to-Point Link (RFC 3021)"), 0);
    let link = render(cidr("10.0.0.0/31"));
    assert_eq!(link.count("Point-to-Point Link (RFC 3021)"), 1);
    assert_eq!(link.count("Single Host"), 0);
    let other = render(cidr("10.0.0.0/30"));
    assert_eq!(
        other.count("Single Host") + other.count("Point-to-Point Link (RFC 3021)"),
        0
    );
    assert_eq!(badge(32), Some("Single Host"));
    assert_eq!(badge(31), Some("Point-to-Point Link (RFC 3021)"));
    assert_eq!(badge(30), None);
    assert_eq!(badge(0), None);
}

#[test]
fn the_binary_rows_are_cut_after_the_prefix_and_have_a_note() {
    let page = render(Input::default());
    // The address row, then the mask row: 24 network bits and 8 host bits each.
    assert_eq!(page.count("11000000.10101000.00000001"), 1);
    assert_eq!(page.count("11111111.11111111.11111111"), 1);
    assert_eq!(page.count(".00000000"), 2);
    assert_eq!(
        page.count(" (24 network bits in blue, 8 host bits in yellow)"),
        2
    );
}

#[test]
fn a_prefix_of_zero_is_all_host_bits_and_one_of_32_is_all_network_bits() {
    let zero = render(cidr("0.0.0.0/0"));
    // Both rows are the whole of 32 zero bits, as the host part.
    assert_eq!(zero.count("00000000.00000000.00000000.00000000"), 2);
    assert_eq!(
        zero.count(" (0 network bits in blue, 32 host bits in yellow)"),
        2
    );
    let full = render(cidr("1.2.3.4/32"));
    assert_eq!(full.count("00000001.00000010.00000011.00000100"), 1);
    assert_eq!(full.count("11111111.11111111.11111111.11111111"), 1);
    assert_eq!(
        full.count(" (32 network bits in blue, 0 host bits in yellow)"),
        2
    );
    assert!(full.texts.iter().all(|text| !text.starts_with('.')));
}

#[test]
fn typed_markup_is_shown_as_text() {
    let page = render(cidr("<b>x</b>/24"));
    assert_eq!(page.attrs("value"), ["<b>x</b>/24"]);
    assert_eq!(page.count("<b>x</b>/24"), 0);
}
