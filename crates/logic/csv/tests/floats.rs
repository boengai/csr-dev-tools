//! Two floats `main`'s wasm reads wrong (#769, the same two as #754): the digits
//! of `1.0000000000000003` are one ULP off without `serde_json`'s
//! `float_roundtrip`, and `1.7976931348623158e308`, which rounds to `f64::MAX`,
//! is refused. `JSON.parse` reads both. `declares_the_feature` holds the
//! declaration itself, since a workspace test run unifies the features.

use logic_csv::json_to_csv;

#[test]
fn the_double_beside_one_is_read_as_javascript_reads_it() {
    assert_eq!(
        json_to_csv("[{\"a\":1.0000000000000003}]").unwrap(),
        "a\n1.0000000000000002"
    );
}

#[test]
fn a_number_that_rounds_to_the_largest_double_is_read() {
    assert_eq!(
        json_to_csv("[{\"a\":1.7976931348623158e308}]").unwrap(),
        "a\n1.7976931348623157e+308"
    );
}

#[test]
fn a_number_past_the_range_of_a_double_is_refused() {
    for source in ["1e999", "1.7976931348623159e308", "-1e309"] {
        assert!(
            json_to_csv(&format!("[{{\"a\":{source}}}]")).is_err(),
            "{source}"
        );
    }
}

#[test]
fn declares_the_feature() {
    let manifest = include_str!("../Cargo.toml");
    let line = manifest
        .lines()
        .find(|line| line.starts_with("serde_json"))
        .unwrap();
    assert!(line.contains("\"float_roundtrip\""), "{line}");
}
