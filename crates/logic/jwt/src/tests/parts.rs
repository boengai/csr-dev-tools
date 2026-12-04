//! The cases of `main`'s specs, with the same input and expectation.

use super::*;

#[test]
fn decodes_a_valid_header() {
    assert_eq!(
        read(VALID_JWT).unwrap().header,
        "{\n  \"alg\": \"HS256\",\n  \"typ\": \"JWT\"\n}"
    );
}

#[test]
fn decodes_a_valid_payload() {
    let decoded = read(VALID_JWT).unwrap();
    assert_eq!(
        decoded.payload_json,
        "{\n  \"sub\": \"1234567890\",\n  \"name\": \"John Doe\",\n  \"iat\": 1516239022\n}"
    );
}

#[test]
fn returns_the_signature_as_the_raw_base64url_string() {
    assert_eq!(
        read(VALID_JWT).unwrap().signature,
        "SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c"
    );
}

#[test]
fn decodes_rs256() {
    let token = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJyczI1Ni10ZXN0In0.fake-signature";
    let decoded = read(token).unwrap();
    assert_eq!(
        decoded.header,
        "{\n  \"alg\": \"RS256\",\n  \"typ\": \"JWT\"\n}"
    );
    assert_eq!(decoded.payload_json, "{\n  \"sub\": \"rs256-test\"\n}");
}

#[test]
fn decodes_exp_iat_and_nbf() {
    let token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJleHAiOjE3MDAwMDAwMDAsImlhdCI6MTUxNjIzOTAyMiwibmJmIjoxNTE2MjM5MDAwfQ.test-sig";
    let decoded = read(token).unwrap();
    assert_eq!(
        decoded.payload_json,
        "{\n  \"exp\": 1700000000,\n  \"iat\": 1516239022,\n  \"nbf\": 1516239000\n}"
    );
}

#[test]
fn refuses_an_empty_string() {
    assert_eq!(read(""), Err(Error::Shape));
}

#[test]
fn refuses_two_segments() {
    assert_eq!(read("header.payload"), Err(Error::Shape));
}

#[test]
fn refuses_four_segments() {
    assert_eq!(read("a.b.c.d"), Err(Error::Shape));
}

#[test]
fn refuses_invalid_base64url_characters_in_the_header() {
    assert_eq!(read("!!!.eyJ0ZXN0IjoxfQ.sig"), Err(Error::Shape));
}

#[test]
fn refuses_malformed_json_in_the_header() {
    assert_eq!(read("bm90IGpzb24.eyJ0ZXN0IjoxfQ.sig"), Err(Error::Segments));
}

#[test]
fn refuses_malformed_json_in_the_payload() {
    assert_eq!(
        read("eyJhbGciOiJIUzI1NiJ9.bm90IGpzb24.sig"),
        Err(Error::Segments)
    );
}

#[test]
fn refuses_a_header_that_is_an_array() {
    assert_eq!(read("W10.eyJ0ZXN0IjoxfQ.sig"), Err(Error::Segments));
}

#[test]
fn refuses_a_payload_that_is_a_number() {
    assert_eq!(read("eyJhbGciOiJIUzI1NiJ9.NDI.sig"), Err(Error::Segments));
}

#[test]
fn decodes_utf8_claims_of_two_and_four_bytes() {
    let token = token_of(
        r#"{"alg":"HS256","typ":"JWT"}"#,
        &claims_json("Zürich", "🔐", "José"),
    );
    assert_eq!(
        read(&token).unwrap().payload_json,
        "{\n  \"city\": \"Zürich\",\n  \"emoji\": \"🔐\",\n  \"name\": \"José\"\n}"
    );
}

fn claims_json(city: &str, emoji: &str, name: &str) -> String {
    format!("{{\"city\":\"{city}\",\"emoji\":\"{emoji}\",\"name\":\"{name}\"}}")
}

