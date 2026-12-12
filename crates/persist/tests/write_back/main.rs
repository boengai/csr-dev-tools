//! What a write after an edit leaves in storage: React's key order, and the
//! fields the type does not name (ADR-0032 decision 1).

use persist::{MemoryStore, ReadFailed, Saved, Store, WriteFailed};
use serde::ser::Error;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Serialize, Deserialize)]
struct Bag {
    source: String,
    width: f64,
    hour: Hour,
}

impl Default for Bag {
    fn default() -> Self {
        let hour = Hour {
            mode: "every".into(),
            interval: None,
            from: None,
        };
        Self {
            source: String::new(),
            width: 40.0,
            hour,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Hour {
    mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    interval: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<u8>,
}

fn opened(raw: &str) -> (MemoryStore, Saved<Bag>, Bag) {
    let store: MemoryStore = [("k", raw)].into_iter().collect();
    let (saved, bag) = Saved::read(&store, "k");
    (store, saved, bag)
}

fn text(store: &MemoryStore) -> String {
    store.snapshot().remove("k").unwrap_or_default()
}

#[test]
fn a_first_write_is_in_the_order_the_type_declares() {
    let store = MemoryStore::default();
    let (mut saved, mut bag) = Saved::<Bag>::read(&store, "k");
    assert_eq!(store.get("k"), Ok(None));
    bag.source = "a".into();
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"source":"a","width":40,"hour":{"mode":"every"}}"#
    );
}

#[test]
fn an_edit_keeps_the_stored_order_and_the_fields_the_type_does_not_name() {
    let (store, mut saved, mut bag) =
        opened(r#"{"later":{"b":1,"a":2.5},"hour":{"mode":"every","x":1},"width":7,"source":"a"}"#);
    bag.source = "b".into();
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"later":{"b":1,"a":2.5},"hour":{"mode":"every","x":1},"width":7,"source":"b"}"#
    );
}

#[test]
fn an_optional_field_comes_and_goes_with_the_value() {
    let (store, mut saved, mut bag) =
        opened(r#"{"source":"","width":40,"hour":{"mode":"interval","interval":2,"x":1}}"#);
    bag.hour = Hour {
        mode: "range".into(),
        interval: None,
        from: Some(0),
    };
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"source":"","width":40,"hour":{"mode":"range","x":1,"from":0}}"#
    );

    // A second write goes by what the first one left, not by what was read.
    bag.hour.from = None;
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"source":"","width":40,"hour":{"mode":"range","x":1}}"#
    );
}

#[test]
fn a_bad_optional_field_is_dropped_and_its_neighbours_stay() {
    let (store, mut saved, bag) = opened(
        r#"{"source":"a","width":9,"hour":{"mode":"interval","interval":"x","from":3,"y":1}}"#,
    );
    assert_eq!(
        (bag.hour.interval, bag.hour.from, bag.width),
        (None, Some(3), 9.0)
    );
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"source":"a","width":9,"hour":{"mode":"interval","from":3,"y":1}}"#
    );
}

/// Storage that is full.
struct Full;

impl Store for Full {
    fn get(&self, _: &str) -> Result<Option<String>, ReadFailed> {
        Ok(None)
    }
    fn set(&self, _: &str, _: &str) -> Result<(), WriteFailed> {
        Err(WriteFailed)
    }
    fn remove(&self, _: &str) -> Result<(), WriteFailed> {
        Err(WriteFailed)
    }
}

#[test]
fn a_failed_write_is_reported_and_the_next_one_carries_the_value() {
    let (store, mut saved, mut bag) = opened(r#"{"source":"a","gone":1}"#);
    bag.source = "b".into();
    assert_eq!(saved.write(&Full, &bag), Err(WriteFailed));
    bag.width = 1.0;
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"source":"b","gone":1,"width":1,"hour":{"mode":"every"}}"#
    );
}

