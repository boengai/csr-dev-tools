//! Numbers keep the text React saved: JavaScript's `Number::toString`, where
//! Rust would write `40.0` or `1e21`.

use persist::{MemoryStore, Saved, Store};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
struct Bag {
    n: f64,
}

/// Each as `JSON.stringify` prints it (Node 24).
const REACT: [&str; 24] = [
    "0",
    "40",
    "-40",
    "100",
    "123.45",
    "-0.5",
    "10.5",
    "0.30000000000000004",
    "100000000000000000000",
    "123456789012345680000",
    "1e+21",
    "-1.5e+21",
    "1e+300",
    "0.000001",
    "0.0000015",
    "1e-7",
    "-2.5e-7",
    "5e-324",
    "1.7976931348623157e+308",
    // serde_json's default float parser reads these three one bit off.
    "9.149831077663794e+181",
    "-4.5352139485702897e-284",
    "2.1325400184508222e-167",
    // Halfway between two shortest texts: JavaScript takes the even digit.
    "-1912031753736215.2",
    "-128298703979123.62",
];

#[test]
fn a_number_a_tool_holds_is_written_as_javascript_writes_it() {
    for react in REACT {
        let stored = format!(r#"{{"n":{react}}}"#);
        let store: MemoryStore = [("k", stored.as_str())].into_iter().collect();
        let (mut saved, bag) = Saved::<Bag>::read(&store, "k");
        // From the value the Tool holds, not from the stored text.
        assert_eq!(saved.reset(&store), Ok(()));
        assert_eq!(saved.write(&store, &bag), Ok(()));
        assert_eq!(store.get("k"), Ok(Some(stored)), "{react}");
    }
}

#[test]
fn a_number_in_a_field_the_tool_does_not_name_is_written_back_unchanged() {
    for react in REACT {
        let stored = format!(r#"{{"n":1,"later":{react}}}"#);
        let store: MemoryStore = [("k", stored.as_str())].into_iter().collect();
        let (mut saved, bag) = Saved::<Bag>::read(&store, "k");
        assert_eq!(saved.write(&store, &bag), Ok(()));
        assert_eq!(store.get("k"), Ok(Some(stored)), "{react}");
    }
}

#[test]
fn negative_zero_and_a_number_that_is_not_finite_are_written_as_javascript_writes_them() {
    for (n, react) in [(-0.0, "0"), (f64::NAN, "null"), (f64::INFINITY, "null")] {
        let store = MemoryStore::default();
        let (mut saved, _) = Saved::<Bag>::read(&store, "k");
        assert_eq!(saved.write(&store, &Bag { n }), Ok(()));
        assert_eq!(store.get("k"), Ok(Some(format!(r#"{{"n":{react}}}"#))));
    }
}
