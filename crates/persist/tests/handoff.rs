//! The Tool handoff over the in-memory store: read once, raw text, and the
//! key React writes.

use std::cell::Cell;

use persist::{HandoffChannel, MemoryStore, ReadFailed, Store, WriteFailed, consume, publish};
use serde_json::Value;

const KEYS: &str = include_str!("../../../e2e/stored-values/keys.json");
const MERMAID_KEY: &str = "csr-dev-tools-handoff-mermaid-renderer";
const MERMAID: HandoffChannel = HandoffChannel::MermaidRenderer;

#[test]
fn a_published_payload_is_consumed_once() {
    let store = MemoryStore::default();
    assert_eq!(publish(&store, MERMAID, "flowchart TD\n  A --> B"), Ok(()));
    assert_eq!(
        consume(&store, MERMAID),
        Ok(Some("flowchart TD\n  A --> B".to_owned()))
    );
    assert_eq!(consume(&store, MERMAID), Ok(None));
    assert!(store.snapshot().is_empty(), "consuming left the key behind");
}

#[test]
fn a_channel_nobody_published_on_has_nothing() {
    assert_eq!(consume(&MemoryStore::default(), MERMAID), Ok(None));
}

#[test]
fn a_second_publish_replaces_the_first() {
    let store = MemoryStore::default();
    publish(&store, MERMAID, "one").unwrap_or_default();
    publish(&store, MERMAID, "two").unwrap_or_default();
    assert_eq!(consume(&store, MERMAID), Ok(Some("two".to_owned())));
    assert_eq!(consume(&store, MERMAID), Ok(None));
}

#[test]
fn a_payload_published_after_a_consume_is_taken_again() {
    let store = MemoryStore::default();
    publish(&store, MERMAID, "first").unwrap_or_default();
    consume(&store, MERMAID).unwrap_or_default();
    publish(&store, MERMAID, "second").unwrap_or_default();
    assert_eq!(consume(&store, MERMAID), Ok(Some("second".to_owned())));
}

#[test]
fn an_empty_payload_is_taken_and_cleared_like_any_other() {
    let store = MemoryStore::default();
    assert_eq!(publish(&store, MERMAID, ""), Ok(()));
    assert_eq!(
        store.snapshot().get(MERMAID_KEY).map(String::as_str),
        Some("")
    );
    assert_eq!(consume(&store, MERMAID), Ok(Some(String::new())));
    assert_eq!(consume(&store, MERMAID), Ok(None));
    assert!(store.snapshot().is_empty());
}

#[test]
fn a_large_payload_comes_back_whole() {
    let payload = "erDiagram\n  users ||--o{ orders : places\n".repeat(50_000);
    assert!(payload.len() > 1_000_000);
    let store = MemoryStore::default();
    assert_eq!(publish(&store, MERMAID, &payload), Ok(()));
    assert_eq!(consume(&store, MERMAID), Ok(Some(payload)));
    assert_eq!(consume(&store, MERMAID), Ok(None));
}

#[test]
fn the_payload_is_stored_as_the_raw_text_not_as_json() {
    let payload = "\"quoted\" \\ \u{1F600} \r\n\t";
    let store = MemoryStore::default();
    publish(&store, MERMAID, payload).unwrap_or_default();
    assert_eq!(
        store.snapshot().get(MERMAID_KEY).map(String::as_str),
        Some(payload)
    );
}

