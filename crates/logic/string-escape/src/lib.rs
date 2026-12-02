//! String Escape/Unescape's conversions, `main`'s `src/utils/string-escape.ts`
//! (`escapeString`, `unescapeString`): text written so that it can sit in HTML,
//! a JavaScript string, a JSON string, a URL or XML, and read back.
//!
//! The URL form is [`logic_url_codec`]'s `encodeURIComponent` and
//! `decodeURIComponent`; the JSON form is in [`json`].
//!
//! `main` works on JavaScript strings, which may hold a lone surrogate. A Rust
//! `String` holds none: the text reaches the Tool with each one already
//! replaced by U+FFFD, and a lone surrogate that an answer would hold (a JSON
//! `\ud800`) is U+FFFD, as the page shows it. Two answers of `main` hold a
//! lone surrogate that the Tool never has: `encodeURIComponent` throws on it,
//! and `JSON.stringify` writes it as `\ud800`. Here each is escaped as the
//! U+FFFD it became.

mod json;

use std::fmt;

/// The five forms of `main`'s `EscapeMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Html,
    JavaScript,
    Json,
    Url,
    Xml,
}

/// Text that cannot be unescaped: a JSON string with a bad escape, or a URL
/// with a `%` that is no escape. `main` throws, and the Tool words it itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidSequence;

impl fmt::Display for InvalidSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Invalid escape sequence")
    }
}

impl std::error::Error for InvalidSequence {}

/// The entities HTML reads back, `main`'s `HTML_UNESCAPE_MAP`, each without
/// its `&`.
const HTML_ENTITIES: &[(&str, char)] = &[
    ("amp;", '&'),
    ("lt;", '<'),
    ("gt;", '>'),
    ("quot;", '"'),
    ("#39;", '\''),
    ("#x27;", '\''),
    ("apos;", '\''),
];

/// The entities XML reads back, `main`'s `XML_UNESCAPE_MAP`, each without
/// its `&`.
const XML_ENTITIES: &[(&str, char)] = &[
    ("amp;", '&'),
    ("lt;", '<'),
    ("gt;", '>'),
    ("quot;", '"'),
    ("apos;", '\''),
];

/// `escapeString`: never fails, since a lone surrogate, the one input that
/// `encodeURIComponent` rejects, is not in a Rust `String`.
pub fn escape(input: &str, format: Format) -> String {
    match format {
        Format::Html => escape_markup(input, "&#39;"),
        Format::Xml => escape_markup(input, "&apos;"),
        Format::JavaScript => escape_javascript(input),
        Format::Json => json::escape(input),
        Format::Url => logic_url_codec::encode_component(input),
    }
}

/// `unescapeString`.
pub fn unescape(input: &str, format: Format) -> Result<String, InvalidSequence> {
    match format {
        Format::Html => Ok(unescape_entities(input, HTML_ENTITIES)),
        Format::Xml => Ok(unescape_entities(input, XML_ENTITIES)),
        Format::JavaScript => Ok(unescape_javascript(input)),
        Format::Json => json::unescape(input),
        Format::Url => logic_url_codec::decode_component(input).map_err(|_| InvalidSequence),
    }
}

/// `& < > " '` as entities, `apostrophe` being how the format writes `'`.
fn escape_markup(input: &str, apostrophe: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str(apostrophe),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Each of `entities` in `input` as its character, in one pass: what a
/// replacement writes is not read again (`&amp;lt;` is `&lt;`), and an `&`
/// that starts no entity stays.
fn unescape_entities(input: &str, entities: &[(&str, char)]) -> String {
    let mut text = String::with_capacity(input.len());
    let mut rest = input;
    while let Some((before, tail)) = rest.split_once('&') {
        text.push_str(before);
        let entity = entities
            .iter()
            .find_map(|&(name, ch)| Some((ch, tail.strip_prefix(name)?)));
        if let Some((ch, after)) = entity {
            text.push(ch);
            rest = after;
        } else {
            text.push('&');
            rest = tail;
        }
    }
    text.push_str(rest);
    text
}

/// `\ ' " ` and the control characters `main` names, as a backslash and a
/// letter; every other character as it is.
fn escape_javascript(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '\'' => escaped.push_str("\\'"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            '\u{8}' => escaped.push_str("\\b"),
            '\u{c}' => escaped.push_str("\\f"),
            '\u{b}' => escaped.push_str("\\v"),
            '\0' => escaped.push_str("\\0"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// A backslash and the character after it as what the pair stands for: the
/// ones `main` names (`\n`, `\0`, ...), and any other character as itself
/// (`A` is `u0041`, `\x` is `x`). A backslash at the end stays.
fn unescape_javascript(input: &str) -> String {
    let mut text = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        let Some(next) = (ch == '\\').then(|| chars.next()).flatten() else {
            text.push(ch);
            continue;
        };
        text.push(match next {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'v' => '\u{b}',
            '0' => '\0',
            other => other,
        });
    }
    text
}

#[cfg(test)]
mod tests;
