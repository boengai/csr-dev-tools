//! What `main`'s `TextSortDedupe.tsx` builds from `sortAndProcessText`, and
//! what it saves.

use super::*;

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

/// What `main` wrote, byte for byte, comes back as the controls and the source
/// it held (`e2e/stored-values/golden.json`, `…/current`), and what the Tool
/// saves from them is that text again, in `main`'s order.
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    let text = r#"{"removeDuplicates":true,"removeEmpty":false,"sortMode":"za","source":"b\na\na","trimLines":false}"#;
    let fields: Fields = serde_json::from_str(text).unwrap();
    let (source, choice) = fields.restored();
    assert_eq!(source, "b\na\na");
    let choice = choice.unwrap();
    assert_eq!(choice, chosen("za", [true, false, false]));
    let again = Fields::of(&source, &choice);
    assert_eq!(serde_json::to_string(&again).unwrap(), text);
}

/// Every control reaches the fields it is saved in, and comes back out of them.
#[test]
fn each_control_is_saved_in_its_own_field() {
    for (sort, mode) in [
        ("az", SortMode::Az),
        ("za", SortMode::Za),
        ("length-asc", SortMode::LengthAsc),
        ("length-desc", SortMode::LengthDesc),
        ("numeric", SortMode::Numeric),
    ] {
        let fields = Fields::of("x", &chosen(sort, [false; 3]));
        assert_eq!(fields.sort_mode, mode);
        assert_eq!(fields.restored().1.unwrap(), chosen(sort, [false; 3]));
    }
    let fields = Fields::of("x", &chosen("az", [true, false, false]));
    assert!(fields.remove_duplicates && !fields.remove_empty && !fields.trim_lines);
    let fields = Fields::of("x", &chosen("az", [false, true, false]));
    assert!(!fields.remove_duplicates && fields.remove_empty && !fields.trim_lines);
    let fields = Fields::of("x", &chosen("az", [false, false, true]));
    assert!(!fields.remove_duplicates && !fields.remove_empty && fields.trim_lines);
}

/// A value the type does not hold takes its default (ADR-0032 §4): `persist`
/// reads each field on its own, and a `sortMode` that is none of the five is
/// one it cannot read, so the fields start from `az`. (The restore itself is
/// `persist`'s, held to the goldens by its tests and by the persistence
/// journey.)
#[test]
fn a_sort_the_tool_does_not_have_is_not_one_it_reads_and_the_default_is_a_to_z() {
    assert!(serde_json::from_str::<SortMode>("\"zzz\"").is_err());
    let (source, choice) = Fields::default().restored();
    assert_eq!(source, "");
    assert_eq!(choice.as_deref(), Some(chosen("az", [false; 3]).as_str()));
}

/// The fields are `main`'s default value, in its key order.
#[test]
fn the_fields_are_written_in_the_order_main_writes_them() {
    assert_eq!(
        serde_json::to_string(&Fields::default()).unwrap(),
        r#"{"removeDuplicates":false,"removeEmpty":false,"sortMode":"az","source":"","trimLines":false}"#
    );
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(TextSortDedupeEntry(()).into_element().is_ok());
}
