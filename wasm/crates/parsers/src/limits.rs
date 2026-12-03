//! Bounds on user-controlled input, so a parser returns an error instead of
//! overflowing the stack or allocating without limit.

/// How many levels of nesting a parser follows. This is the limit `serde_json`
/// applies to JSON it parses, so every format here accepts the same depth.
pub const MAX_DEPTH: usize = 128;

/// How many bytes of output a converter writes before it stops, in MiB. A key
/// is written twice for each item of an array under it (`json_to_xml`), and a
/// leaf is indented by its depth (every converter that writes JSON), so a small
/// document can ask for output many times its size.
pub const MAX_OUTPUT_MIB: usize = 64;

const MAX_OUTPUT_BYTES: usize = MAX_OUTPUT_MIB * 1024 * 1024;

/// The widest indent `yaml_to_json` and `format_yaml` accept, in spaces.
pub const MAX_INDENT: u32 = 16;

pub fn too_deep() -> String {
    format!("Nesting is too deep (more than {MAX_DEPTH} levels)")
}

pub fn check_depth(depth: usize) -> Result<(), String> {
    if depth > MAX_DEPTH {
        Err(too_deep())
    } else {
        Ok(())
    }
}

pub fn check_indent(indent: u32) -> Result<(), String> {
    if indent > MAX_INDENT {
        Err(format!(
            "Indent must be between 0 and {MAX_INDENT} spaces, got {indent}"
        ))
    } else {
        Ok(())
    }
}

pub fn too_large() -> String {
    format!("Output is too large (more than {MAX_OUTPUT_MIB} MiB)")
}

/// `written` bytes of output so far: an error once it is more than the limit.
pub fn check_output(written: usize) -> Result<(), String> {
    if written > MAX_OUTPUT_BYTES {
        Err(too_large())
    } else {
        Ok(())
    }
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
        if self.bytes.len() + data.len() > MAX_OUTPUT_BYTES {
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
/// `too_large` as soon as the text passes the output limit.
pub fn to_pretty_with<T: serde::Serialize>(value: &T, indent: &str) -> Result<String, String> {
    let formatter = serde_json::ser::PrettyFormatter::with_indent(indent.as_bytes());
    let mut buf = BoundedBuf::default();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    match value.serialize(&mut ser) {
        Ok(()) => String::from_utf8(buf.bytes).map_err(|e| e.to_string()),
        Err(_) if buf.refused => Err(too_large()),
        Err(e) => Err(e.to_string()),
    }
}

/// `value` as JSON pretty-printed with two spaces, as `serde_json::to_string_pretty`.
pub fn to_pretty<T: serde::Serialize>(value: &T) -> Result<String, String> {
    to_pretty_with(value, "  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn output_up_to_the_limit_is_fine() {
        assert_eq!(check_output(0), Ok(()));
        assert_eq!(check_output(64 * 1024 * 1024), Ok(()));
        assert_eq!(
            check_output(64 * 1024 * 1024 + 1),
            Err("Output is too large (more than 64 MiB)".to_string())
        );
    }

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

    /// An array of `n` strings of `len` bytes: `n * (len + 6)` bytes written
    /// with two-space indent at depth 1 (4 spaces, two quotes, a comma, a
    /// newline), minus the last comma, plus `[\n` and `\n]`.
    fn strings(n: usize, len: usize) -> serde_json::Value {
        json!(vec!["x".repeat(len); n])
    }

    #[test]
    fn pretty_output_just_under_the_limit_is_written_and_just_over_is_not() {
        let limit = MAX_OUTPUT_BYTES;
        // 1 MiB items of 1_048_570 bytes + 4 indent + 2 quotes + comma + newline.
        let n = 63;
        let item = 1 << 20;
        let mut value = strings(n, item - 8);
        let used = to_pretty(&value).unwrap().len();
        assert!(used < limit && limit - used < 2 * item);
        // Grow one string until the text is exactly at the limit, then one over.
        let slack = limit - used;
        let first = value.as_array_mut().unwrap().first_mut().unwrap();
        *first = json!("x".repeat(item - 8 + slack));
        assert_eq!(to_pretty(&value).unwrap().len(), limit);
        let first = value.as_array_mut().unwrap().first_mut().unwrap();
        *first = json!("x".repeat(item - 8 + slack + 1));
        assert_eq!(to_pretty(&value), Err(too_large()));
    }

    #[test]
    fn a_failing_serialization_is_not_reported_as_too_large() {
        struct Fails;
        impl serde::Serialize for Fails {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("nope"))
            }
        }
        assert_eq!(to_pretty(&Fails), Err("nope".to_string()));
    }
}
