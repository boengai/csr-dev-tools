//! The restore rule on its own: React's `restore-json.spec.ts` case by case,
//! then what a typed part adds to it (ADR-0032 decision 4).

use persist::{MemoryStore, Saved};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

fn restore<T: Serialize + DeserializeOwned + Default>(stored: &str) -> Value {
    let store: MemoryStore = [("k", stored)].into_iter().collect();
    let (_, value) = Saved::<T>::read(&store, "k");
    serde_json::to_value(value).unwrap_or_default()
}

/// A bag whose fields take any kind, so only React's rule judges them.
macro_rules! untyped {
    ($name:ident { $($field:ident: $default:tt),+ }) => {
        #[derive(Serialize, Deserialize)]
        struct $name { $($field: Value),+ }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: json!($default)),+ }
            }
        }
    };
}

untyped!(Formatter {
    indent: 2,
    mode: "beautify",
    source: ""
});
untyped!(Nested { hour: {"mode": "every"} });
untyped!(Lists { zones: ["Europe/London"], rows: [{"id": "", "n": 0}], none: [], holes: [null] });

fn formatter() -> Value {
    json!({ "indent": 2, "mode": "beautify", "source": "" })
}

#[test]
fn what_is_not_a_bag_gives_the_default_bag() {
    for stored in ["null", "42", r#""str""#, "true", "[]", "[7]"] {
        assert_eq!(restore::<Formatter>(stored), formatter(), "{stored}");
    }
}

#[test]
fn what_is_not_text_gives_the_default_text() {
    for stored in ["null", "42", "{}", "[]", "true"] {
        assert_eq!(restore::<String>(stored), json!(""), "{stored}");
    }
}

