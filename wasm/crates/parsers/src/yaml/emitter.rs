use serde_json::Value;

pub struct EmitOptions {
    pub indent: usize,
    pub sort_keys: bool,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            indent: 2,
            sort_keys: false,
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
                out.push_str(&yaml_escape_key(key));
                out.push(':');
                match val {
                    Value::Object(_) | Value::Array(_) if is_block(val) => {
                        emit_value(val, out, depth + 1, opts, false);
                    }
                    _ => {
                        out.push(' ');
                        emit_scalar(val, out);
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
                        emit_scalar(item, out);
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
                    _ => emit_scalar(value, out),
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
            out.push_str(&yaml_escape_key(key));
            out.push(':');
            let val = &map[*key];
            match val {
                Value::Object(_) | Value::Array(_) if is_block(val) => {
                    emit_value(val, out, depth + 2, opts, false);
                }
                _ => {
                    out.push(' ');
                    emit_scalar(val, out);
                    out.push('\n');
                }
            }
        }
    }
}

fn emit_scalar(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => {
            if needs_quoting(s) {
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
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn needs_quoting(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    if s.contains(['\n', '\r', '\t', '\0', ':', '#']) {
        return true;
    }
    // A plain scalar cannot start with an indicator, or with or end in a
    // space: it would read back as a collection, a block scalar or shorter.
    // `&`, `*` and `!` are left plain: the reader keeps a scalar's anchor,
    // alias or tag as its text, and the formatter writes it back as one.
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
    matches!(
        s,
        "true" | "false" | "True" | "False" | "TRUE" | "FALSE" | "null" | "Null" | "NULL" | "~"
    ) || s.parse::<f64>().is_ok()
}

fn yaml_escape_key(key: &str) -> String {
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
        || needs_quoting(key)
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
        let result = value_to_yaml(&val, &EmitOptions { indent: 2, sort_keys: true });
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
