//! The worker's request and its answer. No browser type is in here, so the native
//! tests run all of it.
//!
//! A request is bytes: the length of the data in bytes, four of them,
//! little-endian, then the data as UTF-8, then the schema as UTF-8 to the end.
//! The data's length is in front so that whatever the user typed in either
//! field, a zero byte or a line break included, is sent as it is and never reads
//! as part of the other.
//!
//! The answer is `logic_json_schema::check`'s: the text of the valid data, or the
//! refusal the status slot shows.

use logic_json_schema::check;

/// A request that has the shape above and is not UTF-8, or has no header: the
/// caller's bug, not the user's input.
const MALFORMED: &str = "Malformed JSON Schema request";

/// Answers `request`.
pub(crate) fn answer(request: &[u8]) -> Result<String, String> {
    let (data, schema) = split(request).ok_or_else(|| MALFORMED.to_owned())?;
    check(data, schema)
}

/// The data and the schema of `request`.
fn split(request: &[u8]) -> Option<(&str, &str)> {
    let (length, rest) = request.split_first_chunk::<4>()?;
    let length = usize::try_from(u32::from_le_bytes(*length)).ok()?;
    let (data, schema) = rest.split_at_checked(length)?;
    Some((
        std::str::from_utf8(data).ok()?,
        std::str::from_utf8(schema).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(data: &str, schema: &str) -> Vec<u8> {
        let length = u32::try_from(data.len()).unwrap().to_le_bytes();
        [&length[..], data.as_bytes(), schema.as_bytes()].concat()
    }

    const SCHEMA: &str = r#"{"type": "object", "properties": {"name": {"type": "string"}}}"#;

    #[test]
    fn data_that_conforms_comes_back_indented() {
        assert_eq!(
            answer(&request(r#"{"name":"John"}"#, SCHEMA)),
            Ok("{\n  \"name\": \"John\"\n}".to_owned())
        );
    }

    #[test]
    fn a_violation_is_the_refusal_the_status_slot_shows() {
        assert_eq!(
            answer(&request(r#"{"name":1}"#, SCHEMA)),
            Err("1 validation error:\n/name — must be string (keyword: type)".to_owned())
        );
    }

    #[test]
    fn a_document_that_is_not_json_is_named_as_the_logic_names_it() {
        assert_eq!(
            answer(&request("{", SCHEMA)),
            logic_json_schema::check("{", SCHEMA)
        );
        assert!(answer(&request("{", SCHEMA)).is_err());
    }

    /// The same answer as `check`, which the Tool showed before it had a worker.
    #[test]
    fn the_answer_is_what_check_makes_of_the_two_documents() {
        for (data, schema) in [
            ("[]", r#"{"type":"array"}"#),
            ("1", r#"{"type":"string"}"#),
            ("{}", "[]"),
            ("", ""),
        ] {
            assert_eq!(answer(&request(data, schema)), check(data, schema));
        }
    }

    /// The data's length frames it, so a line break or a NUL in it does not
    /// move the schema's start.
    #[test]
    fn what_the_data_holds_never_reads_as_the_schema() {
        let data = "\"a\u{0}\n{\"";
        assert_eq!(
            answer(&request(data, r#"{"type":"string"}"#)),
            check(data, r#"{"type":"string"}"#)
        );
    }

    #[test]
    fn a_request_with_no_header_or_a_short_body_is_malformed() {
        for bytes in [&[][..], &[1, 0, 0][..], &[9, 0, 0, 0, b'{'][..]] {
            assert_eq!(answer(bytes), Err(MALFORMED.to_owned()));
        }
    }

    #[test]
    fn a_request_that_is_not_utf_8_is_malformed() {
        let mut bytes = request("{}", SCHEMA);
        bytes[4] = 0xFF;
        assert_eq!(answer(&bytes), Err(MALFORMED.to_owned()));
        let mut bytes = request("{}", SCHEMA);
        let last = bytes.len() - 1;
        bytes[last] = 0xFF;
        assert_eq!(answer(&bytes), Err(MALFORMED.to_owned()));
    }
}
