//! Sorting object keys and array items at every depth, to compare two documents.

use serde_json::Value;

pub fn deep_sort_json(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    serde_json::to_string(&sorted(&value)?).map_err(|e| e.to_string())
}

pub fn get_json_diff_error(input: &str, label: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(_) => None,
        Err(e) => Some(format!("{label} JSON is invalid: {e}")),
    }
}

/// The sorted value, with no limit on the work.
fn sorted(value: &Value) -> Result<Value, String> {
    let mut work = u64::MAX;
    sort_value(value, &mut work).map_err(|OutOfWork| "sorting ran out of room".to_owned())
}

/// The sort wrote more item text than it was given room for.
struct OutOfWork;

/// `value` with its object keys and array items sorted. `work` is the bytes
/// of item text the sort may still write, and each byte written takes one. It
/// is a `u64` so that the sort with no limit is not limited by the 4 GiB a
/// `usize` holds in wasm32.
fn sort_value(value: &Value, work: &mut u64) -> Result<Value, OutOfWork> {
    match value {
        Value::Object(map) => {
            let mut sorted: serde_json::Map<String, Value> = serde_json::Map::new();
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                sorted.insert(key.clone(), sort_value(&map[key], work)?);
            }
            Ok(Value::Object(sorted))
        }
        Value::Array(arr) => {
            let mut items = Vec::with_capacity(arr.len());
            for item in arr {
                items.push(sort_value(item, work)?);
            }
            // One item has nothing to be sorted against, so its text is not
            // written.
            if items.len() > 1 {
                // Each item's text is written once, not once per comparison:
                // an array nested a hundred levels deep would otherwise write
                // the text of the one below it again for every comparison at
                // every level. It costs the texts of one array's items at a
                // time, which are no more than the array's own size.
                let mut keyed = Vec::with_capacity(items.len());
                for item in items {
                    keyed.push((text_within(&item, work)?, item));
                }
                keyed.sort_by(|a, b| a.0.cmp(&b.0));
                items = keyed.into_iter().map(|(_, item)| item).collect();
            }
            Ok(Value::Array(items))
        }
        _ => Ok(value.clone()),
    }
}

/// The text of `item`, unless it is more than `work` bytes: the text is
/// refused as it is written, so no more than `work` bytes of it are.
fn text_within(item: &Value, work: &mut u64) -> Result<Vec<u8>, OutOfWork> {
    let mut text = Capped {
        bytes: Vec::new(),
        room: usize::try_from(*work).unwrap_or(usize::MAX),
    };
    serde_json::to_writer(&mut text, item).map_err(|_| OutOfWork)?;
    *work = work.saturating_sub(u64::try_from(text.bytes.len()).unwrap_or(u64::MAX));
    Ok(text.bytes)
}

pub fn normalize_json(input: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&sorted(&parsed)?).map_err(|e| e.to_string())
}

/// Why [`normalize_json_within`] gave no text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizeError {
    /// The input is not JSON: the reader's words, as [`normalize_json`] has them.
    Invalid(String),
    /// The text would be longer than the bytes allowed.
    TooLong,
    /// Sorting the arrays would write more than eight times the bytes allowed
    /// of item text.
    TooMuchWork,
}

/// How many bytes of item text sorting may write for each byte of text that
/// `normalize_json_within` allows: an item's text is written once at each
/// level of arrays above it, so a long text in arrays nested 127 deep is
/// written 127 times. Eight lets a document be nested eight levels deep at
/// its full length, or deeper when it is shorter.
const WORK_PER_BYTE: u64 = 8;

