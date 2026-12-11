use serde_json::Value;

pub struct EmitOptions {
    pub indent: usize,
    pub sort_keys: bool,
    /// Quote a string (and a key) that a YAML 1.1 or 1.2 reader would read as
    /// something else: `yes`, `on`, `0x1F`, `1_000`, `2024-01-15`, `.inf`,
    /// `<<`, or one that starts with `*`, `!` or `&`. On for JSON -> YAML,
    /// where every string is a string. Off for the YAML Formatter: its reader
    /// cannot tell a plain `on:` or `yes` from a quoted one, and a plain scalar
    /// must be written back plain, or a 1.1 reader would read `on:` as `true`.
    pub quote_reserved: bool,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            indent: 2,
            sort_keys: false,
            quote_reserved: true,
        }
    }
}

pub fn value_to_yaml(value: &Value, options: &EmitOptions) -> String {
    let mut output = String::new();
    emit_value(value, &mut output, 0, options, true);
    output
}

fn emit_value(value: &Value, out: &mut String, depth: usize, opts: &EmitOptions, top_level: bool) {
    match value {
        Value::Object(map) if !map.is_empty() => {
            let keys: Vec<&String> = if opts.sort_keys {
                let mut ks: Vec<&String> = map.keys().collect();
                ks.sort();
                ks
            } else {
                map.keys().collect()
            };

            if !top_level {
                out.push('\n');
            }
            let indent_str = " ".repeat(depth * opts.indent);
            for key in keys {
                let val = &map[key];
                out.push_str(&indent_str);
                out.push_str(&yaml_escape_key(key, opts.quote_reserved));
                out.push(':');
                match val {
                    Value::Object(_) | Value::Array(_) if is_block(val) => {
                        emit_value(val, out, depth + 1, opts, false);
                    }
                    _ => {
                        out.push(' ');
                        emit_scalar(val, out, opts.quote_reserved);
                        out.push('\n');
                    }
                }
            }
        }
        Value::Array(arr) if !arr.is_empty() => {
            if !top_level {
                out.push('\n');
            }
            let indent_str = " ".repeat(depth * opts.indent);
            for item in arr {
                out.push_str(&indent_str);
                match item {
                    Value::Object(_) if is_block(item) => {
                        // Inline the first key, indent rest. The dash is padded
                        // so the first key starts in the rest's column, one
                        // indent in: `-   a: 1` then `    b: 2` at indent 4.
                        out.push('-');
                        out.push_str(&" ".repeat(opts.indent.max(2) - 1));
                        emit_inline_map(item, out, depth, opts);
                    }
                    Value::Array(_) if is_block(item) => {
                        out.push_str("- ");
                        emit_value(item, out, depth + 1, opts, false);
                    }
                    _ => {
                        out.push_str("- ");
                        emit_scalar(item, out, opts.quote_reserved);
                        out.push('\n');
                    }
                }
            }
        }
        _ => {
            if top_level {
                // At the start of a line, `---` and `...` are document markers.
                match value {
                    Value::String(text) if text.starts_with("---") || text.starts_with("...") => {
                        out.push_str(&double_quoted(text));
                    }
                    _ => emit_scalar(value, out, opts.quote_reserved),
                }
                out.push('\n');
            }
        }
    }
}

/// Is `value` written as an indented block? An empty list or map is not: it has
/// no lines to write, so it is written inline as `[]` or `{}`, or it would read
/// back as null.
fn is_block(value: &Value) -> bool {
    match value {
        Value::Object(map) => !map.is_empty(),
        Value::Array(arr) => !arr.is_empty(),
        _ => false,
    }
}

fn emit_inline_map(value: &Value, out: &mut String, depth: usize, opts: &EmitOptions) {
    if let Value::Object(map) = value {
        let keys: Vec<&String> = if opts.sort_keys {
            let mut ks: Vec<&String> = map.keys().collect();
            ks.sort();
            ks
        } else {
            map.keys().collect()
        };

        let indent_str = " ".repeat((depth + 1) * opts.indent);
        for (i, key) in keys.iter().enumerate() {
            if i > 0 {
                out.push_str(&indent_str);
            }
            out.push_str(&yaml_escape_key(key, opts.quote_reserved));
            out.push(':');
            let val = &map[*key];
            match val {
                Value::Object(_) | Value::Array(_) if is_block(val) => {
                    emit_value(val, out, depth + 2, opts, false);
                }
                _ => {
                    out.push(' ');
                    emit_scalar(val, out, opts.quote_reserved);
                    out.push('\n');
                }
            }
        }
    }
}

fn emit_scalar(value: &Value, out: &mut String, reserved: bool) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => {
            if needs_quoting(s, reserved) {
                out.push_str(&double_quoted(s));
            } else {
                out.push_str(s);
            }
        }
        _ => out.push_str(&serde_json::to_string(value).unwrap_or_default()),
    }
}

/// `s` in double quotes, escaped so it reads back as itself.
fn double_quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            '\u{85}' => out.push_str("\\N"),
            '\u{2028}' => out.push_str("\\L"),
            '\u{2029}' => out.push_str("\\P"),
            _ if is_special(c) && (c as u32) <= 0xFF => {
                out.push_str(&format!("\\x{:02X}", c as u32));
            }
            _ if is_special(c) => out.push_str(&format!("\\u{:04X}", c as u32)),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A character a YAML reader refuses, or reads as a line break, when it is
