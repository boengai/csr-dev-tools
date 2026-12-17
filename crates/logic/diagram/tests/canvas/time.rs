use logic_diagram::{iso_time, parse_iso, relative_time};

const KNOWN: [(i64, &str); 7] = [
    (0, "1970-01-01T00:00:00.000Z"),
    (-1, "1969-12-31T23:59:59.999Z"),
    (951_782_400_000, "2000-02-29T00:00:00.000Z"),
    (1_700_000_000_123, "2023-11-14T22:13:20.123Z"),
    (1_735_689_599_999, "2024-12-31T23:59:59.999Z"),
    (4_107_542_399_000, "2100-02-28T23:59:59.000Z"),
    (4_107_542_400_000, "2100-03-01T00:00:00.000Z"),
];

#[test]
fn a_time_is_written_and_read_as_to_iso_string_writes_it() {
    for (ms, text) in KNOWN {
        assert_eq!(iso_time(ms), text);
        assert_eq!(parse_iso(text), Some(ms), "{text}");
    }
}

#[test]
fn every_day_of_eight_centuries_reads_back() {
    let mut last = String::new();
    for day in -146_097_i64..146_097 {
        let ms = day * 86_400_000 + 45_296_789;
        let text = iso_time(ms);
        assert_eq!(parse_iso(&text), Some(ms), "{text}");
        assert!(text > last, "{text} after {last}");
        last = text;
    }
}

#[test]
fn a_time_in_any_other_form_is_not_read() {
    for text in [
        "",
        "2023-11-14T22:13:20Z",
        "2023/11-14T22:13:20.123Z",
        "2023-11/14T22:13:20.123Z",
        "2023-11-14 22:13:20.123Z",
        "2023-11-14T22.13:20.123Z",
        "2023-11-14T22:13.20.123Z",
        "2023-11-14T22:13:20:123Z",
        "2023-11-14T22:13:20.123+",
        "2023-11-14T22:13:20.123ZZ",
        "+023-11-14T22:13:20.123Z",
        "2023-00-14T22:13:20.123Z",
        "2023-13-14T22:13:20.123Z",
        "2023-11-00T22:13:20.123Z",
        "2023-11-32T22:13:20.123Z",
        "2023-11-14T24:13:20.123Z",
        "2023-11-14T22:60:20.123Z",
        "2023-11-14T22:13:60.123Z",
        "2023-11-14T22:13:20.12éZ",
    ] {
        assert_eq!(parse_iso(text), None, "{text}");
    }
}

#[test]
fn a_saved_time_is_said_as_how_long_ago() {
    let now = 1_700_000_000_000;
    let minute = 60_000;
    let hour = 60 * minute;
    for (before, said) in [
        (-hour, "just now"),
        (0, "just now"),
        (minute - 1, "just now"),
        (minute, "1 min ago"),
        (hour - 1, "59 min ago"),
        (hour, "1h ago"),
        (24 * hour - 1, "23h ago"),
        (24 * hour, "1d ago"),
        (49 * hour, "2d ago"),
    ] {
        assert_eq!(
            relative_time(&iso_time(now - before), now),
            said,
            "{before}"
        );
    }
    assert_eq!(relative_time("yesterday", now), "NaNd ago");
}
