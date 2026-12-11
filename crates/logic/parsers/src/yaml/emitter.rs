//! Writes a JSON value as block YAML.

use serde_json::{Map, Value};

use crate::limits;

pub(super) struct EmitOptions {
    pub(super) indent: usize,
    pub(super) sort_keys: bool,
    /// Quote a string (and a key) that a YAML 1.1 or 1.2 reader would read as
    /// something else: `yes`, `on`, `0x1F`, `1_000`, `2024-01-15`, `.inf`, `<<`,
    /// or one that starts with `*`, `!` or `&`. On for JSON to YAML, where every
    /// string is a string. Off for the YAML Formatter: its reader cannot tell a
    /// plain `on:` or `yes` from a quoted one, and a plain scalar must be written
    /// back plain, or a 1.1 reader would read `on:` as `true`.
    pub(super) quote_reserved: bool,
}

/// `value` as block YAML. A leaf is indented by its depth, so a small document
/// can ask for output many times its size: the writer stops as soon as the text
/// passes the output limit, and the result is `limits::too_large`.
pub(super) fn value_to_yaml(value: &Value, options: &EmitOptions) -> Result<String, String> {
    let mut emitter = Emitter {
        out: String::new(),
        options,
    };
    emitter.value(value);
    limits::check_output(emitter.out.len())?;
    Ok(emitter.out)
}

struct Emitter<'a> {
    out: String,
    options: &'a EmitOptions,
}

impl Emitter<'_> {
    fn value(&mut self, value: &Value) {
        match value {
            Value::Object(map) if !map.is_empty() => self.map(map, 0),
            Value::Array(items) if !items.is_empty() => self.sequence(items, 0),
            // At the start of a line, `---` and `...` are document markers.
            Value::String(text) if text.starts_with("---") || text.starts_with("...") => {
                self.out.push_str(&double_quoted(text));
                self.out.push('\n');
            }
            _ => self.scalar_line(value),
        }
    }

    /// Whether the text has passed the output limit, which ends the writing.
    fn is_full(&self) -> bool {
        limits::check_output(self.out.len()).is_err()
    }

    fn indent(&mut self, depth: usize) {
        self.out.push_str(&" ".repeat(depth * self.options.indent));
    }

    /// What follows `key:`: a collection starts on the next line, `depth`
    /// levels in, and a scalar stays on this one. An empty collection has no
    /// lines to write, and is written as `{}` or `[]`: as a bare key it would
    /// read back as null.
    fn nested(&mut self, value: &Value, depth: usize) {
        match value {
            Value::Object(map) if !map.is_empty() => {
                self.out.push('\n');
                self.map(map, depth);
            }
            Value::Array(items) if !items.is_empty() => {
                self.out.push('\n');
                self.sequence(items, depth);
            }
            _ => {
                self.out.push(' ');
                self.scalar_line(value);
            }
        }
    }

    fn entries<'m>(&self, map: &'m Map<String, Value>) -> Vec<(&'m String, &'m Value)> {
        let mut entries: Vec<_> = map.iter().collect();
        if self.options.sort_keys {
            entries.sort_by_key(|(key, _)| *key);
        }
        entries
    }

    fn entry(&mut self, key: &str, value: &Value, depth: usize) {
        self.out
            .push_str(&escape_key(key, self.options.quote_reserved));
        self.out.push(':');
        self.nested(value, depth);
    }

    fn map(&mut self, map: &Map<String, Value>, depth: usize) {
        for (key, value) in self.entries(map) {
            if self.is_full() {
                return;
            }
            self.indent(depth);
            self.entry(key, value, depth + 1);
        }
    }

    fn sequence(&mut self, items: &[Value], depth: usize) {
        for item in items {
            if self.is_full() {
                return;
            }
            self.indent(depth);
            match item {
                Value::Object(map) if !map.is_empty() => {
                    // The dash is padded so that the first key starts in the
                    // column of the rest, one indent in: `-   a: 1` then
                    // `    b: 2` at an indent of 4.
                    self.out.push('-');
                    self.out
                        .push_str(&" ".repeat(self.options.indent.max(2) - 1));
                    self.item_map(map, depth);
                }
                // The dash keeps its space, and the nested sequence starts on
                // the next line.
                Value::Array(items) if !items.is_empty() => {
                    self.out.push_str("- ");
                    self.nested(item, depth + 1);
                }
                _ => {
                    self.out.push_str("- ");
                    self.scalar_line(item);
                }
            }
        }
    }

    /// A map in a sequence: its first pair is on the dash's line.
    fn item_map(&mut self, map: &Map<String, Value>, depth: usize) {
        for (position, (key, value)) in self.entries(map).into_iter().enumerate() {
            if self.is_full() {
                return;
            }
            if position > 0 {
                self.indent(depth + 1);
            }
            self.entry(key, value, depth + 2);
        }
    }

    fn scalar_line(&mut self, value: &Value) {
        match value {
            Value::String(text) if needs_quoting(text, self.options.quote_reserved) => {
                self.out.push_str(&double_quoted(text));
            }
            Value::String(text) => self.out.push_str(text),
            _ => self.out.push_str(&value.to_string()),
        }
        self.out.push('\n');
    }
}

