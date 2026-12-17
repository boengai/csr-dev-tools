//! What `main`'s `HtmlEntityConverter.tsx` and its journeys do with the source.

use super::*;

#[test]
fn the_modes_are_encode_then_decode() {
    let modes: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(
        modes,
        [
            ("encode", "Encode HTML Entities"),
            ("decode", "Decode HTML Entities")
        ]
    );
}

/// `main` saves a mode's source under `csr-dev-tools-html-entity-<mode>-source`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-html-entity-encode-source"),
            Some("csr-dev-tools-html-entity-decode-source")
        ]
    );
    assert_eq!(
        StorageKey::HTML_ENTITY_MODE.as_str(),
        "csr-dev-tools-html-entity-mode"
    );
}

#[test]
fn the_select_is_named_and_offers_named_then_numeric_while_encoding() {
    assert_eq!(ENTITY_MODE.name, "Entity encoding mode");
    let options: Vec<_> = ENTITY_MODE
        .options
        .iter()
        .map(|choice| (choice.value, choice.label))
        .collect();
    assert_eq!(
        options,
        [("named", "Named Entities"), ("numeric", "Numeric Entities")]
    );
    assert_eq!(ENTITY_MODE.initial, "named");
    assert_eq!(ENTITY_MODE.only_in, Some("encode"));
    assert_eq!(MODES[0].key, "encode");
}

/// `encodes special characters to HTML entities`, `html-entity-converter.spec.ts`.
#[test]
fn the_journeys_input_is_encoded() {
    assert_eq!(encode_text("<div>", "named").unwrap(), "&lt;div&gt;");
}

#[test]
fn the_choice_picks_names_or_numbers() {
    assert_eq!(encode_text("©", "named").unwrap(), "&copy;");
    assert_eq!(encode_text("©", "numeric").unwrap(), "&#169;");
    assert_eq!(encode_text("<", "numeric").unwrap(), "&#60;");
}

/// `decodes HTML entities back to text`, `html-entity-converter.spec.ts`.
#[test]
fn the_journeys_input_is_decoded() {
    assert_eq!(decode_text("&lt;div&gt;", "named").unwrap(), "<div>");
}

#[test]
fn decoding_ignores_the_choice() {
    for choice in ["named", "numeric"] {
        assert_eq!(decode_text("&#60;&copy;", choice).unwrap(), "<©");
    }
}

/// Decoding goes name by name, `&amp;` first, so what encoding wrote as
/// `&amp;copy;` decodes all the way to the character, not back to `&copy;`,
/// as on `main`.
#[test]
fn the_placeholders_decode_as_main_decodes_them() {
    let (encode_mode, decode_mode) = (&MODES[0], &MODES[1]);
    assert_eq!(
        encode_text(encode_mode.source_placeholder, "named").unwrap(),
        "&lt;div class=&quot;hello&quot;&gt;&amp;copy; 2024&lt;/div&gt;"
    );
    assert_eq!(
        decode_text(decode_mode.source_placeholder, "named").unwrap(),
        "<div>© 2024</div>"
    );
}

#[test]
fn text_with_no_entity_encodes_and_decodes_to_itself() {
    assert_eq!(encode_text("hello world", "named").unwrap(), "hello world");
    assert_eq!(decode_text("hello world", "named").unwrap(), "hello world");
}

/// `main` throws "Empty input"; the shell never hands a blank source on, so it
/// does not show, and the Tool keeps `main`'s message.
#[test]
fn no_text_has_main_s_message() {
    assert_eq!(encode_text("", "named"), Err("Empty input".to_owned()));
    assert_eq!(decode_text("", "named"), Err("Empty input".to_owned()));
}