#[test]
fn refuses_a_payload_that_is_not_utf8() {
    let header = spell(br#"{"alg":"HS256"}"#);
    let payload = spell(&[0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xff, 0x22, 0x7d]);
    assert_eq!(
        read(&format!("{header}.{payload}.sig")),
        Err(Error::Segments)
    );
}

#[test]
fn a_date_is_written_by_the_locale() {
    assert_eq!(
        expiry::date_of(1_516_239_022.0, &dates),
        "1/18/2018, 1:30:22 AM"
    );
    assert_eq!(expiry::date_of(0.0, &dates), "1/1/1970, 12:00:00 AM");
}

#[test]
fn plain_json_when_no_timestamp_claim_exists() {
    let decoded = read(&token_of("{}", r#"{"sub":"1234567890","name":"John Doe"}"#)).unwrap();
    assert_eq!(decoded.payload, decoded.payload_json);
}

#[test]
fn annotates_iat_with_its_date() {
    let decoded = read(&token_of("{}", r#"{"sub":"1234567890","iat":1516239022}"#)).unwrap();
    assert!(
        decoded
            .payload
            .contains("\"iat\": 1516239022  // 1/18/2018, 1:30:22 AM")
    );
}

#[test]
fn annotates_exp_iat_and_nbf() {
    let decoded = read(&token_of(
        "{}",
        r#"{"exp":1700000000,"iat":1516239022,"nbf":1516239000}"#,
    ))
    .unwrap();
    assert_eq!(
        decoded
            .payload
            .lines()
            .filter(|line| line.contains("//"))
            .count(),
        3
    );
}

#[test]
fn does_not_annotate_a_claim_that_is_not_a_number() {
    let decoded = read(&token_of(
        "{}",
        r#"{"exp":"not-a-number","iat":1516239022}"#,
    ))
    .unwrap();
    assert_eq!(
        decoded
            .payload
            .lines()
            .filter(|line| line.contains("//"))
            .count(),
        1
    );
    assert!(!decoded.payload.contains("\"exp\": \"not-a-number\"  //"));
}

#[test]
fn does_not_annotate_a_nested_claim_name() {
    let decoded = read(&token_of("{}", r#"{"data":{"exp":42},"exp":1700000000}"#)).unwrap();
    assert_eq!(
        decoded
            .payload
            .lines()
            .filter(|line| line.contains("//"))
            .count(),
        1
    );
    assert!(decoded.payload.contains("\"exp\": 1700000000  //"));
}

#[test]
fn has_a_shape_for_a_valid_token() {
    assert!(has_shape(
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U"
    ));
    assert!(has_shape("a.b.c"));
    assert!(has_shape("abc_def.ghi-jkl.mno_pqr"));
}

#[test]
fn has_no_shape_for_the_rest() {
    assert!(!has_shape(""));
    assert!(!has_shape("header.payload"));
    assert!(!has_shape("a.b.c.d"));
    assert!(!has_shape("a!b.c.d"));
    assert!(!has_shape("abc=.def.ghi"));
    assert!(!has_shape("a..c"));
    assert!(!has_shape("é.b.c"));
}

#[test]
fn no_exp_when_the_payload_lacks_it() {
    assert_eq!(expiry_of_payload(r#"{"sub":"x"}"#, Some(NOW_MS)), None);
}

#[test]
fn no_exp_when_it_is_not_a_number() {
    assert_eq!(expiry_of_payload(r#"{"exp":"soon"}"#, Some(NOW_MS)), None);
}

#[test]
fn valid_with_the_time_until_exp() {
    let expiry = expiry_of_payload(r#"{"exp":1735689600}"#, Some(NOW_MS)).unwrap();
    assert!(!expiry.expired);
    // 31,622,400 seconds is 366 days.
    assert_eq!(
        expiry.text,
        "Valid — expires in 366d (1/1/2025, 12:00:00 AM)"
    );
}

#[test]
fn expired_with_the_time_since_exp() {
    let expiry = expiry_of_payload(r#"{"exp":1672531200}"#, Some(NOW_MS)).unwrap();
    assert!(expiry.expired);
    // 31,536,000 seconds is 365 days.
    assert_eq!(expiry.text, "Expired 365d ago (exp: 1/1/2023, 12:00:00 AM)");
}

#[test]
fn an_exp_equal_to_now_is_expired() {
    let expiry = expiry_of_payload(r#"{"exp":1704067200}"#, Some(NOW_MS)).unwrap();
    assert!(expiry.expired);
    assert!(expiry.text.starts_with("Expired 0s ago"));
}

#[test]
fn the_dom_spec_sample_does_not_expire() {
    let sample = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyLCJleHAiOjk5OTk5OTk5OTl9.dummy-sig";
    let decoded = read(sample).unwrap();
    assert!(
        decoded
            .expiry
            .unwrap()
            .text
            .starts_with("Valid — expires in")
    );
    assert_eq!(decoded.signature, "dummy-sig");
    assert!(decoded.header.contains("\"alg\": \"HS256\""));
}

#[test]
fn the_dom_spec_sample_expires_in_the_year_2300() {
    let sample = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyLCJleHAiOjk5OTk5OTk5OTl9.dummy-sig";
    // 2300-01-01T00:00:00Z.
    let expiry = decode(sample, Some(10_413_792_000_000), &dates)
        .unwrap()
        .expiry
        .unwrap();
    assert!(expiry.expired);
    assert!(expiry.text.starts_with("Expired "));
    assert!(expiry.text.contains(" ago"));
}

#[test]
fn the_copy_is_the_payload_as_json() {
    let decoded = read(&token_of("{}", r#"{"iat":1516239022}"#)).unwrap();
    assert_eq!(decoded.payload_json, "{\n  \"iat\": 1516239022\n}");
    assert!(decoded.payload.ends_with("\n}"));
}