/// `text` in double quotes, escaped so that it reads back as itself.
fn double_quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match escape(c) {
            Some(escaped) => out.push_str(escaped),
            None if is_special(c) => out.push_str(&code_escape(c)),
            None => out.push(c),
        }
    }
    out.push('"');
    out
}

/// How a double-quoted scalar writes `c`, when it cannot be written as it is.
fn escape(c: char) -> Option<&'static str> {
    Some(match c {
        '\\' => "\\\\",
        '"' => "\\\"",
        '\n' => "\\n",
        '\r' => "\\r",
        '\t' => "\\t",
        '\0' => "\\0",
        '\u{85}' => "\\N",
        '\u{2028}' => "\\L",
        '\u{2029}' => "\\P",
        _ => return None,
    })
}

/// A character a YAML reader refuses, or reads as a line break, when it is
/// written as it is: a control character (this takes in U+0085), U+2028, U+2029,
/// the byte order mark and the two noncharacters after it. It is quoted, and
/// written as an escape.
fn is_special(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'
        )
}

/// `c` as `\xNN`, or `\uNNNN` when it is past U+00FF.
fn code_escape(c: char) -> String {
    let code = u32::from(c);
    if code <= 0xFF {
        format!("\\x{code:02X}")
    } else {
        format!("\\u{code:04X}")
    }
}

/// Whether a bare string would not read back as that string. With `reserved`, a
/// string that a YAML reader would read as another type, or as an alias, an
/// anchor or a tag, is quoted too (see [`EmitOptions::quote_reserved`]).
fn needs_quoting(text: &str, reserved: bool) -> bool {
    if text.is_empty()
        || text.contains(['\n', '\r', '\t', '\0', ':', '#'])
        || text.contains(is_special)
    {
        return true;
    }
    // A plain scalar cannot start with an indicator, or with or end in a space:
    // it would read back as a collection, a block scalar or shorter. `&`, `*`
    // and `!` start an anchor, an alias and a tag: the formatter's reader keeps
    // them as text, and it writes them back as they were, so they are quoted
    // only when `reserved`.
    if text.starts_with([
        '[', ']', '{', '}', ',', '|', '>', '\'', '"', '%', '@', '`', '?',
    ]) || text == "-"
        || text.starts_with("- ")
        || text.starts_with(char::is_whitespace)
        || text.ends_with(char::is_whitespace)
    {
        return true;
    }
    // Quote what reads back as a boolean, null or number.
    if matches!(
        text,
        "true" | "false" | "True" | "False" | "TRUE" | "FALSE" | "null" | "Null" | "NULL" | "~"
    ) || text.parse::<f64>().is_ok()
    {
        return true;
    }
    reserved && is_reserved(text)
}

/// Would a YAML reader read `text` as another type, or as an alias, an anchor
/// or a tag? This is what a 1.1 reader (`PyYAML`) or a 1.2 reader makes of a
/// plain scalar beyond `true`, `null` and a decimal number.
fn is_reserved(text: &str) -> bool {
    if text.starts_with(['*', '!', '&']) {
        return true;
    }
    if matches!(
        text,
        "y" | "Y"
            | "yes"
            | "Yes"
            | "YES"
            | "n"
            | "N"
            | "no"
            | "No"
            | "NO"
            | "on"
            | "On"
            | "ON"
            | "off"
            | "Off"
            | "OFF"
            | "<<"
            | "="
    ) {
        return true;
    }
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    matches!(digits, ".inf" | ".Inf" | ".INF" | ".nan" | ".NaN" | ".NAN")
        || is_radix_number(digits)
        || is_underscored_number(digits)
        || is_date(text)
}

/// `0x1F`, `0o17`, `0b101`: a prefix, then digits of its base and underscores.
/// Only underscores count too: `PyYAML` reads `0x_` as a number, then fails on it.
fn is_radix_number(text: &str) -> bool {
    let Some((prefix, digits)) = text.split_at_checked(2) else {
        return false;
    };
    let radix = match prefix {
        "0x" | "0X" => 16,
        "0o" | "0O" => 8,
        "0b" | "0B" => 2,
        _ => return false,
    };
    !digits.is_empty() && digits.chars().all(|c| c == '_' || c.is_digit(radix))
}

