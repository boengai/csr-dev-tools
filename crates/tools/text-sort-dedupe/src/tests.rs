//! What `main`'s `TextSortDedupe.tsx` builds from `sortAndProcessText`, and
//! what it saves.

use persist::{MemoryStore, Saved, Store};

use super::*;

const KEY: &str = "csr-dev-tools-text-sort-dedupe";

/// What the row holds: the sort, then Dedupe, No Empty and Trim.
fn chosen(sort: &str, [dedupe, empty, trim]: [bool; 3]) -> String {
    Picked::encode(sort, &[dedupe, empty, trim])
}

#[test]
fn the_sort_names_are_the_selects_and_the_logics() {
    let values: Vec<_> = SORTS.iter().map(|choice| choice.value).collect();
    assert_eq!(values, SortMode::ALL.map(SortMode::key));
    let labels: Vec<_> = SORTS.iter().map(|choice| choice.label).collect();
    assert_eq!(
        labels,
        ["A → Z", "Z → A", "Length ↑", "Length ↓", "Numeric"]
    );
}

#[test]
fn the_row_gives_the_logic_what_it_chose() {
    let options = options_of(Picked::of(&chosen("length-desc", [true, false, true])));
    assert_eq!(
        options,
        SortOptions {
            remove_duplicates: true,
            remove_empty: false,
            sort_mode: SortMode::LengthDesc,
            trim_lines: true,
        }
    );
    let options = options_of(Picked::of(&chosen("numeric", [false, true, false])));
    assert!(!options.remove_duplicates && options.remove_empty && !options.trim_lines);
    assert_eq!(options.sort_mode, SortMode::Numeric);
}

#[test]
fn a_sort_that_is_none_of_the_five_is_a_to_z() {
    let options = options_of(Picked::of(&chosen("zzz", [false; 3])));
    assert_eq!(options.sort_mode, SortMode::Az);
}

#[test]
fn it_sorts_what_the_spec_sorts() {
    let off = chosen("az", [false; 3]);
    assert_eq!(sort("cherry\napple\nbanana", &off), "apple\nbanana\ncherry");
    let za = chosen("za", [false; 3]);
    assert_eq!(sort("cherry\napple\nbanana", &za), "cherry\nbanana\napple");
    let all = chosen("numeric", [true, true, true]);
    assert_eq!(sort(" 10 \n2\n\n10\n1", &all), "1\n2\n10");
}

/// `main` passes the source untrimmed: only a source of whitespace alone is the
/// empty state, which the shell decides, so a line's spaces are the Tool's.
#[test]
fn the_source_reaches_the_sort_untrimmed() {
    let off = chosen("length-asc", [false; 3]);
    assert_eq!(sort("  b\na", &off), "a\n  b");
}

#[test]
fn the_note_counts_the_lines_before_and_after() {
    assert_eq!(note("a\nb\na\n\nc", "a\nb\nc"), "5 → 3 lines");
    assert_eq!(note("a", "a"), "1 → 1 lines");
}

fn saved(text: &str) -> (Saved<Fields>, Fields, MemoryStore) {
    let store = MemoryStore::default();
    store.set(KEY, text).unwrap();
    let (saved, fields) = Saved::<Fields>::read(&store, KEY);
    (saved, fields, store)
}

/// What `main` wrote, byte for byte, comes back as the controls and the source
/// it held (`e2e/stored-values/golden.json`, `…/current`).
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    let text = r#"{"removeDuplicates":true,"removeEmpty":false,"sortMode":"za","source":"b\na\na","trimLines":false}"#;
    let (mut saved, fields, store) = saved(text);
    let (source, choice) = fields.restored();
    assert_eq!(source, "b\na\na");
    assert_eq!(
        choice.as_deref(),
        Some(chosen("za", [true, false, false]).as_str())
    );
    let again = Fields::of(&source, &choice.unwrap());
    saved.write(&store, &again).unwrap();
    assert_eq!(store.snapshot()[KEY], text);
}

/// ADR-0032 §4, strict by type: a sort the Tool does not have is the default
/// one, and the fields it lacks take theirs.
#[test]
fn a_sort_that_is_none_of_the_five_restores_as_a_to_z() {
    let (_, fields, store) = saved(r#"{"source":"b","sortMode":"zzz"}"#);
    let (source, choice) = fields.restored();
    assert_eq!(source, "b");
    assert_eq!(choice.as_deref(), Some(chosen("az", [false; 3]).as_str()));
    // Reading writes nothing.
    assert_eq!(store.snapshot()[KEY], r#"{"source":"b","sortMode":"zzz"}"#);
}

#[test]
fn nothing_saved_restores_the_defaults() {
    let store = MemoryStore::default();
    let (_, fields) = Saved::<Fields>::read(&store, KEY);
    let (source, choice) = fields.restored();
    assert_eq!(source, "");
    assert_eq!(choice.as_deref(), Some(chosen("az", [false; 3]).as_str()));
    assert!(store.snapshot().is_empty());
}

/// A field the Tool does not name is kept, and a write keeps `main`'s order.
#[test]
fn a_write_keeps_the_fields_the_tool_does_not_name() {
    let (mut saved, _, store) = saved(r#"{"other":[1],"source":"a"}"#);
    let fields = Fields::of("b\na", &chosen("length-asc", [false, true, false]));
    saved.write(&store, &fields).unwrap();
    let written: serde_json::Value = serde_json::from_str(&store.snapshot()[KEY]).unwrap();
    assert_eq!(
        written,
        serde_json::json!({
            "other": [1],
            "removeDuplicates": false,
            "removeEmpty": true,
            "sortMode": "length-asc",
            "source": "b\na",
            "trimLines": false,
        })
    );
}

/// Written with nothing before it, the fields are `main`'s default value, in
/// its order.
#[test]
fn the_fields_are_written_in_the_order_main_writes_them() {
    let store = MemoryStore::default();
    let (mut saved, fields) = Saved::<Fields>::read(&store, KEY);
    saved.write(&store, &fields).unwrap();
    assert_eq!(
        store.snapshot()[KEY],
        r#"{"removeDuplicates":false,"removeEmpty":false,"sortMode":"az","source":"","trimLines":false}"#
    );
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(TextSortDedupeEntry(()).into_element().is_ok());
}
