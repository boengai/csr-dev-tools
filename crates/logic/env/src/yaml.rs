//! A `.env` source as block YAML that reads back as the same strings.
//!
//! `main` writes it with the `parsers` emitter, which since #761 quotes `[1,2]`,
//! `{a: 1}`, `yes` and `0x1F`, a tab, a quote in a key and the byte order mark,
//! and writes `{}` for no entry. Every value here is text, so each is quoted
//! unless it is plainly a string, and this writer follows `main` (#1074).

use serde_json::Value;

/// How many MiB of YAML are written before the writer stops, as in `parsers`.
const MAX_OUTPUT_MIB: usize = 64;

/// [`MAX_OUTPUT_MIB`] in bytes.
pub(crate) const MAX_OUTPUT_BYTES: usize = MAX_OUTPUT_MIB * 1024 * 1024;

/// `entries` as `key: value` lines, the keys and the values quoted where YAML
/// would read them as anything but the text.
pub(crate) fn write(entries: &[(&String, &Value)]) -> Result<String, String> {
    write_within(entries, MAX_OUTPUT_BYTES)
}

/// As [`write`], but it stops once the text passes `limit` bytes.
pub(crate) fn write_within(entries: &[(&String, &Value)], limit: usize) -> Result<String, String> {
    if entries.is_empty() {
        // An empty mapping, as `main` writes it: no lines would read back as no
        // document.
        return Ok("{}\n".to_owned());
    }
    let mut out = String::new();
    for (key, value) in entries {
        let text = value.as_str().unwrap_or_default();
        out.push_str(&key_text(key));
        out.push_str(": ");
        out.push_str(&scalar(text));
        out.push('\n');
        if out.len() > limit {
            return Err(format!(
                "Output is too large (more than {MAX_OUTPUT_MIB} MiB)"
            ));
        }
    }
    Ok(out)
}

/// A key as `main` writes it: quoted for an empty key, a character that is
/// markup or a quote, and whatever a value is quoted for.
fn key_text(key: &str) -> String {
    const SPECIAL: [char; 19] = [
        ':', '#', '{', '}', '[', ']', ',', '&', '*', '?', '|', '-', '<', '>', '!', '%', '@', '"',
        '\'',
    ];
    if key.contains(SPECIAL) || needs_quotes(key) {
        quoted(key)
    } else {
        key.to_owned()
    }
}

fn scalar(text: &str) -> String {
    if needs_quotes(text) {
        quoted(text)
    } else {
        text.to_owned()
    }
}

/// `text` as a double-quoted YAML scalar.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{85}' => out.push_str("\\N"),
            '\u{2028}' => out.push_str("\\L"),
            '\u{2029}' => out.push_str("\\P"),
            c if is_control(c) => {
                // A control character is below U+00A0: two hex digits.
                out.push_str("\\x");
                push_hex(&mut out, c, &[4, 0]);
            }
            c if is_unreadable(c) => {
                // These three are past U+00FF: four hex digits.
                out.push_str("\\u");
                push_hex(&mut out, c, &[12, 8, 4, 0]);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The hex digits of `c`, upper case, each read at a shift in `shifts`.
fn push_hex(out: &mut String, c: char, shifts: &[u32]) {
    for shift in shifts {
        let digit = char::from_digit((u32::from(c) >> shift) & 15, 16);
        out.extend(digit.map(|digit| digit.to_ascii_uppercase()));
    }
}

/// A control character other than the tab, which a plain scalar may hold.
fn is_control(c: char) -> bool {
    (c.is_control() && c != '\t') || matches!(c, '\u{2028}' | '\u{2029}')
}

/// The byte order mark and the two noncharacters after it: a YAML reader may
/// drop the first or refuse the others, so each is written as an escape.
fn is_unreadable(c: char) -> bool {
    matches!(c, '\u{feff}' | '\u{fffe}' | '\u{ffff}')
}

/// A character that cannot sit bare in a scalar: it is quoted, and written as
/// an escape.
fn is_special(c: char) -> bool {
    is_control(c) || is_unreadable(c)
}

/// Whether a bare scalar would not read back as this text: it is empty, has
/// space at either end, holds a line break, a tab, a control character, a byte order
/// mark, U+FFFE or U+FFFF, a `:` or a `#`, starts with a character that is
/// markup in YAML, or reads as another type (YAML 1.2's null, booleans and numbers, and 1.1's `yes`, `no`, `on`,
/// `off`, `y`, `n`, `0x`/`0o`/`0b` numbers, `1_000`, `.inf`, dates, `=`, `<<`).
fn needs_quotes(text: &str) -> bool {
    let (Some(first), Some(last)) = (text.chars().next(), text.chars().next_back()) else {
        return true;
    };
    first.is_whitespace()
        || last.is_whitespace()
        || text
            .chars()
            .any(|c| is_special(c) || matches!(c, ':' | '#' | '\t'))
        || "-?[]{},&*!|>'\"%@`".contains(first)
        || reads_as_another_type(text)
}

fn reads_as_another_type(text: &str) -> bool {
    const WORDS: [&str; 26] = [
        "null", "Null", "NULL", "~", "true", "True", "TRUE", "false", "False", "FALSE", "y", "Y",
        "yes", "Yes", "YES", "n", "N", "no", "No", "NO", "on", "On", "ON", "off", "Off", "OFF",
    ];
    if WORDS.contains(&text) || matches!(text, "=" | "<<") {
        return true;
    }
    let unsigned = text.trim_start_matches(['+', '-']);
    let lower = unsigned.to_ascii_lowercase();
    if matches!(lower.as_str(), ".inf" | ".nan") || is_prefixed_integer(&lower) {
        return true;
    }
    // Rust reads `inf`, `nan` and `infinity` too, which are no number to YAML,
    // and quoting them costs nothing.
    text.replace('_', "").parse::<f64>().is_ok() || is_date(text)
}

/// `0x1f`, `0o17` or `0b101`, in lower case.
fn is_prefixed_integer(lower: &str) -> bool {
    ["0x", "0o", "0b"].iter().any(|prefix| {
        lower.strip_prefix(prefix).is_some_and(|digits| {
            !digits.is_empty() && digits.chars().all(|c| c.is_alphanumeric() || c == '_')
        })
    })
}

/// `2024-01-15`, a date that YAML 1.1 reads as a timestamp, with or without
/// the time after it.
fn is_date(text: &str) -> bool {
    let mut parts = text.splitn(3, '-');
    let digits = |part: Option<&str>, widths: std::ops::RangeInclusive<usize>| {
        part.is_some_and(|part| {
            widths.contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit())
        })
    };
    let year = digits(parts.next(), 4..=4);
    let month = digits(parts.next(), 1..=2);
    let day = parts.next().is_some_and(|rest| {
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        (1..=2).contains(&end)
    });
    year && month && day
}
