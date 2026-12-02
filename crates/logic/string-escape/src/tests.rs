use super::*;

fn esc(text: &str, format: Format) -> String {
    escape(text, format)
}

fn unesc(text: &str, format: Format) -> String {
    unescape(text, format).unwrap()
}

const FORMATS: [Format; 5] = [
    Format::Html,
    Format::JavaScript,
    Format::Json,
    Format::Url,
    Format::Xml,
];

#[test]
fn html_escapes_the_five_markup_characters() {
    assert_eq!(
        esc("<div class=\"test\">&</div>", Format::Html),
        "&lt;div class=&quot;test&quot;&gt;&amp;&lt;/div&gt;"
    );
    assert_eq!(esc("it's", Format::Html), "it&#39;s");
}

#[test]
fn html_unescapes_its_seven_entities() {
    assert_eq!(
        unesc("&lt;div&gt;&amp;&lt;/div&gt;", Format::Html),
        "<div>&</div>"
    );
    assert_eq!(unesc("&#39;&#x27;&apos;&quot;", Format::Html), "'''\"");
}

#[test]
fn html_leaves_what_is_no_entity_of_its_seven() {
    assert_eq!(
        unesc("&copy; &#65; &#X27; &AMP; &amp", Format::Html),
        "&copy; &#65; &#X27; &AMP; &amp"
    );
    assert_eq!(unesc("a & b &; &&lt;", Format::Html), "a & b &; &<");
}

#[test]
fn what_an_entity_stands_for_is_not_read_again() {
    assert_eq!(unesc("&amp;lt;", Format::Html), "&lt;");
    assert_eq!(unesc("&amp;amp;", Format::Xml), "&amp;");
    assert_eq!(unesc("&amp;#39;", Format::Html), "&#39;");
}

#[test]
fn xml_writes_the_apostrophe_as_apos() {
    assert_eq!(
        esc("<tag attr=\"val\">&'</tag>", Format::Xml),
        "&lt;tag attr=&quot;val&quot;&gt;&amp;&apos;&lt;/tag&gt;"
    );
}

#[test]
fn xml_unescapes_its_five_entities_and_not_the_numeric_ones() {
    assert_eq!(
        unesc("&lt;tag&gt;&amp;&lt;/tag&gt;&apos;&quot;", Format::Xml),
        "<tag>&</tag>'\""
    );
    assert_eq!(unesc("&#39;&#x27;", Format::Xml), "&#39;&#x27;");
}

#[test]
fn javascript_escapes_the_characters_it_names() {
    assert_eq!(
        esc("hello\nworld\t\"test\"", Format::JavaScript),
        "hello\\nworld\\t\\\"test\\\""
    );
    assert_eq!(
        esc("\\ ' \r \u{8} \u{c} \u{b} \0", Format::JavaScript),
        "\\\\ \\' \\r \\b \\f \\v \\0"
    );
    assert_eq!(esc("\u{1}\u{7f}é", Format::JavaScript), "\u{1}\u{7f}é");
}

#[test]
fn javascript_unescapes_the_sequences_it_names() {
    assert_eq!(
        unesc("hello\\nworld\\t\\\"test\\\"", Format::JavaScript),
        "hello\nworld\t\"test\""
    );
    assert_eq!(
        unesc("\\\\ \\' \\r \\b \\f \\v \\0", Format::JavaScript),
        "\\ ' \r \u{8} \u{c} \u{b} \0"
    );
}

#[test]
fn javascript_reads_any_other_escape_as_its_character() {
    assert_eq!(
        unesc("\\u0041\\x41\\a\\/\\😀", Format::JavaScript),
        "u0041x41a/😀"
    );
    assert_eq!(unesc("\\\\n", Format::JavaScript), "\\n");
}

#[test]
fn javascript_keeps_a_backslash_at_the_end() {
    assert_eq!(unesc("abc\\", Format::JavaScript), "abc\\");
    assert_eq!(unesc("\\", Format::JavaScript), "\\");
}

#[test]
fn json_escapes_as_stringify_does() {
    assert_eq!(
        esc("hello\n\"world\"", Format::Json),
        "hello\\n\\\"world\\\""
    );
    assert_eq!(
        esc("\\ \u{8} \u{c} \r \t", Format::Json),
        "\\\\ \\b \\f \\r \\t"
    );
}

