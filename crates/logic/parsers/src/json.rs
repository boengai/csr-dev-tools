//! The JSON that the converters read and write, and the numbers that XML, TOML
//! and YAML text holds.

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Number, Value};

use crate::limits;

/// Parses JSON that the user typed.
pub(crate) fn parse_document(input: &str) -> Result<Value, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }
    serde_json::from_str(trimmed).map_err(|e| e.to_string())
}

/// A buffer that refuses a write which would take it past the output limit, so
/// a document is never built in full before it is found too large.
#[derive(Default)]
struct BoundedBuf {
    bytes: Vec<u8>,
    refused: bool,
}

impl std::io::Write for BoundedBuf {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len() + data.len() > limits::MAX_OUTPUT_BYTES {
            self.refused = true;
            return Err(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "output limit",
            ));
        }
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// `value` as pretty-printed JSON, indented by `indent`. It stops with
/// `limits::too_large` as soon as the text passes the output limit.
pub(crate) fn to_pretty_with<T: Serialize>(value: &T, indent: &str) -> Result<String, String> {
    let formatter = PrettyFormatter::with_indent(indent.as_bytes());
    let mut buf = BoundedBuf::default();
    match value.serialize(&mut Serializer::with_formatter(&mut buf, formatter)) {
        Ok(()) => String::from_utf8(buf.bytes).map_err(|e| e.to_string()),
        Err(_) if buf.refused => Err(limits::too_large()),
        Err(e) => Err(e.to_string()),
    }
}

/// `value` as JSON pretty-printed with two spaces, as `serde_json::to_string_pretty`.
pub(crate) fn to_pretty<T: Serialize>(value: &T) -> Result<String, String> {
    to_pretty_with(value, "  ")
}

/// `text` as an integer, or else as a finite float.
pub(crate) fn number(text: &str) -> Option<Value> {
    if let Ok(integer) = text.parse::<i64>() {
        return Some(integer.into());
    }
    let float = text.parse::<f64>().ok()?;
    Number::from_f64(float).map(Value::Number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pretty_output_is_what_serde_json_writes() {
        let value =
            json!({"a": [1, 2.5, "x\"y", null, true, {}, []], "b": {"c": {"d": "é"}}, "e": []});
        assert_eq!(
            to_pretty(&value).unwrap(),
            serde_json::to_string_pretty(&value).unwrap()
        );
        assert_eq!(to_pretty(&json!(null)).unwrap(), "null");
        assert_eq!(
            to_pretty_with(&value, "    ")
                .unwrap()
                .lines()
                .nth(1)
                .unwrap(),
            "    \"a\": ["
        );
    }

    #[test]
    fn pretty_output_just_under_the_limit_is_written_and_just_over_is_not() {
        let limit = limits::MAX_OUTPUT_BYTES;
        // 63 strings of just under 1 MiB, each with its indent, quotes, comma and newline.
        let item = 1 << 20;
        let mut value = json!(vec!["x".repeat(item - 8); 63]);
        let used = to_pretty(&value).unwrap().len();
        assert!(used < limit && limit - used < 2 * item);
        // Grow one string until the text is exactly at the limit, then one over.
        let slack = limit - used;
        value[0] = json!("x".repeat(item - 8 + slack));
        assert_eq!(to_pretty(&value).unwrap().len(), limit);
        value[0] = json!("x".repeat(item - 8 + slack + 1));
        assert_eq!(to_pretty(&value), Err(limits::too_large()));
    }

    #[test]
    fn a_failing_serialization_is_not_reported_as_too_large() {
        struct Fails;
        impl Serialize for Fails {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("nope"))
            }
        }
        assert_eq!(to_pretty(&Fails), Err("nope".to_string()));
    }
}
