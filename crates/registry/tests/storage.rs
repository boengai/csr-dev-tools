//! The storage-key table: no two rows write the same key.

use std::collections::HashSet;

use registry::STORAGE_KEYS;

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