/// [`normalize_json`], unless its text would be longer than `max_len` bytes:
/// two spaces of indent for each of 128 levels make a text many times the
/// length of the input, so it is refused as it is written, not after it has
/// filled the memory. Sorting the arrays is held to eight times
/// `max_len` bytes of item text, and refused (`TooMuchWork`) as it passes it,
/// since arrays nested deep write a long item again at each level. Reading the
/// input is bounded by the length a caller takes.
pub fn normalize_json_within(input: &str, max_len: usize) -> Result<String, NormalizeError> {
    let parsed: Value =
        serde_json::from_str(input).map_err(|e| NormalizeError::Invalid(e.to_string()))?;
    let mut out = Capped {
        bytes: Vec::new(),
        room: max_len,
    };
    let mut work = u64::try_from(max_len)
        .unwrap_or(u64::MAX)
        .saturating_mul(WORK_PER_BYTE);
    let sorted = sort_value(&parsed, &mut work).map_err(|OutOfWork| NormalizeError::TooMuchWork)?;
    // A parsed value always serializes: the one error is the buffer's refusal.
    serde_json::to_writer_pretty(&mut out, &sorted).map_err(|_| NormalizeError::TooLong)?;
    String::from_utf8(out.bytes).map_err(|e| NormalizeError::Invalid(e.to_string()))
}

/// A buffer that takes `room` more bytes and then refuses.
struct Capped {
    bytes: Vec<u8>,
    room: usize,
}

impl std::io::Write for Capped {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if buf.len() > self.room {
            return Err(std::io::Error::other("the text is too long"));
        }
        self.room -= buf.len();
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_ERROR: &str = "key must be a string at line 1 column 2";

