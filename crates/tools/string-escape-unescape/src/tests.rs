//! What `main`'s `StringEscapeUnescape.tsx` and its journeys do with the source.

use super::*;

#[test]
fn the_modes_are_escape_then_unescape() {
    let modes: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(modes, [("escape", "Escape"), ("unescape", "Unescape")]);
}

/// `main` saves the open mode under `csr-dev-tools-string-escape-unescape-mode`
/// and a mode's source under `csr-dev-tools-string-escape-<mode>-source`.
#[test]
fn each_mode_saves_its_source_under_its_own_key() {
    let keys: Vec<_> = MODES
        .iter()
        .map(|mode| mode.source_key.map(StorageKey::as_str))
        .collect();
    assert_eq!(
        keys,
        [
            Some("csr-dev-tools-string-escape-escape-source"),
            Some("csr-dev-tools-string-escape-unescape-source")
        ]
    );
    assert_eq!(
        StorageKey::STRING_ESCAPE_MODE.as_str(),
        "csr-dev-tools-string-escape-unescape-mode"
    );
}

#[test]
fn the_select_is_named_and_lists_the_five_formats_in_both_modes() {
    assert_eq!(FORMAT.name, "Escape format");
    let options: Vec<_> = FORMAT
        .options
        .iter()
        .map(|choice| (choice.value, choice.label))
        .collect();
    assert_eq!(
        options,
        [
            ("html", "HTML"),
            ("javascript", "JavaScript"),
            ("json", "JSON"),
            ("url", "URL"),
            ("xml", "XML")
        ]
    );
    assert_eq!(FORMAT.initial, "html");
    assert_eq!(FORMAT.only_in, None);
}

#[test]
fn each_option_is_its_own_format() {
    let formats: Vec<_> = FORMAT.options.iter().map(|c| format_of(c.value)).collect();
    assert_eq!(
        formats,
        [
            Format::Html,
            Format::JavaScript,
            Format::Json,
            Format::Url,
            Format::Xml
        ]
    );
}

/// `escapes HTML`, `utility-tools.spec.ts`: HTML is the format it opens on.
#[test]
fn the_journeys_input_is_escaped_as_html() {
    assert_eq!(
        escape_text("<b>&</b>", FORMAT.initial).unwrap(),
        "&lt;b&gt;&amp;&lt;/b&gt;"
    );
}

#[test]
fn the_format_picks_how_text_is_escaped() {
    assert_eq!(escape_text("a b'", "url").unwrap(), "a%20b'");
    assert_eq!(escape_text("a'\n", "javascript").unwrap(), "a\\'\\n");
    assert_eq!(escape_text("a'\n", "json").unwrap(), "a'\\n");
    assert_eq!(escape_text("a'", "xml").unwrap(), "a&apos;");
    assert_eq!(escape_text("a'", "html").unwrap(), "a&#39;");
}

/// `shows a malformed URL sequence in the status slot`, `utility-tools.spec.ts`.
#[test]
fn a_malformed_url_sequence_has_main_s_message() {
    assert_eq!(
        unescape_text("%E0%A4%A", "url"),
        Err("Unable to unescape — input contains invalid sequences".to_owned())
    );
    assert_eq!(
        unescape_text("a\"b", "json"),
        Err("Unable to unescape — input contains invalid sequences".to_owned())
    );
}

#[test]
fn html_unescapes_anything() {
    assert_eq!(unescape_text("%E0%A4%A", "html").unwrap(), "%E0%A4%A");
}

#[test]
fn the_placeholders_are_each_others_answers() {
    let (escape_mode, unescape_mode) = (&MODES[0], &MODES[1]);
    assert_eq!(
        escape_text(escape_mode.source_placeholder, "html").unwrap(),
        unescape_mode.source_placeholder
    );
    assert_eq!(
        unescape_text(unescape_mode.source_placeholder, "html").unwrap(),
        escape_mode.source_placeholder
    );
}
