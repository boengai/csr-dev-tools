//! What the Tool saves under `csr-dev-tools-yaml-formatter`, held to what `main`
//! writes (`e2e/stored-values/golden.json`).

use super::*;

/// What `main` wrote, byte for byte, comes back as the select, the box and the
/// source it held (`…/current`: four spaces, sorted), and what the Tool saves
/// from them is that text again, in `main`'s order.
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    let text = r#"{"source":"b: 1\na: 2","indent":4,"sortKeys":true}"#;
    let fields: Fields = serde_json::from_str(text).unwrap();
    let (source, choice) = fields.restored();
    assert_eq!(source, "b: 1\na: 2");
    let choice = choice.unwrap();
    assert_eq!(choice, chosen("4", true));
    let again = Fields::of(&source, &choice);
    assert_eq!(serde_json::to_string(&again).unwrap(), text);
}

/// The fields are `main`'s `INITIAL` in its key order.
#[test]
fn the_fields_start_as_main_starts_them() {
    assert_eq!(
        serde_json::to_string(&Fields::default()).unwrap(),
        r#"{"source":"","indent":2,"sortKeys":false}"#
    );
    let (source, choice) = Fields::default().restored();
    assert_eq!(source, "");
    assert_eq!(choice, Some(chosen("2", false)));
}

/// Both indents and both states of the box reach their fields and come back.
#[test]
fn each_control_is_saved_in_its_own_field() {
    for indent in ["2", "4"] {
        for sort in [false, true] {
            let choice = chosen(indent, sort);
            let fields = Fields::of("x", &choice);
            assert_eq!(fields.indent.to_string(), indent);
            assert_eq!(fields.sort_keys, sort);
            assert_eq!(fields.restored().1, Some(choice));
        }
    }
}

/// A saved indent the select does not list is kept as it is: `main` formats
/// with it, so the Tool does, and writes it back unchanged.
#[test]
fn an_indent_the_select_does_not_list_is_kept() {
    let fields: Fields =
        serde_json::from_str(r#"{"source":"","indent":3,"sortKeys":false}"#).unwrap();
    let choice = fields.restored().1.unwrap();
    assert_eq!(choice, chosen("3", false));
    assert_eq!(
        serde_json::to_string(&Fields::of("", &choice)).unwrap(),
        r#"{"source":"","indent":3,"sortKeys":false}"#
    );
}

/// A choice that is no width is saved as the default, and so is one that does
/// not fit the field.
#[test]
fn a_choice_that_is_nothing_is_saved_as_the_default() {
    assert_eq!(
        Fields::of("x", &chosen("nope", true)).restored().1,
        Some(chosen("2", true))
    );
    assert_eq!(Fields::of("x", "").restored().1, Some(chosen("2", false)));
    assert_eq!(
        Fields::of("x", &chosen("300", false)).restored().1,
        Some(chosen("2", false))
    );
}