    #[test]
    fn sort_object_keys() {
        assert_eq!(
            deep_sort_json(r#"{"z": 1, "a": 2, "m": 3}"#).unwrap(),
            r#"{"a":2,"m":3,"z":1}"#
        );
    }

    #[test]
    fn sort_nested_object_keys() {
        assert_eq!(
            deep_sort_json(r#"{"b":{"z":1,"a":2},"a":{"y":3,"x":4}}"#).unwrap(),
            r#"{"a":{"x":4,"y":3},"b":{"a":2,"z":1}}"#
        );
    }

    #[test]
    fn sort_array() {
        assert_eq!(deep_sort_json("[3,1,2]").unwrap(), "[1,2,3]");
        assert_eq!(
            deep_sort_json(r#"["c","a","b"]"#).unwrap(),
            r#"["a","b","c"]"#
        );
    }

    #[test]
    fn sort_array_by_json_text_not_by_value() {
        assert_eq!(deep_sort_json("[9,10,1]").unwrap(), "[1,10,9]");
        assert_eq!(
            deep_sort_json(r#"[{"z":1},"hello",42,{"a":2}]"#).unwrap(),
            r#"["hello",42,{"a":2},{"z":1}]"#
        );
    }

    #[test]
    fn sort_array_items_by_their_sorted_text() {
        assert_eq!(
            deep_sort_json(r#"[{"b":1,"a":9},{"a":2}]"#).unwrap(),
            r#"[{"a":2},{"a":9,"b":1}]"#
        );
    }

    #[test]
    fn primitives_pass_through() {
        for input in ["null", "true", "42", r#""hello""#, "{}", "[]"] {
            assert_eq!(deep_sort_json(input).unwrap(), input);
        }
    }

    #[test]
    fn deep_sort_reports_the_parse_error() {
        assert_eq!(deep_sort_json("{invalid}").unwrap_err(), KEY_ERROR);
        assert_eq!(
            deep_sort_json("").unwrap_err(),
            "EOF while parsing a value at line 1 column 0"
        );
    }

    #[test]
    fn normalize_sorts_and_indents_by_two() {
        assert_eq!(
            normalize_json(r#"{"z":[{"d":1,"c":2}],"a":2}"#).unwrap(),
            "{\n  \"a\": 2,\n  \"z\": [\n    {\n      \"c\": 2,\n      \"d\": 1\n    }\n  ]\n}"
        );
    }

    #[test]
    fn normalize_different_key_order() {
        let expected = "{\n  \"a\": 2,\n  \"z\": 1\n}";
        assert_eq!(normalize_json(r#"{"z":1,"a":2}"#).unwrap(), expected);
        assert_eq!(normalize_json(r#"{"a":2,"z":1}"#).unwrap(), expected);
    }

    #[test]
    fn normalize_reports_the_parse_error() {
        assert_eq!(normalize_json("{invalid}").unwrap_err(), KEY_ERROR);
    }

    #[test]
    fn diff_error_is_absent_for_valid_or_blank_input() {
        for input in [r#"{"key":"value"}"#, " [1] ", "", "   "] {
            assert_eq!(get_json_diff_error(input, "Original"), None);
        }
    }

    #[test]
    fn diff_error_names_the_side() {
        assert_eq!(
            get_json_diff_error("  {invalid}", "Original").unwrap(),
            "Original JSON is invalid: key must be a string at line 1 column 2"
        );
    }

    #[test]
    fn arrays_of_arrays_sort_by_each_items_text_as_before() {
        assert_eq!(
            deep_sort_json("[[2,1],[1],[1,[3,2]],[]]").unwrap(),
            "[[1,2],[1,[2,3]],[1],[]]"
        );
        assert_eq!(
            deep_sort_json(r#"[{"b":[2,1]},{"a":[]}]"#).unwrap(),
            r#"[{"a":[]},{"b":[1,2]}]"#
        );
    }

    #[test]
    fn within_is_normalize_when_the_text_fits() {
        for input in [
            "{}",
            "[1,[2,1]]",
            r#"{"z":[{"d":1,"c":2}],"a":2}"#,
            "\"x\"",
            "7",
        ] {
            let whole = normalize_json(input).unwrap();
            assert_eq!(normalize_json_within(input, whole.len()), Ok(whole.clone()));
            assert_eq!(normalize_json_within(input, usize::MAX), Ok(whole));
        }
    }

    /// The cap is on the text, to the byte: `[\n  1\n]` is 7 bytes.
    #[test]
    fn within_refuses_a_text_one_byte_over_the_cap() {
        assert_eq!(normalize_json_within("[1]", 7), Ok("[\n  1\n]".to_owned()));
        assert_eq!(
            normalize_json_within("[1]", 6),
            Err(NormalizeError::TooLong)
        );
        assert_eq!(normalize_json_within("{}", 1), Err(NormalizeError::TooLong));
        assert_eq!(normalize_json_within("7", 0), Err(NormalizeError::TooLong));
        assert_eq!(normalize_json_within("7", 1), Ok("7".to_owned()));
    }

    #[test]
    fn within_reports_the_parse_error_in_normalizes_words() {
        assert_eq!(
            normalize_json_within("{invalid}", 0),
            Err(NormalizeError::Invalid(KEY_ERROR.to_owned()))
        );
        assert_eq!(
            normalize_json_within("", usize::MAX),
            Err(NormalizeError::Invalid(
                "EOF while parsing a value at line 1 column 0".to_owned()
            ))
        );
    }

    /// 126 levels of object, and a million items at the bottom: about 260 MB
    /// written, and refused at 8 MiB without writing more than that.
    #[test]
    fn a_text_that_indents_far_past_its_input_is_refused_not_written() {
        let levels = 126;
        let input = format!(
            "{}[{}]{}",
            "{\"a\":".repeat(levels),
            "1,".repeat(1_000_000) + "1",
            "}".repeat(levels)
        );
        assert!(input.len() < 2_700_000);
        assert_eq!(
            normalize_json_within(&input, 8 * 1024 * 1024),
            Err(NormalizeError::TooLong)
        );
    }

    /// Each item's text is written once at each level: arrays nested a
    /// hundred deep, with a long sibling at each level, come back in a moment
    /// where writing the text again for each comparison would not.
    #[test]
    fn arrays_nested_deep_with_siblings_sort_in_linear_work() {
        let mut text = "1".to_owned();
        for _ in 0..100 {
            text = format!("[{text},[{}],[3],[2]]", "1,".repeat(2_000) + "1");
        }
        assert!(normalize_json_within(&text, usize::MAX).is_ok());
    }
    /// The limit is exact to the byte: `[1,2]` writes `1` and `2`, two bytes.
    #[test]
    fn the_work_limit_is_exact_to_the_byte() {
        let value: Value = serde_json::from_str("[2,1]").unwrap();
        let mut work = 2;
        assert!(sort_value(&value, &mut work).is_ok());
        assert_eq!(work, 0);
        assert!(sort_value(&value, &mut 1).is_err());
        assert!(sort_value(&value, &mut 0).is_err());
        assert!(sort_value(&value, &mut 3).is_ok());
        // A scalar writes no item text.
        assert!(sort_value(&Value::Bool(true), &mut 0).is_ok());
    }

    /// Items are counted at each level of arrays above them: `[[1]]` writes
    /// `1` for the inner array's item and `[1]` for the outer's.
    #[test]
    fn an_item_is_counted_at_each_level_above_it() {
        let value: Value = serde_json::from_str("[[2,1],3]").unwrap();
        // The inner array writes `2` and `1`; the outer writes `[1,2]` and `3`.
        let mut work = 8;
        assert!(sort_value(&value, &mut work).is_ok());
        assert_eq!(work, 0);
        assert!(sort_value(&value, &mut 7).is_err());
    }

    /// One item has nothing to be sorted against: its text is not written.
    #[test]
    fn an_array_of_one_item_writes_no_text() {
        let text = format!(
            "{}\"{}\"{}",
            "[".repeat(100),
            "x".repeat(1000),
            "]".repeat(100)
        );
        let value: Value = serde_json::from_str(&text).unwrap();
        let mut work = 0;
        assert!(sort_value(&value, &mut work).is_ok());
        assert_eq!(work, 0);
    }

    /// A long text in arrays nested 127 deep is written at each level: 127
    /// times over, far more than the eight times the cap allows, and refused
    /// quickly, without writing it.
    #[test]
    fn a_long_text_in_deep_arrays_is_too_much_work_not_a_stall() {
        let levels = 127;
        let input = format!(
            "{}\"{}\"{}",
            "[".repeat(levels),
            "x".repeat(1_000_000),
            ",1]".repeat(levels)
        );
        assert_eq!(
            normalize_json_within(&input, 8 * 1024 * 1024),
            Err(NormalizeError::TooMuchWork)
        );
    }

    /// The same text a few levels down is within the limit.
    #[test]
    fn a_long_text_in_a_few_arrays_is_sorted() {
        let levels = 4;
        let input = format!(
            "{}\"{}\"{}",
            "[".repeat(levels),
            "x".repeat(1_000_000),
            ",1]".repeat(levels)
        );
        assert!(normalize_json_within(&input, 8 * 1024 * 1024).is_ok());
    }

    /// The work allowed is eight times the cap, to the byte.
    #[test]
    fn the_work_allowed_is_eight_times_the_cap() {
        let input = format!(
            "{}\"{}\"{}",
            "[".repeat(9),
            "x".repeat(200),
            ",1]".repeat(9)
        );
        let value: Value = serde_json::from_str(&input).unwrap();
        let mut left = u64::MAX;
        assert!(sort_value(&value, &mut left).is_ok());
        let work = u64::MAX - left;
        assert!(work > 8 * 200);
        let cap = |work: u64| usize::try_from(work).unwrap();
        assert_ne!(
            normalize_json_within(&input, cap(work.div_ceil(WORK_PER_BYTE))),
            Err(NormalizeError::TooMuchWork)
        );
        assert_eq!(
            normalize_json_within(&input, cap((work - 1) / WORK_PER_BYTE)),
            Err(NormalizeError::TooMuchWork)
        );
        assert_eq!(WORK_PER_BYTE, 8);
    }

    /// A sort with no limit is not stopped by the work it has done.
    #[test]
    fn the_sort_with_no_limit_is_never_out_of_work() {
        let mut left = u64::MAX;
        let value: Value = serde_json::from_str("[2,1]").unwrap();
        assert!(sort_value(&value, &mut left).is_ok());
        assert_eq!(left, u64::MAX - 2);
    }
}
