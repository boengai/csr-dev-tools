//! The dates and names the rows are made of.

use super::*;
use crate::moment::relative;
use crate::names::format_name;

const DAY: i64 = 86_400_000;

#[test]
fn an_iso_date_is_read_as_date_reads_it() {
    // What `Date.parse` gave for each, in Node.
    let cases = [
        ("1970-01-01T00:00:00.000Z", 0),
        ("2026-02-24T09:45:20.000Z", 1_771_926_320_000),
        ("2000-02-29T23:59:59.999Z", 951_868_799_999),
        ("1969-12-31T23:59:59.999Z", -1),
        ("0001-01-01T00:00:00.000Z", -62_135_596_800_000),
        ("9999-12-31T23:59:59.000Z", 253_402_300_799_000),
        ("1900-03-01T00:00:00.000Z", -2_203_891_200_000),
    ];
    for (text, ms) in cases {
        assert_eq!(parse_iso(text), Some(ms), "{text}");
    }
}

#[test]
fn text_of_another_shape_is_no_moment() {
    for text in [
        "",
        "2026-02-24",
        "2026-02-24T09:45:20Z",
        "2026-13-24T09:45:20.000Z",
        "2026-02-00T09:45:20.000Z",
        "2026-02-24 09:45:20.000Z",
        "2026-02-24T09:45:20.000+",
        "+002026-02-24T09:45:20.000Z",
        "2026-02-24T09:45:2x.000Z",
        "2026-02-24T09:45:20,000Z",
        "２０２６-02-24T09:45:20.000Z",
    ] {
        assert_eq!(parse_iso(text), None, "{text:?}");
    }
}

#[test]
fn a_distance_is_the_days_as_math_round_gives_them() {
    let now = 1_000_000_000_000;
    let cases = [
        (0, "today"),
        (DAY / 2 - 1, "today"),
        (DAY / 2, "in 1 day"),
        (DAY, "in 1 day"),
        (3 * DAY / 2 - 1, "in 1 day"),
        (3 * DAY / 2, "in 2 days"),
        (-1, "today"),
        (-(DAY / 2), "today"),
        (-(DAY / 2) - 1, "1 day ago"),
        (-DAY, "1 day ago"),
        (-(3 * DAY / 2), "1 day ago"),
        (-(3 * DAY / 2) - 1, "2 days ago"),
        (400 * DAY, "in 400 days"),
        (-400 * DAY, "400 days ago"),
        (3_000_000 * DAY, "in 3000000 days"),
    ];
    for (offset, words) in cases {
        assert_eq!(relative(now + offset, now), words, "{offset}");
    }
}

#[test]
fn a_name_is_its_parts_trimmed_and_joined() {
    let cases = [
        ("CN=a,O=b", "CN=a, O=b"),
        ("CN=a ,  O=b", "CN=a, O=b"),
        (r"CN=Acme\, Inc.,O=Acme", r"CN=Acme\, Inc., O=Acme"),
        (r"CN=a\\,O=b", r"CN=a\\, O=b"),
        (r"CN=a\", r"CN=a\"),
        (",,CN=a,,", "CN=a"),
        ("", ""),
        (" ,\u{a0}, ", ""),
        (
            "CN=\u{1f600}\\\u{1f600},O=b",
            "CN=\u{1f600}\\\u{1f600}, O=b",
        ),
    ];
    for (name, expected) in cases {
        assert_eq!(format_name(name), expected, "{name:?}");
    }
}

/// The four cases of `main`'s `getValidityStatus` spec, in the words the row says.
#[test]
fn the_validity_is_told_as_main_s_status_spec_has_it() {
    let at = |text: &str| parse_iso(text).unwrap();
    let now = at("2026-06-15T00:00:00.000Z");
    let words = |from: &str, to: &str| crate::rows::validity(at(from), at(to), now);
    assert_eq!(
        words("2024-01-01T00:00:00.000Z", "2028-01-01T00:00:00.000Z"),
        "Valid — expires in 565 days"
    );
    assert_eq!(
        words("2020-01-01T00:00:00.000Z", "2021-01-01T00:00:00.000Z"),
        "Expired — expired 1991 days ago"
    );
    assert_eq!(
        words("2030-01-01T00:00:00.000Z", "2031-01-01T00:00:00.000Z"),
        "Not yet valid — starts in 1296 days"
    );
    assert_eq!(
        words("2030-01-01T00:00:00.000Z", "2025-01-01T00:00:00.000Z"),
        "Malformed dates — notBefore is after notAfter"
    );
}
