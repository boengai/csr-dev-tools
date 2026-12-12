//! The migrations where the goldens do not reach: a read or a write
//! that fails, and each condition on its own.

use std::cell::RefCell;

use persist::{
    Layout, LayoutTools, MemoryStore, ReadFailed, Store, WriteFailed, migrate_json_schema_bag,
    migrate_jsonpath_bag, migrate_mermaid_draft,
};

fn seeded(entries: &[(&str, &str)]) -> MemoryStore {
    entries.iter().copied().collect()
}

fn holds(store: &MemoryStore, entries: &[(&str, &str)]) {
    assert_eq!(store.snapshot(), seeded(entries).snapshot());
}

/// Storage that takes no write under `refuses` and cannot read `unreadable`,
/// and logs what it is asked to change.
struct Refusing {
    store: MemoryStore,
    refuses: &'static str,
    unreadable: Option<&'static str>,
    log: RefCell<Vec<String>>,
}

impl Refusing {
    fn new(refuses: &'static str, entries: &[(&str, &str)]) -> Self {
        let store = seeded(entries);
        Self {
            store,
            refuses,
            unreadable: None,
            log: RefCell::default(),
        }
    }
}

impl Store for Refusing {
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
        if self.unreadable == Some(key) {
            return Err(ReadFailed);
        }
        self.store.get(key)
    }
    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        self.log.borrow_mut().push(format!("set {key}"));
        if key == self.refuses {
            return Err(WriteFailed);
        }
        self.store.set(key, text)
    }
    fn remove(&self, key: &str) -> Result<(), WriteFailed> {
        self.log.borrow_mut().push(format!("remove {key}"));
        self.store.remove(key)
    }
}