#[test]
fn text_that_is_json_is_not_unwrapped() {
    let store = MemoryStore::default();
    publish(&store, MERMAID, r#""a string""#).unwrap_or_default();
    assert_eq!(
        consume(&store, MERMAID),
        Ok(Some(r#""a string""#.to_owned()))
    );
}

#[test]
fn a_payload_left_by_react_is_taken_and_cleared() {
    let store: MemoryStore = [(MERMAID_KEY, "flowchart LR"), ("other", "kept")]
        .into_iter()
        .collect();
    assert_eq!(
        consume(&store, MERMAID),
        Ok(Some("flowchart LR".to_owned()))
    );
    let left: Vec<_> = store.snapshot().into_iter().collect();
    assert_eq!(left, [("other".to_owned(), "kept".to_owned())]);
}

#[test]
fn publishing_and_consuming_touch_no_other_key() {
    let store: MemoryStore = [("other", "kept")].into_iter().collect();
    publish(&store, MERMAID, "x").unwrap_or_default();
    consume(&store, MERMAID).unwrap_or_default();
    let left: Vec<_> = store.snapshot().into_iter().collect();
    assert_eq!(left, [("other".to_owned(), "kept".to_owned())]);
}

/// A store whose reads or writes fail, counting the removes it is given.
struct Broken {
    reads_fail: bool,
    writes_fail: bool,
    removes: Cell<u32>,
}

impl Store for Broken {
    fn get(&self, _: &str) -> Result<Option<String>, ReadFailed> {
        if self.reads_fail {
            Err(ReadFailed)
        } else {
            Ok(Some("waiting".to_owned()))
        }
    }

    fn set(&self, _: &str, _: &str) -> Result<(), WriteFailed> {
        if self.writes_fail {
            Err(WriteFailed)
        } else {
            Ok(())
        }
    }

    fn remove(&self, _: &str) {
        self.removes.set(self.removes.get() + 1);
    }
}

#[test]
fn a_refused_write_is_reported() {
    let store = Broken {
        reads_fail: false,
        writes_fail: true,
        removes: Cell::new(0),
    };
    assert_eq!(publish(&store, MERMAID, "x"), Err(WriteFailed));
}

#[test]
fn an_unreadable_store_is_reported_and_nothing_is_removed() {
    let store = Broken {
        reads_fail: true,
        writes_fail: false,
        removes: Cell::new(0),
    };
    assert_eq!(consume(&store, MERMAID), Err(ReadFailed));
    assert_eq!(
        store.removes.get(),
        0,
        "a payload that was not read was removed"
    );
}

#[test]
fn a_taken_payload_is_removed_exactly_once() {
    let store = Broken {
        reads_fail: false,
        writes_fail: false,
        removes: Cell::new(0),
    };
    assert_eq!(consume(&store, MERMAID), Ok(Some("waiting".to_owned())));
    assert_eq!(store.removes.get(), 1);
}

#[test]
fn the_key_is_the_one_in_keys_json() {
    assert_eq!(MERMAID.key(), MERMAID_KEY);
    let list: Value = serde_json::from_str(KEYS).unwrap_or_default();
    let keys = list["keys"].as_array().cloned().unwrap_or_default();
    let handoffs: Vec<&Value> = keys.iter().filter(|k| k["pattern"] == "handoff").collect();
    let mut listed: Vec<&str> = handoffs.iter().filter_map(|k| k["key"].as_str()).collect();
    let owned: Vec<String> = HandoffChannel::ALL.iter().map(|c| c.key()).collect();
    let mut ours: Vec<&str> = owned.iter().map(String::as_str).collect();
    listed.sort_unstable();
    ours.sort_unstable();
    assert!(!listed.is_empty(), "keys.json has no handoff row");
    assert_eq!(ours, listed, "channels and keys.json's handoff rows differ");
    for row in handoffs {
        assert_eq!(row["format"], "text", "a handoff is raw text: {row}");
        assert_eq!(row["reader"], "handoff");
    }
}

/// A store that reads a payload but refuses to delete it (#724).
struct Stuck;

impl Store for Stuck {
    fn get(&self, _: &str) -> Result<Option<String>, ReadFailed> {
        Ok(Some("waiting".to_owned()))
    }

    fn set(&self, _: &str, _: &str) -> Result<(), WriteFailed> {
        Ok(())
    }

    fn remove(&self, _: &str) {}

    fn try_remove(&self, _: &str) -> Result<(), WriteFailed> {
        Err(WriteFailed)
    }
}

/// A payload that stays in storage after it is taken would seed every later
/// visit, so one that cannot be deleted is not handed over at all.
#[test]
fn a_payload_that_cannot_be_deleted_is_never_handed_over() {
    let handed: Vec<_> = (0..3)
        .filter_map(|_| consume(&Stuck, MERMAID).ok().flatten())
        .collect();
    assert_eq!(handed, Vec::<String>::new(), "a stale payload was replayed");
}

/// A store that does not override `try_remove` is asked to `remove`, once, and
/// is taken to have done it.
#[test]
fn the_default_try_remove_calls_remove_once() {
    let store = Broken {
        reads_fail: false,
        writes_fail: false,
        removes: Cell::new(0),
    };
    assert_eq!(store.try_remove("k"), Ok(()));
    assert_eq!(store.removes.get(), 1);
}
