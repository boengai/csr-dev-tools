//! The storage-key table: no two rows write the same key, and the table and the
//! stored-value contract's key list name the same keys (ADR-0032 Decision 8).

mod contract;
mod fails;

use std::collections::HashSet;

use registry::STORAGE_KEYS;

const KEYS: &str = include_str!("../../../../e2e/stored-values/keys.json");

#[test]
fn no_two_rows_share_a_key() {
    let mut seen = HashSet::new();
    for key in STORAGE_KEYS {
        assert!(
            seen.insert(key.as_str()),
            "{} is listed twice",
            key.as_str()
        );
    }
}

#[test]
fn the_table_and_the_key_list_name_the_same_keys() {
    let table: Vec<&str> = STORAGE_KEYS.iter().map(|key| key.as_str()).collect();
    let differences = contract::compare(&table, KEYS);
    assert!(
        differences.is_empty(),
        "the storage-key table and keys.json differ:\n{}",
        differences.join("\n")
    );
}
