//! Writes a JSON value as block YAML.

use serde_json::{Map, Value};

use crate::limits;

pub(super) struct EmitOptions {
    pub(super) indent: usize,
    pub(super) sort_keys: bool,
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
            Value::Object(map) => self.map(map, 0),
            Value::Array(items) => self.sequence(items, 0),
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
    /// levels in, and a scalar stays on this one.
    fn nested(&mut self, value: &Value, depth: usize) {
        match value {
            Value::Object(map) => {
                self.out.push('\n');
                self.map(map, depth);
            }
            Value::Array(items) => {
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
        self.out.push_str(&escape_key(key));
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
            self.out.push_str("- ");
            match item {
                Value::Object(map) => self.item_map(map, depth),
                // The dash keeps its space, and the nested sequence starts on
                // the next line.
                Value::Array(_) => self.nested(item, depth + 1),
                _ => self.scalar_line(item),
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
            Value::String(text) if needs_quoting(text) => {
                let escaped = text
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('\n', "\\n");
                self.out.push('"');
                self.out.push_str(&escaped);
                self.out.push('"');
            }
            Value::String(text) => self.out.push_str(text),
            _ => self.out.push_str(&value.to_string()),
        }
        self.out.push('\n');
    }
}

/// Whether a bare string would not read back as that string.
fn needs_quoting(text: &str) -> bool {
    text.is_empty()
        || text.contains(['\n', ':', '#'])
        || matches!(
            text,
            "true" | "false" | "True" | "False" | "TRUE" | "FALSE" | "null" | "Null" | "NULL" | "~"
        )
        || text.parse::<f64>().is_ok()
}

fn escape_key(key: &str) -> String {
    const SPECIAL: [char; 17] = [
        ':', '#', '{', '}', '[', ']', ',', '&', '*', '?', '|', '-', '<', '>', '!', '%', '@',
    ];
    if key.is_empty() || key.contains(SPECIAL) {
        format!("\"{}\"", key.replace('"', "\\\""))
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