#[test]
fn a_reset_writes_the_default_alone() {
    let (store, mut saved, _) = opened(r#"{"later":1,"source":"a","width":7}"#);
    saved.reset(&store).unwrap();
    let (_, bag) = Saved::<Bag>::read(&store, "k");
    assert_eq!((bag.source.as_str(), bag.width), ("", 40.0));
    assert_eq!(
        text(&store),
        r#"{"source":"","width":40,"hour":{"mode":"every"}}"#
    );
}

#[test]
fn a_zustand_store_writes_its_envelope_and_keeps_its_state_alone() {
    // The version may be absent, and only `state` and `version` are written.
    let raw = r#"{"other":1,"state":{"later":2,"source":"a","width":40,"hour":{"mode":"every"}}}"#;
    let store: MemoryStore = [("k", raw)].into_iter().collect();
    let (mut saved, mut bag) = Saved::<Bag>::read_envelope(&store, "k", 3);
    assert_eq!((bag.source.as_str(), text(&store).as_str()), ("a", raw));
    bag.source = "b".into();
    saved.write(&store, &bag).unwrap();
    assert_eq!(
        text(&store),
        r#"{"state":{"later":2,"source":"b","width":40,"hour":{"mode":"every"}},"version":3}"#
    );
    saved.reset(&store).unwrap();
    assert_eq!(
        text(&store),
        r#"{"state":{"source":"","width":40,"hour":{"mode":"every"}},"version":3}"#
    );
}

#[test]
fn a_zustand_store_at_another_version_takes_the_default_and_a_matching_one_is_read() {
    let at = |version: &str| {
        let raw = format!(r#"{{"state":{{"source":"a"}},"version":{version}}}"#);
        let store: MemoryStore = [("k", raw.clone())].into_iter().collect();
        let (_, bag) = Saved::<Bag>::read_envelope(&store, "k", 3);
        assert_eq!(text(&store), raw, "no migration, so no write");
        bag.source
    };
    assert_eq!(at("3"), "a");
    // JavaScript has one kind of number.
    assert_eq!(at("3.0"), "a");
    // A version that is not a number is taken as current.
    assert_eq!(at(r#""2""#), "a");
    assert_eq!(at("2"), "");
    assert_eq!(at("4"), "");
}

/// A number with no JSON at 13: its type refuses to serialize it.
#[derive(Clone, Copy, Deserialize)]
struct Fussy(u8);

impl Serialize for Fussy {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0 == 13 {
            return Err(S::Error::custom("13 has no JSON"));
        }
        serializer.serialize_u8(self.0)
    }
}

#[derive(Serialize, Deserialize)]
struct Picky {
    n: Fussy,
}

impl Default for Picky {
    fn default() -> Self {
        Self { n: Fussy(0) }
    }
}

#[derive(Serialize, Deserialize)]
struct Unwritable {
    n: Fussy,
}

impl Default for Unwritable {
    fn default() -> Self {
        Self { n: Fussy(13) }
    }
}

#[test]
fn a_value_with_no_json_is_not_written_over_the_stored_one() {
    let raw = r#"{"later":1,"n":2}"#;
    let store: MemoryStore = [("k", raw)].into_iter().collect();
    let (mut saved, mut picky) = Saved::<Picky>::read(&store, "k");
    picky.n = Fussy(13);
    assert_eq!(saved.write(&store, &picky), Err(WriteFailed));
    assert_eq!(text(&store), raw);
    picky.n = Fussy(3);
    assert_eq!(saved.write(&store, &picky), Ok(()));
    assert_eq!(text(&store), r#"{"later":1,"n":3}"#);
}

#[test]
fn a_reset_to_a_default_with_no_json_writes_nothing() {
    let raw = r#"{"later":1,"n":2}"#;
    let store: MemoryStore = [("k", raw)].into_iter().collect();
    let (mut saved, _) = Saved::<Unwritable>::read(&store, "k");
    assert_eq!(saved.reset(&store), Err(WriteFailed));
    assert_eq!(text(&store), raw);
}

#[test]
fn a_restored_value_with_no_json_keeps_the_unnamed_fields_for_the_next_write() {
    let store: MemoryStore = [("k", r#"{"later":1,"n":13}"#)].into_iter().collect();
    let (mut saved, mut picky) = Saved::<Picky>::read(&store, "k");
    picky.n = Fussy(3);
    assert_eq!(saved.write(&store, &picky), Ok(()));
    assert_eq!(text(&store), r#"{"later":1,"n":3}"#);
}