/// `1_000`, `1_000.5`, `.1_2`: digits with underscores, which YAML 1.1 reads as
/// a number.
fn is_underscored_number(text: &str) -> bool {
    text.starts_with(|c: char| c == '.' || c.is_ascii_digit())
        && text.contains('_')
        && text.replace('_', "").parse::<f64>().is_ok()
}

/// `2024-01-15`: a date. A timestamp has a `:`, and is quoted for it.
fn is_date(text: &str) -> bool {
    let mut parts = text.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let digits = |part: &str, lengths: std::ops::RangeInclusive<usize>| {
        lengths.contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    digits(year, 4..=4) && digits(month, 1..=2) && digits(day, 1..=2)
}

fn escape_key(key: &str, reserved: bool) -> String {
    const SPECIAL: [char; 19] = [
        ':', '#', '{', '}', '[', ']', ',', '&', '*', '?', '|', '-', '<', '>', '!', '%', '@', '"',
        '\'',
    ];
    if key.contains(SPECIAL) || needs_quoting(key, reserved) {
        double_quoted(key)
    } else {
        key.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn emit(value: &Value, sort_keys: bool) -> String {
        value_to_yaml(
            value,
            &EmitOptions {
                indent: 2,
                sort_keys,
                quote_reserved: true,
            },
        )
        .unwrap()
    }

    #[test]
    fn simple_map() {
        let value = json!({"name": "John", "age": 30});
        assert_eq!(emit(&value, false), "name: John\nage: 30\n");
    }

    #[test]
    fn sorted_keys() {
        let value = json!({"z": 1, "a": 2, "m": 3});
        assert_eq!(emit(&value, true), "a: 2\nm: 3\nz: 1\n");
    }

    #[test]
    fn nested_object() {
        let value = json!({"a": {"b": {"c": 1}}});
        assert_eq!(emit(&value, false), "a:\n  b:\n    c: 1\n");
    }

    #[test]
    fn array() {
        let value = json!({"items": [1, 2, 3]});
        assert_eq!(emit(&value, false), "items:\n  - 1\n  - 2\n  - 3\n");
    }

    /// A list nested `depth` deep with `leaves` ones in the innermost.
    fn deep_list(depth: usize, leaves: usize) -> Value {
        let mut value = Value::Array(vec![Value::from(1); leaves]);
        for _ in 1..depth {
            value = Value::Array(vec![value]);
        }
        value
    }

    fn emitter(options: &EmitOptions) -> Emitter<'_> {
        Emitter {
            out: String::new(),
            options,
        }
    }

    #[test]
    fn output_past_the_limit_is_refused() {
        let options = EmitOptions {
            indent: 16,
            sort_keys: false,
            quote_reserved: true,
        };
        let value = deep_list(120, 40_000);
        assert_eq!(value_to_yaml(&value, &options), Err(limits::too_large()));
    }

    /// The writing stops, and does not build the whole text to find it too big:
    /// each leaf here is about 2 KB, and the text is not more than the limit
    /// and the line that passed it.
    #[test]
    fn writing_stops_once_the_text_passes_the_limit() {
        let options = EmitOptions {
            indent: 16,
            sort_keys: false,
            quote_reserved: true,
        };
        for value in [
            deep_list(120, 40_000),
            Value::Array(vec![deep_list(120, 40_000); 4]),
            Value::Object(
                (0..4)
                    .map(|at| (format!("k{at}"), deep_list(120, 40_000)))
                    .collect(),
            ),
            Value::Array(vec![Value::Object(
                (0..4)
                    .map(|at| (format!("k{at}"), deep_list(120, 40_000)))
                    .collect(),
            )]),
        ] {
            let mut emitter = emitter(&options);
            emitter.value(&value);
            assert!(emitter.is_full());
            assert!(emitter.out.len() < limits::MAX_OUTPUT_BYTES + 4096);
        }
    }

    #[test]
    fn a_text_at_the_limit_is_not_full() {
        let options = EmitOptions {
            indent: 2,
            sort_keys: false,
            quote_reserved: true,
        };
        let mut emitter = emitter(&options);
        emitter.out = "x".repeat(limits::MAX_OUTPUT_BYTES);
        assert!(!emitter.is_full());
        emitter.out.push('x');
        assert!(emitter.is_full());
    }

    #[test]
    fn unicode() {
        let value = json!({"emoji": "🎉", "cjk": "日本語"});
        assert_eq!(emit(&value, false), "emoji: 🎉\ncjk: 日本語\n");
    }
}