#[test]
fn every_good_field_stays_beside_a_bad_or_missing_one() {
    assert_eq!(
        restore::<Formatter>(r#"{"indent":4,"source":7}"#),
        json!({ "indent": 4, "mode": "beautify", "source": "" })
    );
}

#[test]
fn a_number_takes_text_and_no_other_kind() {
    assert_eq!(restore::<Formatter>(r#"{"indent":"tab"}"#)["indent"], "tab");
    for indent in ["false", "null", "{}", "[]"] {
        let stored = format!(r#"{{"indent":{indent}}}"#);
        assert_eq!(restore::<Formatter>(&stored)["indent"], 2, "{indent}");
    }
    // The other way round is not taken.
    assert_eq!(restore::<Formatter>(r#"{"mode":7}"#)["mode"], "beautify");
}

#[test]
fn fields_the_default_does_not_name_stay_at_every_depth() {
    let stored = r#"{"hour":{"interval":2,"mode":"interval"},"later":1}"#;
    let (store, written) = (
        MemoryStore::default(),
        json!({"hour":{"interval":2,"mode":"interval"},"later":1}),
    );
    let seeded: MemoryStore = [("k", stored)].into_iter().collect();
    let (mut saved, value) = Saved::<Nested>::read(&seeded, "k");
    assert_eq!(saved.write(&store, &value), Ok(()));
    assert_eq!(store.snapshot().get("k"), Some(&written.to_string()));
}

#[test]
fn a_list_drops_only_the_items_unlike_the_defaults_first() {
    let stored = r#"{"zones":["UTC",7,null,"Asia/Tokyo"],"rows":[{"id":"a"},7,{}],
        "none":["UTC",7,{}],"holes":["UTC",null]}"#;
    assert_eq!(
        restore::<Lists>(stored),
        json!({
            "zones": ["UTC", "Asia/Tokyo"],
            "rows": [{ "id": "a", "n": 0 }, { "id": "", "n": 0 }],
            // An empty default list, or one that starts with null, is a list of text.
            "none": ["UTC"],
            "holes": ["UTC"],
        })
    );
    assert_eq!(restore::<Lists>(r#"{"zones":[]}"#)["zones"], json!([]));
}

#[derive(Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Side {
    #[default]
    Left,
    Right,
}

#[derive(Serialize, Deserialize)]
struct Typed {
    sides: Vec<Side>,
    #[serde(skip_serializing_if = "Option::is_none")]
    counts: Option<Vec<u8>>,
    rows: Vec<Row>,
    one: OneSided,
}

#[derive(Serialize, Deserialize)]
struct Row {
    side: Side,
    n: u8,
}

/// Two parts that are each fine alone, and only together must agree.
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "Pair", into = "Pair")]
struct OneSided(Pair);

#[derive(Clone, Serialize, Deserialize)]
struct Pair {
    a: u8,
    b: u8,
}

impl TryFrom<Pair> for OneSided {
    type Error = &'static str;
    fn try_from(pair: Pair) -> Result<Self, Self::Error> {
        let one = pair.a == 0 || pair.b == 0;
        one.then_some(Self(pair)).ok_or("both sides")
    }
}

impl From<OneSided> for Pair {
    fn from(one: OneSided) -> Self {
        one.0
    }
}

impl Default for Typed {
    fn default() -> Self {
        let row = Row {
            side: Side::Left,
            n: 0,
        };
        let one = OneSided(Pair { a: 0, b: 0 });
        Self {
            sides: vec![Side::Left],
            counts: None,
            rows: vec![row],
            one,
        }
    }
}

#[test]
fn a_list_drops_the_items_its_type_does_not_take() {
    let restored = restore::<Typed>(
        r#"{"sides":["right","up","left"],"counts":[1,"2",300,4],
            "rows":[{"side":"up","n":1},{"side":"right","n":-1}]}"#,
    );
    assert_eq!(restored["sides"], json!(["right", "left"]));
    assert_eq!(restored["counts"], json!([1, 4]));
    // A bad part of an item takes the default item's part.
    assert_eq!(
        restored["rows"],
        json!([{"side":"left","n":1},{"side":"right","n":0}])
    );
}

/// Lists whose type sets their length. Each default differs by position.
#[derive(Serialize, Deserialize)]
struct Exact {
    counts: [u8; 3],
    sides: (Side, Side),
    rows: [Row; 2],
    list: Vec<Side>,
}

impl Default for Exact {
    fn default() -> Self {
        let row = |side, n| Row { side, n };
        Self {
            counts: [7, 8, 9],
            sides: (Side::Left, Side::Right),
            rows: [row(Side::Left, 5), row(Side::Right, 6)],
            list: vec![Side::Left, Side::Left],
        }
    }
}

#[test]
fn a_bad_item_of_a_set_length_takes_the_default_in_its_place_and_the_others_stay() {
    let restored = restore::<Exact>(
        r#"{"counts":[1,300,3],"sides":["up","left"],
            "rows":[{"side":"right","n":1},{"side":"up","n":2}],"list":["up","right"]}"#,
    );
    assert_eq!(restored["counts"], json!([1, 8, 3]));
    assert_eq!(restored["sides"], json!(["left", "left"]));
    // A bad part of an item takes the part of the default item in its place.
    assert_eq!(
        restored["rows"],
        json!([{"side":"right","n":1},{"side":"right","n":2}])
    );
    // A list of any length still drops it, at the default's length too.
    assert_eq!(restored["list"], json!(["right"]));
}

/// React shortens such a list, or leaves it longer or shorter than its default.
/// The type holds neither, so the default stands in.
#[test]
fn a_list_of_another_length_than_its_type_sets_takes_its_default() {
    for counts in ["[1,2]", "[1,2,3,4]", "[1,false,3]", "[1,300]"] {
        let stored = format!(r#"{{"counts":{counts},"sides":["right","left"]}}"#);
        let restored = restore::<Exact>(&stored);
        assert_eq!(restored["counts"], json!([7, 8, 9]), "{counts}");
        assert_eq!(restored["sides"], json!(["right", "left"]), "{counts}");
    }
}

#[test]
fn a_part_no_repair_saves_takes_its_default_and_its_neighbours_stay() {
    let restored = restore::<Typed>(r#"{"sides":["right"],"one":{"a":2,"b":0,"c":1}}"#);
    assert_eq!(restored["one"], json!({"a":2,"b":0}));
    // Each side is fine beside the other's default, and the two together are not.
    let restored = restore::<Typed>(r#"{"sides":["right"],"one":{"a":1,"b":1}}"#);
    assert_eq!(restored["one"], json!({"a":0,"b":0}));
    assert_eq!(restored["sides"], json!(["right"]));
}

#[test]
fn half_an_emoji_becomes_the_replacement_character_and_nothing_else_changes() {
    for (stored, text) in [
        (r#""😀""#, "\u{1f600}"),
        (r#""𐀀􏿿""#, "\u{10000}\u{10ffff}"),
        (r#""a\ud83d""#, "a\u{fffd}"),
        (r#""\ude00b""#, "\u{fffd}b"),
        (r#""\ud800""#, "\u{fffd}"),
        (r#""\udbff""#, "\u{fffd}"),
        (r#""\udc00""#, "\u{fffd}"),
        (r#""\udfff""#, "\u{fffd}"),
        (r#""퟿""#, "\u{d7ff}\u{e000}"),
        (r#""\ud83d😀""#, "\u{fffd}\u{1f600}"),
        (r#""\ud800A""#, "\u{fffd}A"),
        (r#""A\udc00""#, "A\u{fffd}"),
        (
            r#""\u0001\ud800\n\ud800x\udc00""#,
            "\u{1}\u{fffd}\n\u{fffd}x\u{fffd}",
        ),
        // An escaped backslash is not the start of an escape.
        (r#""\\ud83d""#, r"\ud83d"),
        (r#""\\\ud83d""#, "\\\u{fffd}"),
    ] {
        assert_eq!(restore::<String>(stored), json!(text), "{stored}");
    }
}

#[test]
fn the_surrogate_pass_makes_no_unreadable_text_readable() {
    for stored in [
        r#""\ud8""#,
        r#""\u+d80""#,
        r#""\ud800\u""#,
        r#""a\""#,
        "\"\\",
        r#""\é""#,
    ] {
        assert_eq!(restore::<String>(stored), json!(""), "{stored}");
    }
}