#[test]
fn json_writes_the_other_control_characters_in_lower_case_hex() {
    assert_eq!(
        esc("\0\u{1}\u{b}\u{1f}", Format::Json),
        "\\u0000\\u0001\\u000b\\u001f"
    );
    assert_eq!(
        esc("\u{7f}\u{2028}é😀/", Format::Json),
        "\u{7f}\u{2028}é😀/"
    );
}

#[test]
fn json_unescapes_as_parse_does() {
    assert_eq!(
        unesc("hello\\n\\\"world\\\"", Format::Json),
        "hello\n\"world\""
    );
    assert_eq!(
        unesc("\\\\ \\/ \\b \\f \\r \\t", Format::Json),
        "\\ / \u{8} \u{c} \r \t"
    );
    assert_eq!(unesc("\\u0041\\u00e9\\u00E9\\u0000", Format::Json), "Aéé\0");
}

#[test]
fn json_joins_two_surrogates_and_keeps_none_alone() {
    assert_eq!(unesc("\\ud83d\\ude00", Format::Json), "😀");
    assert_eq!(unesc("\\uD83D\\uDE00", Format::Json), "😀");
    assert_eq!(unesc("\\ud83d", Format::Json), "\u{fffd}");
    assert_eq!(unesc("\\ude00\\ud83d", Format::Json), "\u{fffd}\u{fffd}");
    assert_eq!(unesc("\\ud83d\\u0041", Format::Json), "\u{fffd}A");
    assert_eq!(unesc("\\ud83d\\ud83d\\ude00", Format::Json), "\u{fffd}😀");
}

#[test]
fn json_rejects_what_parse_rejects() {
    for bad in [
        "\"",
        "a\"b",
        "\\",
        "abc\\",
        "\\x41",
        "\\a",
        "\\'",
        "\\0",
        "\\u",
        "\\u12",
        "\\u12G4",
        "\\u+123",
        "\\u00é1",
        "\n",
        "a\tb",
        "\u{1f}",
        "\\ud83d\\u",
        "\\ud83d\\uzzzz",
    ] {
        assert_eq!(unescape(bad, Format::Json), Err(InvalidSequence), "{bad:?}");
    }
}

#[test]
fn json_accepts_what_parse_accepts_raw() {
    assert_eq!(
        unesc("\u{7f}\u{2028}é😀/'", Format::Json),
        "\u{7f}\u{2028}é😀/'"
    );
}

#[test]
fn url_escapes_and_unescapes_as_the_uri_component_functions_do() {
    assert_eq!(
        esc("hello world&foo=bar", Format::Url),
        "hello%20world%26foo%3Dbar"
    );
    assert_eq!(unesc("hello%20world", Format::Url), "hello world");
    assert_eq!(
        esc("é😀-_.!~*'()", Format::Url),
        "%C3%A9%F0%9F%98%80-_.!~*'()"
    );
    assert_eq!(unesc("%C3%A9%f0%9f%98%80+", Format::Url), "é😀+");
}

#[test]
fn url_rejects_a_percent_that_is_no_escape() {
    for bad in ["%", "%E0%A4%A", "%zz", "%80", "%C3", "%ED%A0%80", "100%"] {
        assert_eq!(unescape(bad, Format::Url), Err(InvalidSequence), "{bad:?}");
    }
}

#[test]
fn no_text_stays_no_text() {
    for format in FORMATS {
        assert_eq!(esc("", format), "");
        assert_eq!(unesc("", format), "");
    }
}

const ROUNDTRIP: &str = "<div class=\"test\">&'hello\nworld\t</div>";

#[test]
fn every_format_gives_back_the_text_it_escaped() {
    for format in FORMATS {
        assert_eq!(
            unesc(&esc(ROUNDTRIP, format), format),
            ROUNDTRIP,
            "{format:?}"
        );
    }
}

#[test]
fn the_roundtrip_holds_for_a_backslash_and_for_non_ascii() {
    let text = "a\\nb \\\\ é 😀 \u{1}";
    for format in [Format::JavaScript, Format::Json, Format::Url] {
        let escaped = esc(text, format);
        assert_eq!(unesc(&escaped, format), text, "{format:?}");
    }
}

#[test]
fn the_error_says_what_it_is() {
    assert_eq!(InvalidSequence.to_string(), "Invalid escape sequence");
}
