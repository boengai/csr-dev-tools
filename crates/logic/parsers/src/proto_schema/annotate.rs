//! A sample message as the page shows it: pretty-printed like `serde_json`
//! does, with a `// A | B | C` hint after every value whose field is an enum.
//! The hints make it invalid JSON, so it is for display only.

use std::collections::HashMap;

use serde_json::Value;

use super::types::{ProtobufEnumInfo, ProtobufFieldInfo, ProtobufMessageInfo, ProtobufSchemaInfo};
use super::{flat_enums, flat_messages};
use crate::limits;

/// The types a field can resolve to, by full name. Where two have the same full
/// name the later one is kept, as a `Map` built from the list keeps it.
struct Types<'a> {
    enums: HashMap<&'a str, &'a ProtobufEnumInfo>,
    messages: HashMap<&'a str, &'a ProtobufMessageInfo>,
}

impl<'a> Types<'a> {
    fn of(schema: &'a ProtobufSchemaInfo) -> Self {
        Self {
            enums: flat_enums(&schema.messages, &schema.enums)
                .into_iter()
                .map(|info| (info.full_name.as_str(), info))
                .collect(),
            messages: flat_messages(&schema.messages)
                .into_iter()
                .map(|info| (info.full_name.as_str(), info))
                .collect(),
        }
    }

    /// The hint of a field whose type is an enum: its value names, in order.
    fn hint(&self, field: &ProtobufFieldInfo) -> Option<String> {
        if field.resolved_kind != "enum" {
            return None;
        }
        let info = self.enums.get(field.resolved_type_name.as_deref()?)?;
        let names: Vec<&str> = info.values.keys().map(String::as_str).collect();
        Some(names.join(" | "))
    }

    /// The message a message-typed field holds.
    fn message(&self, field: &ProtobufFieldInfo) -> Option<&'a ProtobufMessageInfo> {
        if field.resolved_kind != "message" {
            return None;
        }
        self.messages
            .get(field.resolved_type_name.as_deref()?)
            .copied()
    }
}

/// `json`, the sample of `message`, with the hints. The text stops with
/// `Output is too large` as soon as it is past the output limit. `json` is
/// nested no deeper than a sample is (128 messages, each an object in an array),
/// so writing it does not run the stack out.
pub(super) fn annotate(
    json: &Value,
    message: &ProtobufMessageInfo,
    schema: &ProtobufSchemaInfo,
) -> Result<String, String> {
    let mut writer = Writer {
        text: String::new(),
        types: Types::of(schema),
    };
    writer.value(json, Some(message), 0)?;
    Ok(writer.text)
}

struct Writer<'a> {
    text: String,
    types: Types<'a>,
}

