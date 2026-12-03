//! What a formatter Tool reads from its selects, and what it saves.

use super::*;

fn chosen(mode: &str, indent: &str) -> String {
    Picks::encode(&[mode, indent])
}

#[test]
fn the_selects_give_the_tool_a_format() {
    assert_eq!(
        Format::of(&chosen("beautify", "2")),
        Format::Beautify {
            width: 2,
            tabs: false
        }
    );
    assert_eq!(
        Format::of(&chosen("beautify", "4")),
        Format::Beautify {
            width: 4,
            tabs: false
        }
    );
    assert_eq!(
        Format::of(&chosen("beautify", "tab")),
        Format::Beautify {
            width: 2,
            tabs: true
        }
    );
    // Minify hides Indent, so no indent matters to it.
    assert_eq!(Format::of(&chosen("minify", "tab")), Format::Minify);
    assert_eq!(Format::of(&chosen("minify", "")), Format::Minify);
}

#[test]
fn an_indent_that_is_none_of_the_three_is_two_spaces() {
    let two = Format::Beautify {
        width: 2,
        tabs: false,
    };
    assert_eq!(Format::of(&chosen("beautify", "9")), two);
    assert_eq!(Format::of(&chosen("beautify", "")), two);
    assert_eq!(Format::of("beautify"), two);
}

#[test]
fn the_selects_open_where_the_tool_does() {
    let rows = |selects: &'static [RowSelect]| (selects[0].initial, selects[0].options[0].value);
    assert_eq!(rows(BeautifyFirst::SELECTS), ("beautify", "beautify"));
    assert_eq!(rows(MinifyFirst::SELECTS), ("minify", "minify"));
    for selects in [BeautifyFirst::SELECTS, MinifyFirst::SELECTS] {
        assert_eq!(selects[1].label, "Indent");
        assert_eq!(selects[1].only_while, Some((0, "beautify")));
        let values: Vec<_> = selects[1].options.iter().map(|o| o.value).collect();
        assert_eq!(values, ["2", "4", "tab"]);
    }
}

/// What `main` wrote, byte for byte (`e2e/stored-values/golden.json`), comes
/// back as the controls and the source it held, and what the Tool saves from
/// them is that text again.
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    for text in [
        r#"{"source":"a{}","mode":"minify","indent":"tab"}"#,
        r#"{"source":"a{}","mode":"beautify","indent":4}"#,
        r#"{"source":"","mode":"beautify","indent":2}"#,
    ] {
        let fields: Fields<BeautifyFirst> = serde_json::from_str(text).unwrap();
        let (source, choice) = fields.restored();
        let again = Fields::<BeautifyFirst>::of(&source, &choice.unwrap());
        assert_eq!(serde_json::to_string(&again).unwrap(), text);
    }
}

#[test]
fn the_fields_start_in_the_mode_the_tool_opens_in() {
    let key = |fields: Fields<BeautifyFirst>| fields.restored().1.unwrap();
    assert_eq!(key(Fields::default()), chosen("beautify", "2"));
    let (source, choice) = Fields::<MinifyFirst>::default().restored();
    assert_eq!(
        (source.as_str(), choice.unwrap()),
        ("", chosen("minify", "2"))
    );
    assert_eq!(
        serde_json::to_string(&Fields::<MinifyFirst>::default()).unwrap(),
        r#"{"source":"","mode":"minify","indent":2}"#
    );
}

/// A value the type does not hold takes its default (ADR-0032 §4): `persist`
/// reads each field on its own.
#[test]
fn a_mode_or_an_indent_the_tool_does_not_have_is_not_one_it_reads() {
    assert!(serde_json::from_str::<Mode>("\"zzz\"").is_err());
    for indent in ["9", "\"9\"", "\"4\"", "3", "null", "\"Tab\"", "true"] {
        assert!(serde_json::from_str::<Indent>(indent).is_err(), "{indent}");
    }
    for (indent, read) in [
        ("2", Indent::Two),
        ("4", Indent::Four),
        ("\"tab\"", Indent::Tab),
    ] {
        assert_eq!(serde_json::from_str::<Indent>(indent).unwrap(), read);
    }
}

#[test]
fn a_choice_that_is_none_of_the_options_is_saved_as_the_default() {
    let fields = Fields::<MinifyFirst>::of("x", &chosen("zzz", "9"));
    assert_eq!(
        serde_json::to_string(&fields).unwrap(),
        r#"{"source":"x","mode":"minify","indent":2}"#
    );
}

/// What `persist` restores from a damaged value, through the fields: the
/// stored-value contract's seeds (`e2e/stored-values/seeds.ts`) and the case
/// of `TransformerShell.dom.spec.tsx`, where a saved tab indent still formats
/// beside a bad mode.
#[test]
fn a_damaged_value_restores_part_by_part() {
    use persist::{MemoryStore, Saved};

    for (stored, mode, indent, source) in [
        (r#"{"source":"a{}"}"#, "beautify", "2", "a{}"),
        (
            r#"{"source":"a{}","mode":"zzz","indent":"9"}"#,
            "beautify",
            "2",
            "a{}",
        ),
        (
            r#"{"indent":"tab","mode":7,"source":"a{b:c}"}"#,
            "beautify",
            "tab",
            "a{b:c}",
        ),
        (
            r#"{"source":"a{}","mode":"minify","indent":4}"#,
            "minify",
            "4",
            "a{}",
        ),
    ] {
        let store: MemoryStore = [("key", stored)].into_iter().collect();
        let (_, fields) = Saved::<Fields<BeautifyFirst>>::read(&store, "key");
        let (restored, choice) = fields.restored();
        assert_eq!(restored, source, "{stored}");
        assert_eq!(choice.unwrap(), chosen(mode, indent), "{stored}");
    }
    let store: MemoryStore = [("key", r#"{"source":"a{}"}"#)].into_iter().collect();
    let (_, fields) = Saved::<Fields<MinifyFirst>>::read(&store, "key");
    assert_eq!(fields.restored().1.unwrap(), chosen("minify", "2"));
}
