//! What each thing the visitor does leaves in the boxes.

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
fn typing_in_a_box_changes_that_box_alone() {
    let start = boxes("192.168.1.0/24", "a", "b", Mode::IpMask);
    assert_eq!(
        Edit::Cidr("x".to_owned()).apply(&start),
        boxes("x", "a", "b", Mode::IpMask)
    );
    assert_eq!(
        Edit::Ip("x".to_owned()).apply(&start),
        boxes("192.168.1.0/24", "x", "b", Mode::IpMask)
    );
    assert_eq!(
        Edit::Mask("x".to_owned()).apply(&start),
        boxes("192.168.1.0/24", "a", "x", Mode::IpMask)
    );
}

#[test]
fn picking_the_other_tab_fills_its_boxes_from_the_result() {
    let to_ip = Edit::Mode(Mode::IpMask).apply(&Input::default());
    assert_eq!(
        to_ip,
        boxes(
            "192.168.1.0/24",
            "192.168.1.0",
            "255.255.255.0",
            Mode::IpMask
        )
    );
    let back = Edit::Mode(Mode::Cidr).apply(&Edit::Mask("255.255.0.0".to_owned()).apply(&to_ip));
    assert_eq!(
        back,
        boxes("192.168.0.0/16", "192.168.1.0", "255.255.0.0", Mode::Cidr)
    );
}

#[test]
fn a_preset_changes_the_prefix_of_the_mode_showing() {
    let cidr = Edit::Preset(26).apply(&Input::default());
    assert_eq!(cidr.cidr, "192.168.1.0/26");
    let ip_mask = Edit::Preset(26).apply(&boxes("", "10.0.0.7", "", Mode::IpMask));
    assert_eq!(ip_mask.mask, "255.255.255.192");
    assert_eq!(ip_mask.ip, "10.0.0.7");
}

#[test]
fn the_presets_are_main_s_eleven_in_order() {
    assert_eq!(PRESETS, [8, 16, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
}

/// `IpSubnetCalculator.dom.spec.tsx`: the old debounce is gone on `main`, so
/// the mode change reads what was just typed. Nothing waits here either.
#[test]
fn switching_to_ip_and_mask_right_after_editing_the_cidr_uses_the_edited_value() {
    let edited = Edit::Cidr("10.0.0.0/8".to_owned()).apply(&Input::default());
    let switched = Edit::Mode(Mode::IpMask).apply(&edited);
    assert_eq!(switched.ip, "10.0.0.0");
    assert_eq!(switched.mask, "255.0.0.0");
}