#[test]
fn a_migration_changes_nothing_when_a_key_it_asks_for_cannot_be_read() {
    type Migration = fn(&dyn Store);
    let mermaid: Migration = |store| migrate_mermaid_draft(store, "old", "new");
    let jsonpath: Migration = |store| migrate_jsonpath_bag(store, "old", "new", "$");
    let schema: Migration = |store| migrate_json_schema_bag(store, "old");
    let draft = [("old", r#""graph""#), ("new", r#"{"source":"newer"}"#)];
    let bag = [
        ("old", r#"{"expression":"$.a"}"#),
        ("new", r#"{"source":"newer"}"#),
    ];
    let schema_bag = [("old", r#"{"jsonData":"1"}"#)];
    let layout: Migration = |store| {
        let tools = LayoutTools {
            known: &[],
            renamed: &[],
            defaults: &[],
        };
        Layout::load(store, "old", &tools);
    };
    let old_layout = [("old", r#"{"state":{"value":{}},"version":1}"#)];
    // Every key is writable: only the failed read holds each one back.
    for (migrate, entries, unreadable) in [
        (mermaid, &draft[..], "new"),
        (mermaid, &draft[..1], "new"),
        (mermaid, &draft[..], "old"),
        (jsonpath, &bag[..], "new"),
        (jsonpath, &bag[..1], "new"),
        (jsonpath, &bag[..], "old"),
        (schema, &schema_bag[..], "old"),
        (layout, &old_layout[..], "old"),
    ] {
        let mut store = Refusing::new("", entries);
        store.unreadable = Some(unreadable);
        migrate(&store);
        assert_eq!(*store.log.borrow(), [""; 0], "{unreadable}: {entries:?}");
        holds(&store.store, entries);
    }
}

#[test]
fn a_mermaid_draft_that_cannot_be_moved_stays_where_it_is() {
    let store = Refusing::new("new", &[("old", r#""graph""#)]);
    migrate_mermaid_draft(&store, "old", "new");
    holds(&store.store, &[("old", r#""graph""#)]);
}

#[test]
fn a_mermaid_draft_holding_half_an_emoji_is_moved() {
    let store = seeded(&[("old", r#""a\ud83d""#)]);
    migrate_mermaid_draft(&store, "old", "new");
    holds(&store, &[("new", "{\"source\":\"a\u{fffd}\"}")]);
}

#[test]
fn a_jsonpath_bag_makes_room_first_and_is_put_back_when_the_new_write_fails() {
    // Byte for byte, whatever its spacing.
    let legacy = r#"{ "expression": "$.a", "jsonInput": "{}" }"#;
    let store = Refusing::new("new", &[("old", legacy)]);
    migrate_jsonpath_bag(&store, "old", "new", "$");
    holds(&store.store, &[("old", legacy)]);
    assert_eq!(*store.log.borrow(), ["remove old", "set new", "set old"]);
}

#[test]
fn a_jsonpath_bag_moves_when_either_part_differs_from_the_default() {
    for (legacy, moved) in [
        (
            r#"{"expression":"$.a"}"#,
            r#"{"expression":"$.a","source":""}"#,
        ),
        (
            r#"{"expression":"$","jsonInput":"1"}"#,
            r#"{"expression":"$","source":"1"}"#,
        ),
        (
            r#"{"expression":7,"jsonInput":"1"}"#,
            r#"{"expression":"$","source":"1"}"#,
        ),
    ] {
        let store = seeded(&[("old", legacy)]);
        migrate_jsonpath_bag(&store, "old", "new", "$");
        holds(&store, &[("new", moved)]);
    }
}

#[test]
fn a_jsonpath_bag_that_is_junk_or_the_default_stays_where_it_is() {
    for legacy in [
        "{bad",
        "42",
        "{}",
        r#"{"expression":"$","jsonInput":""}"#,
        r#"{"jsonInput":7}"#,
    ] {
        let store = seeded(&[("old", legacy)]);
        migrate_jsonpath_bag(&store, "old", "new", "$");
        holds(&store, &[("old", legacy)]);
    }
}

#[test]
fn a_jsonpath_bag_moves_as_its_two_texts_and_nothing_else() {
    for (legacy, moved) in [
        (
            r#"{"jsonInput":"[1]"}"#,
            r#"{"expression":"$","source":"[1]"}"#,
        ),
        (
            r#"{"expression":"","jsonInput":"[1]"}"#,
            r#"{"expression":"","source":"[1]"}"#,
        ),
        (
            r#"{"expression":"$.a","jsonInput":{"a":1}}"#,
            r#"{"expression":"$.a","source":""}"#,
        ),
        (
            r#"{"expression":"$.a","jsonInput":"[1]","source":7,"tab":"x"}"#,
            r#"{"expression":"$.a","source":"[1]"}"#,
        ),
    ] {
        let store = seeded(&[("old", legacy)]);
        migrate_jsonpath_bag(&store, "old", "new", "$");
        holds(&store, &[("new", moved)]);
    }
}

#[test]
fn a_jsonpath_bag_with_nothing_to_move_is_not_touched() {
    for legacy in [
        "null",
        r#""__proto__""#,
        "[]",
        r#"{"expression":null,"jsonInput":7}"#,
    ] {
        let store = Refusing::new("", &[("old", legacy)]);
        migrate_jsonpath_bag(&store, "old", "new", "$");
        assert_eq!(*store.log.borrow(), [""; 0], "{legacy}");
    }
    let empty = Refusing::new("", &[]);
    migrate_jsonpath_bag(&empty, "old", "new", "$");
    assert_eq!(*empty.log.borrow(), [""; 0]);
}

#[test]
fn a_schema_bag_is_rewritten_when_either_old_field_holds_text() {
    for (stored, rewritten) in [
        (r#"{"jsonData":"1"}"#, r#"{"schema":"","source":"1"}"#),
        (r#"{"jsonSchema":"{}"}"#, r#"{"schema":"{}","source":""}"#),
        (
            r#"{"jsonSchema":"s","schema":"kept","jsonData":""}"#,
            r#"{"schema":"kept","source":""}"#,
        ),
    ] {
        let store = seeded(&[("k", stored)]);
        migrate_json_schema_bag(&store, "k");
        holds(&store, &[("k", rewritten)]);
    }
}

#[test]
fn a_schema_bag_with_no_old_text_is_not_written() {
    for stored in [
        "{bad",
        "{}",
        r#"{"jsonData":"","jsonSchema":""}"#,
        r#"{"jsonData":7,"x":1}"#,
    ] {
        let store = Refusing::new("", &[("k", stored)]);
        migrate_json_schema_bag(&store, "k");
        assert_eq!(store.log.borrow().len(), 0, "{stored}");
    }
    let empty = Refusing::new("", &[]);
    migrate_json_schema_bag(&empty, "k");
    assert_eq!(empty.log.borrow().len(), 0);
}
