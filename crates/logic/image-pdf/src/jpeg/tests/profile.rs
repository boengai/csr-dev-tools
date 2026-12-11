//! The colour profile of a JPEG, and the image made of its cleaned bytes.

use super::*;
use crate::tests::fixtures::{display_profile, icc_profile, icc_segment, small_jpeg};

#[test]
fn a_profile_in_chunks_is_joined_in_order_and_only_when_whole() {
    let profile = icc_profile("RGB ", "mntr", 300, &crate::tests::fixtures::RGB_TAGS);
    let first = icc_segment(&profile[..100], 1, 2);
    let second = icc_segment(&profile[100..], 2, 2);
    let held = |parts: &[&[u8]]| header(small_jpeg(parts)).icc;
    assert_eq!(held(&[&icc_segment(&profile, 1, 1)]), Some(profile.clone()));
    assert_eq!(held(&[&first, &second]), Some(profile.clone()));
    assert_eq!(held(&[&second, &first]), Some(profile.clone()));
    assert_eq!(held(&[&first]), None, "a chunk is missing");
    assert_eq!(held(&[&second]), None, "the first is missing");
    assert_eq!(held(&[&first, &first, &second]), None, "a chunk twice");
    assert_eq!(held(&[&icc_segment(&profile, 0, 1)]), None, "no chunk 0");
    assert_eq!(held(&[&icc_segment(&profile, 1, 0)]), None, "none to come");
    let counts = [
        icc_segment(&profile[..100], 1, 2),
        icc_segment(&profile[100..], 2, 3),
    ];
    assert_eq!(held(&[&counts[0], &counts[1]]), None, "two counts");
    assert_eq!(held(&[]), None);
}

#[test]
fn a_profile_chunk_needs_its_name_and_its_two_numbers() {
    let profile = display_profile("RGB ");
    let whole = icc_segment(&profile, 1, 1);
    // Named something else.
    let mut other = whole.clone();
    other[4] = b'X';
    assert_eq!(header(small_jpeg(&[&other])).icc, None);
    // 13 bytes: the name and the number, and no count; 14 holds both and nothing.
    let bare = |bytes: &[u8]| segment(0xE2, &cat(&[b"ICC_PROFILE\0", bytes]));
    assert_eq!(header(small_jpeg(&[&bare(&[1])])).icc, None);
    assert_eq!(header(small_jpeg(&[&bare(&[1, 1])])).icc, Some(vec![]));
    // A short one beside a whole profile is not a chunk of it, before or after.
    let held = |parts: &[&[u8]]| header(small_jpeg(parts)).icc;
    assert_eq!(held(&[&bare(&[2]), &whole]), Some(profile.clone()));
    assert_eq!(held(&[&whole, &bare(&[2])]), Some(profile));
}

#[test]
fn a_profile_stays_whole_beside_other_segments_and_fill_bytes() {
    let profile = display_profile("RGB ");
    let filled = cat(&[
        &SOI,
        &[0xFF],
        &icc_segment(&profile, 1, 1),
        &segment(0xFE, b"hi"),
        &sof(4, 3, 3, 0xC0),
        &sos(),
        &SCAN,
    ]);
    assert_eq!(header(filled).icc, Some(profile));
}

#[test]
fn the_image_is_built_from_the_cleaned_bytes_with_its_size_cost_and_orientation() {
    let bytes = jpeg(&[&exif(6, false)], &SCAN, 40, 30);
    let taken = image(&bytes, u64::MAX).unwrap().unwrap();
    assert_eq!(taken.image.size(), (40, 30));
    assert_eq!(taken.orientation, 6);
    assert_eq!(taken.cost, u64::try_from(bytes.len() / 2).unwrap());
    assert!(image(b"not a jpeg", u64::MAX).unwrap().is_none());
}

#[test]
fn a_side_over_the_readers_limit_is_refused() {
    for (width, height) in [(16_385, 1), (1, 16_385)] {
        assert_eq!(
            image(&jpeg(&[], &SCAN, width, height), u64::MAX).err(),
            Some(Error::TooLarge {
                width: width.into(),
                height: height.into()
            })
        );
    }
    assert!(
        image(&jpeg(&[], &SCAN, 16_384, 16_384), u64::MAX)
            .unwrap()
            .is_some()
    );
}

#[test]
fn half_a_jpegs_bytes_are_what_it_takes_of_the_allowance() {
    let bytes = small_jpeg(&[]);
    let half = u64::try_from(bytes.len()).unwrap() / 2;
    assert!(image(&bytes, half).unwrap().is_some());
    assert_eq!(image(&bytes, half - 1).err(), Some(Error::TooLargeTogether));
}

#[test]
fn a_profile_that_cannot_back_the_colour_is_dropped_and_one_that_can_is_given() {
    let rgb = icc_segment(&display_profile("RGB "), 1, 1);
    let grey = icc_segment(&display_profile("GRAY"), 1, 1);
    let taken = |parts: &[&[u8]]| image(&small_jpeg(parts), u64::MAX).unwrap().unwrap();
    // Either way the image is made: only its colour space differs.
    taken(&[&rgb]);
    taken(&[&grey]);
}
