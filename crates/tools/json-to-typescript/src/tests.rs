//! What `main`'s `JsonToTypeScript.tsx` and its spec do with the source, and
//! what it saves.

use super::*;

mod javascript;

/// The Tool's answer under the row's controls: the root name, whether it emits
/// interfaces, and whether every property is optional.
fn types(source: &str, root: &str, interface: bool, optional: bool) -> Result<String, String> {
    let chosen = Picked::encode(root, &[interface, optional]);
    convert(source, Picked::of(&chosen))
}

/// The row as the Tool opens it.
fn default(source: &str) -> Result<String, String> {
    types(source, "Root", true, false)
}

#[test]
fn a_basic_object_has_a_property_for_each_key() {
    assert_eq!(
        default(r#"{"name":"John","age":30,"active":true}"#).unwrap(),
        "interface Root {\n  name: string\n  age: number\n  active: boolean\n}"
    );
}

#[test]
fn nested_objects_are_interfaces_of_their_own() {
    assert_eq!(
        default(r#"{"user":{"name":"John","address":{"city":"NYC"}}}"#).unwrap(),
        "interface Root {\n  user: User\n}\n\n\
         interface User {\n  name: string\n  address: Address\n}\n\n\
         interface Address {\n  city: string\n}"
    );
}

#[test]
fn an_array_of_objects_is_an_array_of_their_interface() {
    assert_eq!(
        default(r#"{"items":[{"id":1},{"id":2}]}"#).unwrap(),
        "interface Root {\n  items: Array<Item>\n}\n\ninterface Item {\n  id: number\n}"
    );
}

#[test]
fn a_mixed_array_is_a_union_of_its_types_each_once() {
    assert_eq!(
        default(r#"{"data":[1,"hello",true]}"#).unwrap(),
        "interface Root {\n  data: Array<number | string | boolean>\n}"
    );
}

#[test]
fn null_is_null() {
    assert_eq!(
        default(r#"{"value":null}"#).unwrap(),
        "interface Root {\n  value: null\n}"
    );
}

#[test]
fn an_empty_object_is_a_record() {
    assert_eq!(
        default(r#"{"meta":{}}"#).unwrap(),
        "interface Root {\n  meta: Meta\n}\n\ninterface Meta extends Record<string, unknown> {}"
    );
}

#[test]
fn an_empty_array_is_an_array_of_unknown() {
    assert_eq!(
        default(r#"{"items":[]}"#).unwrap(),
        "interface Root {\n  items: Array<unknown>\n}"
    );
}

#[test]
fn the_type_button_emits_type_aliases() {
    let aliases = types(r#"{"name":"John"}"#, "Root", false, false).unwrap();
    assert_eq!(aliases, "type Root = {\n  name: string\n}");
    assert!(!aliases.contains("interface"));
}

#[test]
fn the_optional_button_makes_every_property_optional() {
    assert_eq!(
        types(r#"{"name":"John","age":30}"#, "Root", true, true).unwrap(),
        "interface Root {\n  name?: string\n  age?: number\n}"
    );
}

#[test]
fn the_root_name_names_the_root() {
    assert_eq!(
        types(r#"{"id":1}"#, "ApiResponse", true, false).unwrap(),
        "interface ApiResponse {\n  id: number\n}"
    );
}

/// The journeys' input (`e2e/code-tools-extended.spec.ts`, `codeFormattingData`).
#[test]
fn the_journeys_input_has_an_interface_and_then_a_type() {
    let source = "{\n  \"name\": \"John\",\n  \"age\": 30\n}";
    assert!(default(source).unwrap().contains("interface Root"));
    assert!(
        types(source, "Root", false, false)
            .unwrap()
            .contains("type Root")
    );
}

/// `main` names the root `rootName.trim() || 'Root'`, and trims as JavaScript
/// does.
#[test]
fn a_blank_root_name_is_root_and_the_name_is_trimmed() {
    let source = r#"{"id":1}"#;
    for blank in ["", "   ", "\u{feff}", "\u{a0}\t"] {
        assert_eq!(
            types(source, blank, true, false).unwrap(),
            "interface Root {\n  id: number\n}",
            "{blank:?}"
        );
    }
    assert_eq!(
        types(source, "  Doc \u{feff}", true, false).unwrap(),
        "interface Doc {\n  id: number\n}"
    );
}

/// `main` does not make the name an identifier.
#[test]
fn a_root_name_is_written_as_it_is() {
    assert_eq!(
        types(r#"{"id":1}"#, "my type", false, false).unwrap(),
        "type my type = {\n  id: number\n}"
    );
}

#[test]
fn a_source_that_is_not_json_says_why() {
    assert_eq!(
        default("{bad").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
    assert_eq!(
        default(r#"{"a":"#).unwrap_err(),
        "Invalid JSON: EOF while parsing a value at line 1 column 5"
    );
}

/// `main` reads the reason from the trimmed text, and converts the text as it
/// is: Rust's `trim` drops a non-breaking space that JSON does not allow, so
/// the reason is none and the conversion fails.
#[test]
fn a_source_that_parses_only_trimmed_is_unable_to_generate() {
    assert_eq!(
        default("\u{a0}{}\u{a0}").unwrap_err(),
        "Unable to generate TypeScript from this JSON"
    );
    assert!(
        default("\u{feff}{}")
            .unwrap_err()
            .starts_with("Invalid JSON: ")
    );
}

#[test]
fn keys_that_need_quoting_are_written_as_they_are() {
    assert_eq!(
        default(r#"{"first name":1,"2fa":2,"":3,"__proto__":4}"#).unwrap(),
        "interface Root {\n  first name: number\n  2fa: number\n  : number\n  __proto__: number\n}"
    );
}

/// `main`'s plain object would put index-like keys first, but it reads the text
/// in wasm, not through `JSON.parse`: the keys stay in the order written.
#[test]
fn keys_keep_the_order_they_were_written_in() {
    assert_eq!(
        default(r#"{"b":1,"2":2,"a":3,"1":4}"#).unwrap(),
        "interface Root {\n  b: number\n  2: number\n  a: number\n  1: number\n}"
    );
}

#[test]
fn nesting_deeper_than_the_parser_reads_is_refused_not_overrun() {
    let deep = format!("{}1{}", "[".repeat(200), "]".repeat(200));
    assert!(
        default(&deep)
            .unwrap_err()
            .starts_with("Invalid JSON: recursion limit exceeded")
    );
    let ok = format!("{}1{}", "{\"a\":".repeat(100), "}".repeat(100));
    assert!(default(&ok).is_ok());
}

/// What `main` wrote, byte for byte, comes back as the controls and the source
/// it held (`e2e/stored-values/golden.json`, `…/current`), and what the Tool
/// saves from them is that text again, in `main`'s order.
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    let text =
        r#"{"optionalProps":true,"rootName":"Doc","source":"{\"a\":1}","useInterface":true}"#;
    let fields: Fields = serde_json::from_str(text).unwrap();
    let (source, chosen) = fields.restored();
    assert_eq!(source, r#"{"a":1}"#);
    let chosen = chosen.unwrap();
    assert_eq!(chosen, Picked::encode("Doc", &[true, true]));
    let again = Fields::of(&source, &chosen);
    assert_eq!(serde_json::to_string(&again).unwrap(), text);
}

/// Every control reaches the field it is saved in, and comes back out of it.
#[test]
fn each_control_is_saved_in_its_own_field() {
    for (interface, optional) in [(true, false), (false, false), (true, true), (false, true)] {
        let chosen = Picked::encode("Doc", &[interface, optional]);
        let fields = Fields::of("x", &chosen);
        assert_eq!(fields.use_interface, interface);
        assert_eq!(fields.optional_props, optional);
        assert_eq!(fields.root_name, "Doc");
        assert_eq!(fields.restored().1.unwrap(), chosen);
    }
}

/// A name saved with the row's separator in it must not hand its tail to the
/// flags: the flags come back as saved, and the name without the character.
#[test]
fn a_saved_name_holding_the_rows_separator_keeps_its_flags() {
    let text = "{\"optionalProps\":true,\"rootName\":\"A\\u001f10\",\"source\":\"\",\"useInterface\":false}";
    let fields: Fields = serde_json::from_str(text).unwrap();
    let chosen = fields.restored().1.unwrap();
    assert_eq!(chosen, Picked::encode("A10", &[false, true]));
    let picked = Picked::of(&chosen);
    assert_eq!(picked.option(), "A10");
    assert!(!picked.is_on(0) && picked.is_on(1));
}

/// The fields are `main`'s `INITIAL`, in its key order: what a field the saved
/// value lacks, or has of the wrong type, becomes (ADR-0032 §4).
#[test]
fn the_fields_start_as_main_starts_them() {
    assert_eq!(
        serde_json::to_string(&Fields::default()).unwrap(),
        r#"{"optionalProps":false,"rootName":"Root","source":"","useInterface":true}"#
    );
    let (source, chosen) = Fields::default().restored();
    assert_eq!(source, "");
    assert_eq!(chosen.unwrap(), Picked::encode("Root", &[true, false]));
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(JsonToTypescriptEntry(()).into_element().is_ok());
}
