//! What `main`'s `EscapedJsonStringifier.tsx` and its journeys do with the
//! source.

use super::*;
use ui::shells::codec::UNCHECKED;

#[test]
fn the_modes_are_stringify_then_parse() {
    let modes: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        modes,
        [
            ("stringify", "Stringify JSON"),
            ("parse", "Parse Escaped JSON")
        ]
    );
}

#[test]
fn the_modes_say_what_goes_in_and_what_comes_out() {
    let words: Vec<_> = MODES
        .iter()
        .map(|mode| (mode.source_label, mode.result_label))
        .collect();
    assert_eq!(
        words,
        [
            ("JSON Input", "Escaped Output"),
            ("Escaped String Input", "Parsed JSON")
        ]
    );
}

/// `main` saves the open mode under `csr-dev-tools-escaped-json-mode` and a
/// mode's source under `csr-dev-tools-escaped-json-<mode>-source`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-escaped-json-stringify-source"),
            Some("csr-dev-tools-escaped-json-parse-source")
        ]
    );
    assert_eq!(
        StorageKey::ESCAPED_JSON_MODE.as_str(),
        "csr-dev-tools-escaped-json-mode"
    );
}

/// `main`'s `useState(false)` in a `label` for `double-escape`, drawn only
/// while stringifying.
#[test]
fn the_box_is_double_escape_unchecked_and_shows_while_stringifying() {
    assert_eq!(DOUBLE_ESCAPE.label, "Double Escape");
    assert_eq!(DOUBLE_ESCAPE.id, "double-escape");
    assert!(!DOUBLE_ESCAPE.initial);
    assert_eq!(DOUBLE_ESCAPE.only_in, Some("stringify"));
    assert_eq!(MODES[0].key, "stringify");
}

/// `stringifies valid JSON`, `escaped-json-stringifier.spec.ts`.
#[test]
fn the_journeys_json_is_stringified() {
    assert_eq!(
        stringify("{\"name\":\"John\"}", UNCHECKED).unwrap(),
        "{\\\"name\\\":\\\"John\\\"}"
    );
}

/// `parses escaped JSON string`, `escaped-json-stringifier.spec.ts`.
#[test]
fn the_journeys_escaped_string_is_parsed() {
    assert_eq!(
        parse("{\\\"name\\\":\\\"John\\\"}", UNCHECKED).unwrap(),
        "{\n  \"name\": \"John\"\n}"
    );
}

#[test]
fn the_box_escapes_the_result_again_only_when_it_is_checked() {
    let once = stringify("{\"a\":1}", UNCHECKED).unwrap();
    let twice = stringify("{\"a\":1}", CHECKED).unwrap();
    assert_eq!(once, "{\\\"a\\\":1}");
    assert_eq!(twice, "{\\\\\\\"a\\\\\\\":1}");
    // Any other text is unchecked, as `main`'s `false`.
    assert_eq!(stringify("{\"a\":1}", "").unwrap(), once);
}

#[test]
fn parsing_ignores_the_box() {
    for state in [CHECKED, UNCHECKED] {
        assert_eq!(parse("[1]", state).unwrap(), "[\n  1\n]");
    }
}

#[test]
fn the_placeholders_are_what_each_mode_reads() {
    let (stringify_mode, parse_mode) = (&MODES[0], &MODES[1]);
    assert_eq!(
        stringify(stringify_mode.source_placeholder, UNCHECKED).unwrap(),
        parse_mode.source_placeholder
    );
    assert_eq!(
        parse(parse_mode.source_placeholder, UNCHECKED).unwrap(),
        "{\n  \"name\": \"John\",\n  \"age\": 30\n}"
    );
}

/// The shell shows the reason in its status slot, and in neither mode as a
/// toast: the one `main` narrates, and the one for a string that is not one.
#[test]
fn a_source_that_cannot_be_read_gives_its_reason() {
    assert_eq!(
        stringify("{bad", UNCHECKED),
        Err("Invalid JSON: key must be a string at line 1 column 2".to_owned())
    );
    assert_eq!(
        parse("not-escaped-json", UNCHECKED),
        Err("Invalid JSON: expected ident at line 1 column 2".to_owned())
    );
    assert_eq!(
        parse("a\"b", UNCHECKED),
        Err("Invalid escaped JSON string".to_owned())
    );
}
