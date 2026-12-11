use super::*;
use crate::tests::fixtures::{RGB_TAGS as RGB_NAMES, display_profile, icc_profile};

fn with(profile: &[u8], at: usize, value: u8) -> Vec<u8> {
    let mut changed = profile.to_vec();
    changed[at] = value;
    changed
}

#[test]
fn a_display_profile_is_usable_for_its_colour_space() {
    assert!(is_usable(&display_profile("RGB "), 3));
    assert!(is_usable(&display_profile("GRAY"), 1));
}

#[test]
fn a_lookup_table_stands_for_the_tone_curves() {
    assert!(is_usable(&icc_profile("RGB ", "mntr", 224, &["A2B0"]), 3));
    assert!(is_usable(&icc_profile("GRAY", "mntr", 224, &["A2B0"]), 1));
}

#[test]
fn the_classes_a_viewer_converts_with_are_usable() {
    for class in ["mntr", "scnr", "prtr", "spac"] {
        assert!(
            is_usable(&icc_profile("RGB ", class, 224, &RGB_NAMES), 3),
            "{class}"
        );
    }
    for class in ["link", "abst", "nmcl"] {
        assert!(
            !is_usable(&icc_profile("RGB ", class, 224, &RGB_NAMES), 3),
            "{class}"
        );
    }
}

#[test]
fn a_colour_space_that_does_not_match_the_channels_is_refused() {
    let rgb = display_profile("RGB ");
    let grey = display_profile("GRAY");
    assert!(!is_usable(&rgb, 1));
    assert!(!is_usable(&grey, 3));
    assert!(!is_usable(&icc_profile("CMYK", "prtr", 224, &["A2B0"]), 4));
    assert!(!is_usable(&rgb, 0));
    assert!(!is_usable(&rgb, 2));
}

#[test]
fn a_header_that_is_not_one_is_refused() {
    let profile = display_profile("RGB ");
    // A size that is not the length, either way.
    assert!(!is_usable(&profile[..150], 3));
    assert!(!is_usable(&[profile.clone(), vec![0; 4]].concat(), 3));
    // Without the signature, one byte of it at a time.
    for at in 36..40 {
        assert!(!is_usable(&with(&profile, at, 0), 3), "{at}");
    }
    // A version above 4, and the highest that is taken.
    assert!(!is_usable(&with(&profile, 8, 5), 3));
    assert!(is_usable(&with(&profile, 8, 4), 3));
    assert!(is_usable(&with(&profile, 8, 0), 3));
    assert!(!is_usable(&[0; 100], 3));
    assert!(!is_usable(&[], 3));
}

#[test]
fn a_profile_must_be_long_enough_for_its_header_and_tag_count() {
    // 128 bytes with the right size, and no room for a tag count.
    let mut header = display_profile("RGB ");
    header.truncate(128);
    header[..4].copy_from_slice(&128_u32.to_be_bytes());
    assert!(!is_usable(&header, 3));
    let mut with_count = display_profile("RGB ");
    with_count.truncate(132);
    with_count[..4].copy_from_slice(&132_u32.to_be_bytes());
    with_count[128..132].copy_from_slice(&0_u32.to_be_bytes());
    assert!(!is_usable(&with_count, 3), "no tags at all");
}

#[test]
fn the_tags_a_viewer_needs_must_all_be_there() {
    let names = ["rXYZ", "gXYZ", "bXYZ", "rTRC", "gTRC"];
    assert!(!is_usable(&icc_profile("RGB ", "mntr", 224, &names), 3));
    assert!(!is_usable(&icc_profile("GRAY", "mntr", 224, &["rTRC"]), 1));
    // Each of the six, left out in turn.
    for left_out in 0..RGB_NAMES.len() {
        let mut names = RGB_NAMES.to_vec();
        names.remove(left_out);
        assert!(
            !is_usable(&icc_profile("RGB ", "mntr", 224, &names), 3),
            "{left_out}"
        );
    }
}

#[test]
fn a_tag_table_that_reaches_past_the_profile_is_refused() {
    let profile = display_profile("RGB ");
    // A count larger than the profile, and than any profile.
    assert!(!is_usable(&with(&profile, 128, 0xFF), 3));
    assert!(!is_usable(&with(&profile, 131, 200), 3));
    // A tag whose data ends outside: its offset, then its size.
    assert!(!is_usable(&with(&profile, 132 + 4, 0xFF), 3));
    assert!(!is_usable(&with(&profile, 132 + 8, 0xFF), 3));
    // The last byte of the profile is still inside it.
    let mut edge = profile.clone();
    edge[132 + 4..132 + 8].copy_from_slice(&200_u32.to_be_bytes());
    edge[132 + 8..132 + 12].copy_from_slice(&24_u32.to_be_bytes());
    assert!(is_usable(&edge, 3));
    edge[132 + 8..132 + 12].copy_from_slice(&25_u32.to_be_bytes());
    assert!(!is_usable(&edge, 3));
    // A tag count of 1025.
    let mut many = profile;
    many[128..132].copy_from_slice(&1025_u32.to_be_bytes());
    assert!(!is_usable(&many, 3));
}

#[test]
fn a_bomb_of_a_profile_is_refused() {
    let most = 16 * 1024 * 1024;
    assert!(is_usable(&icc_profile("RGB ", "mntr", most, &RGB_NAMES), 3));
    assert!(!is_usable(
        &icc_profile("RGB ", "mntr", most + 1, &RGB_NAMES),
        3
    ));
}

#[test]
fn a_thousand_and_twenty_four_tags_are_the_most() {
    let names: Vec<String> = (0..1024).map(|i| format!("{i:04}")).collect();
    let mut tags: Vec<&str> = names.iter().map(String::as_str).collect();
    tags.extend(RGB_NAMES);
    // The table is then 1030 entries long: over the limit.
    assert!(!is_usable(&icc_profile("RGB ", "mntr", 20_000, &tags), 3));
    let mut at_limit: Vec<&str> = names.iter().take(1018).map(String::as_str).collect();
    at_limit.extend(RGB_NAMES);
    assert!(is_usable(
        &icc_profile("RGB ", "mntr", 20_000, &at_limit),
        3
    ));
}
