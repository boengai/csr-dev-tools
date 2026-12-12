//! The dashboard layout where the goldens do not reach: the rest of Zustand's
//! rules, `migrateLayoutValue`'s, and JavaScript's key order.

use persist::{Layout, LayoutTools, MemoryStore, ReadFailed, Store, WriteFailed};

const TOOLS: LayoutTools<'static> = LayoutTools {
    known: &["a", "b", "new"],
    renamed: &[("old", "new")],
    defaults: &["a", "b"],
};

/// What `raw` loads as, and what loading left in storage.
fn load(raw: &str) -> (String, String) {
    let store: MemoryStore = [("k", raw)].into_iter().collect();
    let layout = Layout::load(&store, "k", &TOOLS);
    let after_load = store.snapshot().remove("k").unwrap_or_default();
    assert_eq!(layout.save(&store), Ok(()));
    let saved = store.snapshot().remove("k").unwrap_or_default();
    let value = saved
        .strip_prefix(r#"{"state":{"value":"#)
        .and_then(|rest| rest.strip_suffix(r#"},"version":2}"#));
    assert!(value.is_some(), "not a version 2 envelope: {saved}");
    (value.unwrap_or_default().to_owned(), after_load)
}

const DEFAULT: &str = r#"{"0":"a","1":"b"}"#;
const MIGRATED_DEFAULT: &str = r#"{"state":{"value":{"0":"a","1":"b"}},"version":2}"#;

#[test]
fn an_empty_store_loads_the_default_and_writes_nothing() {
    let store = MemoryStore::default();
    let layout = Layout::load(&store, "k", &TOOLS);
    assert_eq!(
        [layout.slot(0), layout.slot(1), layout.slot(2)],
        [Some("a"), Some("b"), None]
    );
    assert_eq!(store.snapshot().len(), 0);
}

#[test]
fn react_cannot_migrate_a_missing_or_null_state_so_nothing_is_written() {
    for raw in [r#"{"version":1}"#, r#"{"state":null,"version":0}"#] {
        assert_eq!(load(raw), (DEFAULT.to_owned(), raw.to_owned()));
    }
}

#[test]
fn another_state_of_an_older_version_is_migrated_to_the_default_and_written() {
    for state in ["42", r#""x""#, "[]", "false", "{}"] {
        let raw = format!(r#"{{"state":{state},"version":1}}"#);
        assert_eq!(
            load(&raw),
            (DEFAULT.to_owned(), MIGRATED_DEFAULT.to_owned()),
            "{state}"
        );
    }
}

#[test]
fn only_a_version_up_to_1_is_migrated_and_only_a_number_is_a_version() {
    let at = |version: &str| {
        load(&format!(
            r#"{{"state":{{"value":{{"0":"old"}}}},"version":{version}}}"#
        ))
    };
    let migrated = r#"{"0":"new","1":"b"}"#;
    let written = format!(r#"{{"state":{{"value":{migrated}}},"version":2}}"#);
    for version in ["-1", "0", "1", "1.0"] {
        assert_eq!(
            at(version),
            (migrated.to_owned(), written.clone()),
            "{version}"
        );
    }
    // A later version is read as it is, where `old` is no Tool, and written back as 2.
    for version in ["1.5", "3"] {
        assert_eq!(
            at(version),
            (DEFAULT.to_owned(), MIGRATED_DEFAULT.to_owned()),
            "{version}"
        );
    }
    for version in ["2", r#""1""#, "null"] {
        let (value, after_load) = at(version);
        assert_eq!(value, DEFAULT, "{version}");
        assert!(after_load.contains(r#""0":"old""#), "{version}: no write");
    }
}

#[test]
fn a_migration_closes_a_slot_it_cannot_read_where_a_current_layout_keeps_the_default() {
    let value = r#"{"0":"gone","1":7,"2":null,"3":"new","4":"gone","5":{}}"#;
    let (migrated, _) = load(&format!(r#"{{"state":{{"value":{value}}},"version":1}}"#));
    assert_eq!(
        migrated,
        r#"{"0":null,"1":null,"2":null,"3":"new","4":null,"5":null}"#
    );
    let (current, _) = load(&format!(r#"{{"state":{{"value":{value}}},"version":2}}"#));
    assert_eq!(current, r#"{"0":"a","1":"b","2":null,"3":"new"}"#);
}

#[test]
fn slots_are_in_javascripts_key_order() {
    // Array indices first, by number; every other key as it came.
    let (value, _) = load(
        r#"{"state":{"value":{"z":"a","10":"a","01":"a","4294967295":"a","-1":"a","9":"a","4294967294":"a"}},"version":2}"#,
    );
    assert_eq!(
        value,
        r#"{"0":"a","1":"b","9":"a","10":"a","4294967294":"a","z":"a","01":"a","4294967295":"a","-1":"a"}"#
    );
}

#[test]
fn a_migrated_position_is_javascripts_number_of_the_key() {
    let at = |key: &str| {
        let (value, _) = load(&format!(
            r#"{{"state":{{"value":{{"{key}":"new"}}}},"version":1}}"#
        ));
        value
            .strip_prefix(r#"{"0":"a","1":"b","#)
            .map(str::to_owned)
            .unwrap_or(value)
    };
    assert_eq!(at(" 07 "), r#""7":"new"}"#);
    assert_eq!(at("2.50"), r#""2.5":"new"}"#);
    assert_eq!(at("1e1"), r#""10":"new"}"#);
    assert_eq!(at("-3"), r#""-3":"new"}"#);
    for key in ["x", "inf", "infinity", "nan", "NaN", "1.2.3"] {
        assert_eq!(at(key), r#""NaN":"new"}"#, "{key}");
    }
    for key in ["1e999", "Infinity", "+Infinity"] {
        assert_eq!(at(key), r#""Infinity":"new"}"#, "{key}");
    }
    for key in ["-1e999", " -Infinity "] {
        assert_eq!(at(key), r#""-Infinity":"new"}"#, "{key}");
    }
    // `Number("")` is 0.
    assert_eq!(at(""), r#"{"0":"new","1":"b"}"#);
}

#[test]
fn of_two_keys_for_one_position_the_last_in_javascripts_order_wins() {
    // JavaScript lists "1" before "1.0", whichever came first in the text.
    let (value, _) = load(r#"{"state":{"value":{"1.0":"new","1":"a"}},"version":1}"#);
    assert_eq!(value, r#"{"0":"a","1":"new"}"#);
}

#[test]
fn a_slot_closes_and_opens_in_place() {
    let store = MemoryStore::default();
    let mut layout = Layout::load(&store, "k", &TOOLS);
    layout.set_slot(1, None);
    layout.set_slot(7, Some("b"));
    layout.set_slot(3, Some("a"));
    layout.set_slot(0, Some("b"));
    assert_eq!(
        [layout.slot(0), layout.slot(1), layout.slot(3)],
        [Some("b"), None, Some("a")]
    );
    layout.save(&store).unwrap();
    assert_eq!(
        store.snapshot().remove("k").unwrap_or_default(),
        r#"{"state":{"value":{"0":"b","1":null,"3":"a","7":"b"}},"version":2}"#
    );
}

/// Storage that holds one old layout and takes no write.
struct ReadOnly;

impl Store for ReadOnly {
    fn get(&self, _: &str) -> Result<Option<String>, ReadFailed> {
        Ok(Some(
            r#"{"state":{"value":{"0":"old"}},"version":1}"#.to_owned(),
        ))
    }
    fn set(&self, _: &str, _: &str) -> Result<(), WriteFailed> {
        Err(WriteFailed)
    }
    fn remove(&self, _: &str) -> Result<(), WriteFailed> {
        Err(WriteFailed)
    }
}

#[test]
fn a_migration_that_cannot_be_written_still_loads() {
    let layout = Layout::load(&ReadOnly, "k", &TOOLS);
    assert_eq!(layout.slot(0), Some("new"));
    assert_eq!(layout.save(&ReadOnly), Err(WriteFailed));
}