/// written as it is: a control character (this takes in U+0085), U+2028, U+2029
/// the byte order mark and the two noncharacters after it. It is quoted and written as an escape.
fn is_special(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}')
}

fn needs_quoting(s: &str, reserved: bool) -> bool {
    if s.is_empty() {
        return true;
    }
    if s.contains(['\n', '\r', '\t', '\0', ':', '#']) || s.contains(is_special) {
        return true;
    }
    // A plain scalar cannot start with an indicator, or with or end in a
    // space: it would read back as a collection, a block scalar or shorter.
    // `&`, `*` and `!` start an anchor, an alias and a tag: the formatter's
    // reader keeps them as text, and it writes them back as they were, so they
    // are quoted only when `reserved`.
    if s.starts_with([
        '[', ']', '{', '}', ',', '|', '>', '\'', '"', '%', '@', '`', '?',
    ]) || s == "-"
        || s.starts_with("- ")
        || s.starts_with(char::is_whitespace)
        || s.ends_with(char::is_whitespace)
    {
        return true;
    }
    // Quote if it looks like a boolean, null, or number
    if matches!(
        s,
        "true" | "false" | "True" | "False" | "TRUE" | "FALSE" | "null" | "Null" | "NULL" | "~"
    ) || s.parse::<f64>().is_ok()
    {
        return true;
    }
    reserved && is_reserved(s)
}

/// Would a YAML reader read `s` as another type, or as an alias, an anchor or a
/// tag? This is what a 1.1 reader (PyYAML) or a 1.2 reader makes of a plain
/// scalar beyond `true`, `null` and a decimal number.
fn is_reserved(s: &str) -> bool {
    if s.starts_with(['*', '!', '&']) {
        return true;
    }
    if matches!(
        s,
        "y" | "Y" | "yes" | "Yes" | "YES" | "n" | "N" | "no" | "No" | "NO" | "on" | "On" | "ON"
            | "off" | "Off" | "OFF" | "<<" | "="
    ) {
        return true;
    }
    let digits = s.strip_prefix(['-', '+']).unwrap_or(s);
    matches!(
        digits,
        ".inf" | ".Inf" | ".INF" | ".nan" | ".NaN" | ".NAN"
    ) || is_radix_number(digits)
        || is_underscored_number(digits)
        || is_date(s)
}

/// `0x1F`, `0o17`, `0b101`: a prefix, then digits of its base and underscores.
/// Only underscores count too: PyYAML reads `0x_` as a number, then fails on it.
fn is_radix_number(s: &str) -> bool {
    let Some((prefix, digits)) = s.split_at_checked(2) else {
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

/// `1_000`, `1_000.5`, `.1_2`: digits with underscores, which YAML 1.1 reads as a number.
fn is_underscored_number(s: &str) -> bool {
    s.starts_with(|c: char| c == '.' || c.is_ascii_digit())
        && s.contains('_')
        && s.replace('_', "").parse::<f64>().is_ok()
}

/// `2024-01-15`: a date. A timestamp has a `:`, and is quoted for it.
fn is_date(s: &str) -> bool {
    let mut parts = s.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let digits = |part: &str, lengths: std::ops::RangeInclusive<usize>| {
        lengths.contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit())
    };
    digits(year, 4..=4) && digits(month, 1..=2) && digits(day, 1..=2)
}

fn yaml_escape_key(key: &str, reserved: bool) -> String {
    if key.contains(':')
        || key.contains('#')
        || key.contains('{')
        || key.contains('}')
        || key.contains('[')
        || key.contains(']')
        || key.contains(',')
        || key.contains('&')
        || key.contains('*')
        || key.contains('?')
        || key.contains('|')
        || key.contains('-')
        || key.contains('<')
        || key.contains('>')
        || key.contains('!')
        || key.contains('%')
        || key.contains('@')
        || key.contains('"')
        || key.contains('\'')
        || needs_quoting(key, reserved)
    {
        double_quoted(key)
    } else {
        key.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn simple_map() {
        let val = json!({"name": "John", "age": 30});
        let result = value_to_yaml(&val, &EmitOptions::default());
        assert!(result.contains("name: John"));
        assert!(result.contains("age: 30"));
    }

    #[test]
    fn sorted_keys() {
        let val = json!({"z": 1, "a": 2, "m": 3});
        let result = value_to_yaml(&val, &EmitOptions { indent: 2, sort_keys: true, quote_reserved: true });
        let lines: Vec<&str> = result.trim().split('\n').collect();
        assert_eq!(lines[0], "a: 2");
        assert_eq!(lines[1], "m: 3");
        assert_eq!(lines[2], "z: 1");
    }

    #[test]
    fn nested_object() {
        let val = json!({"a": {"b": {"c": 1}}});
        let result = value_to_yaml(&val, &EmitOptions::default());
        assert!(result.contains("a:"));
        assert!(result.contains("  b:"));
        assert!(result.contains("    c: 1"));
    }

    #[test]
    fn array() {
        let val = json!({"items": [1, 2, 3]});
        let result = value_to_yaml(&val, &EmitOptions::default());
        assert!(result.contains("items:"));
        assert!(result.contains("  - 1"));
    }

    #[test]
    fn unicode() {
        let val = json!({"emoji": "🎉", "cjk": "日本語"});
        let result = value_to_yaml(&val, &EmitOptions::default());
        assert!(result.contains("🎉"));
        assert!(result.contains("日本語"));
    }
}
