//! What a shared or counted store does, and how a position is written.

use std::rc::Rc;

use logic_diagram::{
    DiagramSchema, DiagramStorage, MemoryStorage, Position, replace_lone_surrogates,
};
use serde_json::json;

#[test]
fn a_store_shared_by_a_handle_saves_through_it() {
    let storage = Rc::new(MemoryStorage::default());
    assert!(DiagramStorage::save_diagram(&storage, "a", &DiagramSchema::default()).is_ok());
    assert_eq!(storage.saves(), 1);
    assert!(storage.load_diagram("a").is_some());
}

#[test]
fn each_delete_is_counted() {
    let storage = MemoryStorage::default();
    assert!(storage.delete_diagram("a").is_ok());
    assert!(storage.delete_diagram("b").is_ok());
    assert_eq!(storage.deletes(), 2);
}

#[test]
fn a_whole_number_up_to_two_to_the_53_is_written_without_a_fraction() {
    let at = |x: f64| serde_json::to_value(Position { x, y: 0.5 }).unwrap();
    assert_eq!(
        at(9_007_199_254_740_992.0),
        json!({ "x": 9_007_199_254_740_992_i64, "y": 0.5 })
    );
    assert_eq!(at(-3.0).to_string(), r#"{"x":-3,"y":0.5}"#);
}

fn read(text: &str) -> String {
    replace_lone_surrogates(text).into_owned()
}

#[test]
fn an_escape_that_is_no_surrogate_stays() {
    assert_eq!(read(r"a\u0041\n\u00e9b"), r"a\u0041\n\u00e9b");
    assert_eq!(read(r"é\u12 \uzzzz"), r"é\u12 \uzzzz");
}

#[test]
fn a_lone_half_is_replaced_and_a_pair_stays() {
    assert_eq!(read(r"x\ud83dy"), r"x\ufffdy");
    assert_eq!(read(r"x\ude00y"), r"x\ufffdy");
    assert_eq!(read(r"é\ud83d"), r"é\ufffd");
    assert_eq!(read(r"ab\ud83d\ude00z"), r"ab\ud83d\ude00z");
    assert_eq!(read(r"\ud83d\ude00\ud800!"), r"\ud83d\ude00\ufffd!");
    assert_eq!(read(r"\ud83d\ud83d"), r"\ufffd\ufffd");
    assert_eq!(read(r"\ud83d!\ude00"), r"\ufffd!\ufffd");
}

#[test]
fn an_escaped_backslash_is_not_the_start_of_an_escape() {
    assert_eq!(read(r"abc\\ud83d"), r"abc\\ud83d");
    assert_eq!(read(r"abc\\\ud83dz"), r"abc\\\ufffdz");
    assert_eq!(read(r"\\\ude00"), r"\\\ufffd");
}

#[test]
fn a_store_nested_deeper_than_the_parser_reads_is_never_replaced() {
    use crate::rig::{rig_with, sample_entry};
    use logic_diagram::{STORAGE_KEY, StorageFailure};

    let deep = format!("[{}{}]", "[".repeat(200), "]".repeat(200));
    let text = format!(
        r#"{{"diagrams":{{"a":{{"tables":[],"relationships":[],"x":{deep}}}}},"index":[]}}"#
    );
    let rig = rig_with(&[(STORAGE_KEY, &text)]);
    assert_eq!(rig.storage.load_index().len(), 0);
    assert_eq!(
        rig.storage.save_index(&[sample_entry()]),
        Err(StorageFailure::Unavailable)
    );
    assert_eq!(rig.text.snapshot()[STORAGE_KEY], text);
    assert!(
        !rig.text
            .snapshot()
            .contains_key("csr-dev-tools-db-diagrams-corrupt-backup")
    );
}