impl Writer<'_> {
    /// Writes `text`, unless that takes the output past the limit: then nothing is
    /// written, so a refused write never grows the buffer.
    fn push(&mut self, text: &str) -> Result<(), String> {
        limits::check_output(self.text.len().saturating_add(text.len()))?;
        self.text.push_str(text);
        Ok(())
    }

    fn indent(&mut self, depth: usize) -> Result<(), String> {
        self.push(&"  ".repeat(depth))
    }

    /// `value` at `depth`, which `message` is the type of, if it is one.
    fn value(
        &mut self,
        value: &Value,
        message: Option<&ProtobufMessageInfo>,
        depth: usize,
    ) -> Result<(), String> {
        match value {
            Value::Array(items) if !items.is_empty() => {
                self.push("[\n")?;
                for (place, item) in items.iter().enumerate() {
                    self.indent(depth + 1)?;
                    self.value(item, message, depth + 1)?;
                    self.push(if place + 1 < items.len() { ",\n" } else { "\n" })?;
                }
                self.indent(depth)?;
                self.push("]")
            }
            Value::Object(fields) if !fields.is_empty() => {
                self.push("{\n")?;
                // The first field of a name, as a search of the list finds it.
                let mut by_name: HashMap<&str, &ProtobufFieldInfo> = HashMap::new();
                for field in message.into_iter().flat_map(|m| &m.fields) {
                    by_name.entry(field.name.as_str()).or_insert(field);
                }
                for (place, (key, field_value)) in fields.iter().enumerate() {
                    let field = by_name.get(key.as_str()).copied();
                    self.indent(depth + 1)?;
                    self.field(
                        key,
                        field_value,
                        field,
                        place + 1 == fields.len(),
                        depth + 1,
                    )?;
                }
                self.indent(depth)?;
                self.push("}")
            }
            Value::Array(_) => self.push("[]"),
            Value::Object(_) => self.push("{}"),
            scalar => self.push(&scalar.to_string()),
        }
    }

    /// `"key": value`, then its comma unless it is `last`, then its hint, and
    /// the end of the line.
    fn field(
        &mut self,
        key: &str,
        value: &Value,
        field: Option<&ProtobufFieldInfo>,
        last: bool,
        depth: usize,
    ) -> Result<(), String> {
        self.push(&Value::from(key).to_string())?;
        self.push(": ")?;
        let plain = field.filter(|f| !f.is_map);
        let hint = plain.and_then(|f| self.types.hint(f));
        let comma = if last { "" } else { "," };
        match (&hint, value) {
            // Every element of a repeated enum has the hint.
            (Some(hint), Value::Array(items)) if !items.is_empty() => {
                self.push("[\n")?;
                for (place, item) in items.iter().enumerate() {
                    self.indent(depth + 1)?;
                    let element_comma = if place + 1 < items.len() { "," } else { "" };
                    self.push(&format!("{item}{element_comma} // {hint}\n"))?;
                }
                self.indent(depth)?;
                self.push(&format!("]{comma}\n"))
            }
            _ => {
                let nested = plain.and_then(|f| self.types.message(f));
                self.value(value, nested, depth)?;
                match (&hint, value) {
                    (Some(hint), Value::String(_)) => self.push(&format!("{comma} // {hint}\n")),
                    _ => self.push(&format!("{comma}\n")),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::proto_schema::parse;

    const SOURCE: &str = "enum E { A = 0; B = 1; }
        message Inner { E e = 1; string s = 2; }
        message M { repeated E es = 1; repeated Inner inners = 2; E one = 3; Inner inner = 4; map<string, E> m = 5; }";

    /// The view of `value`, as the sample of message `M`.
    fn view(value: &Value) -> Result<String, String> {
        let schema = parse(SOURCE)?;
        annotate(value, &schema.messages[1], &schema)
    }

    #[test]
    fn every_element_of_a_repeated_enum_has_the_hint_and_all_but_the_last_a_comma() {
        let shown = view(&json!({"es": ["A", "B"], "one": "A"})).unwrap();
        assert_eq!(
            shown,
            "{\n  \"es\": [\n    \"A\", // A | B\n    \"B\" // A | B\n  ],\n  \"one\": \"A\" // A | B\n}"
        );
    }

    #[test]
    fn a_repeated_enum_that_is_not_last_has_its_comma_after_the_bracket() {
        let shown = view(&json!({"es": ["A"], "one": "B"})).unwrap();
        assert!(shown.contains("  ],\n"), "{shown}");
    }

    #[test]
    fn an_empty_array_or_object_has_no_hint() {
        let shown = view(&json!({"es": [], "inners": [], "inner": {}, "m": {}})).unwrap();
        assert_eq!(
            shown,
            "{\n  \"es\": [],\n  \"inners\": [],\n  \"inner\": {},\n  \"m\": {}\n}"
        );
    }

    #[test]
    fn an_array_of_messages_has_the_hints_of_its_fields() {
        let shown = view(&json!({"inners": [{"e": "A", "s": ""}, {"e": "B", "s": ""}]})).unwrap();
        assert_eq!(
            shown,
            "{\n  \"inners\": [\n    {\n      \"e\": \"A\", // A | B\n      \"s\": \"\"\n    },\n    {\n      \"e\": \"B\", // A | B\n      \"s\": \"\"\n    }\n  ]\n}"
        );
    }

    #[test]
    fn a_map_of_an_enum_has_no_hint() {
        let shown = view(&json!({"m": {"k": "A"}})).unwrap();
        assert_eq!(shown, "{\n  \"m\": {\n    \"k\": \"A\"\n  }\n}");
    }

    #[test]
    fn a_key_that_is_no_field_has_no_hint() {
        let shown = view(&json!({"other": "A", "one": 7})).unwrap();
        assert_eq!(shown, "{\n  \"other\": \"A\",\n  \"one\": 7\n}");
    }

    #[test]
    fn a_field_of_a_type_the_schema_lacks_has_no_hint() {
        let schema = parse("message M { Missing a = 1; }").unwrap();
        let shown = annotate(&json!({"a": "X"}), &schema.messages[0], &schema).unwrap();
        assert_eq!(shown, "{\n  \"a\": \"X\"\n}");
    }

    #[test]
    fn a_scalar_is_written_as_json() {
        assert_eq!(view(&json!("a\"b")).unwrap(), "\"a\\\"b\"");
        assert_eq!(view(&json!(null)).unwrap(), "null");
    }

    #[test]
    fn text_past_the_output_limit_is_an_error() {
        let huge = Value::String("x".repeat(64 * 1024 * 1024 + 1));
        assert_eq!(
            view(&huge),
            Err("Output is too large (more than 64 MiB)".to_string())
        );
    }

    #[test]
    fn the_first_field_of_a_name_decides_the_hint() {
        let schema = parse("enum E { A = 0; } message M { string x = 1; E x = 2; }").unwrap();
        let shown = annotate(&json!({"x": "A"}), &schema.messages[0], &schema).unwrap();
        assert_eq!(shown, "{\n  \"x\": \"A\"\n}");
    }

    #[test]
    fn a_wide_message_is_written_in_linear_time_not_a_search_per_key() {
        let fields = (0..30_000)
            .map(|i| format!("string f{i} = {}; ", i + 1))
            .collect::<Vec<String>>()
            .concat();
        let schema = parse(&format!("message M {{ {fields} }}")).unwrap();
        let value: Value = schema.messages[0]
            .fields
            .iter()
            .map(|field| (field.name.clone(), Value::from("")))
            .collect();
        let shown = annotate(&value, &schema.messages[0], &schema).unwrap();
        assert!(shown.starts_with("{\n  \"f0\": \"\","));
    }

    #[test]
    fn a_refused_write_leaves_the_text_as_it_was() {
        let empty = parse("").unwrap();
        let mut writer = Writer {
            text: "x".repeat(64 * 1024 * 1024),
            types: Types::of(&empty),
        };
        assert_eq!(writer.push(""), Ok(()));
        assert!(writer.push("y").is_err());
        assert_eq!(writer.text.len(), 64 * 1024 * 1024);
    }
}
