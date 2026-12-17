//! Escaped JSON Stringifier's conversions, `main`'s `src/utils/escaped-json.ts`:
//! a JSON text written as the inside of a JSON string, and that string read
//! back as the JSON it holds. The escaping is String Escape's JSON form, so
//! this crate holds only what is Escaped JSON's: that the text is JSON, and
//! how `JSON.stringify(value, null, 2)` writes the JSON it is read as.
//!
//! `main`'s shell narrates a failure to read the source of Stringify mode as
//! `Invalid JSON: <reason>`, with the reason `json-tools` gives, so that is
//! the message here. Parse mode's reason is `main`'s `JSON.parse` message,
//! which is the engine's own wording (`Unexpected token o, "not-…`); here it
//! is `Invalid JSON: ` and `serde_json`'s reason, as in Stringify mode.

mod print;
mod surrogate;

use logic_aspect_ratio::trim_js;
use logic_json_tools::get_json_parse_error;
use logic_string_escape::{Format, escape, unescape};
use serde::de::IgnoredAny;
use serde_json::Value;

const EMPTY: &str = "Empty input";

/// `main`'s `stringifyJson`: `input`, which is JSON, as the inside of a JSON
/// string. It is written as it is, not as the value it holds is written, so
/// its whitespace and its number spellings stay. `double_escape` escapes the
/// result once more.
pub fn stringify_json(input: &str, double_escape: bool) -> Result<String, String> {
    if trim_js(input).is_empty() {
        return Err(EMPTY.to_owned());
    }
    check(input)?;
    let once = escape(input, Format::Json);
    Ok(if double_escape {
        escape(&once, Format::Json)
    } else {
        once
    })
}

/// `main`'s `parseStringifiedJson`: `input`, the inside of a JSON string,
/// read as that string, and the JSON the string holds written with two spaces.
pub fn parse_stringified_json(input: &str) -> Result<String, String> {
    if trim_js(input).is_empty() {
        return Err(EMPTY.to_owned());
    }
    // A surrogate that the string's own escape leaves alone has its partner, if
    // any, in the JSON inside it, so it stays an escape until that is read.
    let text = unescape_json(&surrogate::keep_lone_as_text(input))?;
    // But it is a character, and not an escape, to what comes before it: a
    // backslash and then a character that no escape has is not JSON. So the
    // JSON is checked as the string reads, with the replacement character.
    check(&unescape_json(input)?)?;
    let value: Value = serde_json::from_str(&surrogate::replace_lone(&text))
        .map_err(|reason| invalid(&reason.to_string()))?;
    Ok(print::pretty(&value))
}

fn unescape_json(input: &str) -> Result<String, String> {
    unescape(input, Format::Json).map_err(|_| "Invalid escaped JSON string".to_owned())
}

/// `JSON.parse(input)` as `main` calls it, for whether it throws. It reads the
/// grammar and builds nothing, so it does not stop at the 128 levels of depth
/// that building a `Value` does, nor at a number a double cannot hold (`1e999`
/// is `Infinity` to `JSON.parse`).
fn check(input: &str) -> Result<(), String> {
    let text = surrogate::replace_lone(input);
    match serde_json::from_str::<IgnoredAny>(&text) {
        Ok(IgnoredAny) => Ok(()),
        // The shell's reason is `json-tools`', read from the trimmed source.
        Err(reason) => Err(invalid(
            &get_json_parse_error(&text).unwrap_or_else(|| reason.to_string()),
        )),
    }
}

fn invalid(reason: &str) -> String {
    format!("Invalid JSON: {reason}")
}

#[cfg(test)]
mod tests;
