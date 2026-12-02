//! What `main`'s `UuidGenerator.tsx`, `uuid.spec.ts` and the journeys do with
//! the count. The bytes are not `main`'s to compare: a source that varies
//! stands in for `crypto.getRandomValues`, and the format is what is held.

use std::collections::HashSet;

use dioxus::core::{AttributeValue, Mutation};

use super::options::number;
use super::*;

/// A source of bytes that varies, as the browser's do.
fn varying() -> impl FnMut() -> Result<[u8; 16], platform::Error> {
    let mut state = 0x2545_F491_9E37_79B9_u64;
    move || {
        let mut bytes = [0_u8; 16];
        for byte in &mut bytes {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *byte = state.to_le_bytes()[3];
        }
        Ok(bytes)
    }
}

/// `UUID_V4_REGEX` of `uuid.spec.ts`, as `main`'s `/i` reads it: 8-4-4-4-12
/// hex, a 4 to begin the third group and one of 8, 9, a and b the fourth.
fn is_version_4(uuid: &str) -> bool {
    let bytes = uuid.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            8 | 13 | 18 | 23 => *byte == b'-',
            14 => *byte == b'4',
            19 => matches!(*byte, b'8' | b'9' | b'a' | b'b'),
            _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(byte),
        })
}

fn made(count: f64) -> Vec<String> {
    generate_from(&Uuid { count }, varying()).unwrap()
}

/// `{ count: 1 }`, saved as `main` saves it.
#[test]
fn it_starts_on_one_uuid() {
    let start = Uuid::default();
    assert_eq!(start.count, 1.0);
    assert_eq!(serde_json::to_string(&start).unwrap(), r#"{"count":1.0}"#);
}

/// The journey: a UUID on load, in the form the journey's regex reads.
#[test]
fn it_generates_a_uuid_on_load() {
    let one = made(Uuid::default().count);
    assert_eq!(one.len(), 1);
    assert!(is_version_4(&one[0]), "{}", one[0]);
}

/// `generateUuid` › a valid UUID v4 format, and `generateBulkUuids` › the
/// requested number of UUIDs, each in that format.
#[test]
fn each_uuid_is_version_4_and_variant_1() {
    for count in [1.0, 10.0, 100.0] {
        let uuids = made(count);
        assert!(uuids.iter().all(|uuid| is_version_4(uuid)), "{uuids:?}");
    }
    // Every draw, whatever its bytes: all clear and all set.
    for bytes in [[0x00; 16], [0xff; 16], [0xa5; 16]] {
        let uuid = generate_from(&Uuid::default(), || Ok(bytes)).unwrap();
        assert!(is_version_4(&uuid[0]), "{uuid:?}");
    }
}

/// The bytes the source gives are the UUID's, in order, 16 to each.
#[test]
fn each_uuid_takes_its_own_16_bytes_in_order() {
    let mut next = 0_u8;
    let counting = || {
        next += 1;
        Ok([next; 16])
    };
    let two = Uuid { count: 2.0 };
    assert_eq!(
        generate_from(&two, counting).unwrap(),
        [
            "01010101-0101-4101-8101-010101010101",
            "02020202-0202-4202-8202-020202020202",
        ]
    );
}

/// `generateBulkUuids` › the requested number; 1 at the least; 100 at the most.
#[test]
fn it_makes_the_count_asked_for() {
    for (asked, count) in [(1.0, 1), (10.0, 10), (50.0, 50), (100.0, 100)] {
        assert_eq!(made(asked).len(), count, "count {asked}");
    }
}

/// `generateBulkUuids` › clamp to 1 for 0 and below, to 100 above, and floor a
/// fraction. A number out of range is held to it: a cleared number box is 0.
#[test]
fn a_count_out_of_range_is_held_to_it() {
    for (asked, count) in [
        (0.0, 1),
        (-1.0, 1),
        (150.0, 100),
        (101.0, 100),
        (5.7, 5),
        (0.5, 1),
    ] {
        assert_eq!(made(asked).len(), count, "count {asked}");
    }
}

/// `generateBulkUuids` › all unique UUIDs in bulk.
#[test]
fn the_uuids_differ() {
    let uuids = made(50.0);
    assert_eq!(uuids.iter().collect::<HashSet<_>>().len(), uuids.len());
}

/// Generate rerolls: the journey's second press is not the first.
#[test]
fn another_press_gives_other_uuids() {
    let mut next = varying();
    let options = Uuid::default();
    let first = generate_from(&options, &mut next).unwrap();
    let second = generate_from(&options, &mut next).unwrap();
    assert_ne!(first, second);
}

/// `UuidGenerator.tsx`: a count that is not a number is an error for the status
/// slot, and nothing is drawn for it.
#[test]
fn a_count_that_is_not_a_number_is_an_error_for_the_status_slot() {
    let draws = std::cell::Cell::new(0);
    let counting = || {
        draws.set(draws.get() + 1);
        Ok([0; 16])
    };
    for count in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            generate_from(&Uuid { count }, counting),
            Err("Count must be a number".to_owned()),
            "count {count}"
        );
    }
    assert_eq!(draws.get(), 0);
}

#[test]
fn a_source_that_fails_is_the_generic_error() {
    let refused = || Err(platform::Error::Unsupported);
    assert_eq!(
        generate_from(&Uuid::default(), refused),
        Err("Unable to generate with these options".to_owned())
    );
}

/// The browser's random source is not there on the host.
#[test]
fn the_browsers_random_bytes_are_not_on_the_host() {
    assert_eq!(random_bytes(), Err(platform::Error::Unsupported));
    assert!(generate(&Uuid::default()).is_err());
}

/// `parseNumber`: `Number(text)`, and NaN changes nothing.
#[test]
fn the_number_box_text_is_a_number_or_changes_nothing() {
    let boxes = [
        ("12", Some(12.0)),
        (" 5 ", Some(5.0)),
        ("-3", Some(-3.0)),
        ("2.5", Some(2.5)),
        ("", Some(0.0)),
        ("  ", Some(0.0)),
        ("-", None),
        ("abc", None),
        ("inf", None),
        ("NaN", None),
    ];
    for (text, expected) in boxes {
        assert_eq!(number(text), expected, "{text:?}");
    }
}

/// What the slider drew, as `(attribute, text)` in order.
fn drawn(options: Uuid) -> Vec<(String, String)> {
    let edits = VirtualDom::new_with_props(
        |options: Uuid| {
            let set = use_callback(|_: ui::shells::generator::Edit<Uuid>| {});
            options::draw(&options, set)
        },
        options,
    )
    .rebuild_to_vec()
    .edits;
    let mut drawn = Vec::new();
    for edit in edits {
        if let Mutation::SetAttribute {
            name,
            value: AttributeValue::Text(text),
            ..
        } = edit
        {
            drawn.push((name.to_owned(), text));
        }
    }
    drawn
}

fn attribute<'a>(drawn: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    let named = drawn.iter().filter(|(set, _)| set == name);
    named.map(|(_, text)| text.as_str()).collect()
}

/// The persistence journey reads the spinbutton named "Count": 1 to 100, from
/// what was saved.
#[test]
fn the_slider_has_the_range_and_value_the_journeys_read() {
    let start = drawn(Uuid::default());
    assert_eq!(attribute(&start, "min"), ["1", "1"]);
    assert_eq!(attribute(&start, "max"), ["100", "100"]);
    assert_eq!(attribute(&start, "value"), ["1", "1"]);
    let saved = drawn(Uuid { count: 3.0 });
    assert_eq!(attribute(&saved, "value"), ["3", "3"]);
}
