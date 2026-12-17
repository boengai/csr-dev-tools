//! The order JavaScript keeps the keys of an object in.

/// `key` as an array index: a whole number from 0 to 2^32 - 2 written without
/// a sign or leading zeros, which `main`'s objects keep ahead of every other key.
fn array_index(key: &str) -> Option<u32> {
    key.parse::<u32>()
        .ok()
        .filter(|index| *index != u32::MAX && index.to_string() == key)
}

/// `entries` as `Object.keys` lists them: the array indexes in ascending
/// order, then every other key in the order it came.
pub(crate) fn as_javascript<V>(mut entries: Vec<(String, V)>) -> Vec<(String, V)> {
    // The sort is stable, so the keys that are not indexes keep their order.
    entries.sort_by_key(|(key, _)| array_index(key).map_or((1, 0), |index| (0, index)));
    entries
}
