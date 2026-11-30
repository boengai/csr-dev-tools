//! The stored-value contract (#38), run natively through the restore path.

mod contract;
mod layout;
mod migrations;
mod shapes;
mod values;

/// DB Diagram's store is restored item by item by its own codecs (#244), and
/// the Mermaid handoff is read by the Tool handoff (#248).
fn belongs_elsewhere(entry: &contract::Entry) -> bool {
    entry.reader == "diagram" || entry.shape == "handoff"
}

#[test]
fn no_golden_value_is_left_out() {
    let entries = contract::golden().unwrap().entries;
    let left: Vec<&str> = entries
        .iter()
        .filter(|entry| !belongs_elsewhere(entry))
        .filter(|entry| !values::is_plain(entry))
        .filter(|entry| entry.key != layout::KEY && !migrations::is_migrating(entry))
        .map(|entry| entry.id.as_str())
        .collect();
    assert!(left.is_empty(), "no test runs {left:?}");
}
