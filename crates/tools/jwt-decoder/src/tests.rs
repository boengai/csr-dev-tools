//! The rows and notices `main`'s `JwtDecoder.tsx` and its DOM spec expect.

use super::*;

/// 2024-01-01T00:00:00Z.
const NOW: i64 = 1_704_067_200_000;

#[expect(
    clippy::unnecessary_wraps,
    reason = "a `Locale` answers with an `Option`"
)]
fn on_that_day(ms: i64) -> Option<String> {
    Some(format!("at {ms}"))
}

fn rows(source: &str, now: Option<i64>) -> Result<Vec<(String, String, bool, String)>, String> {
    token_rows(source, now, &on_that_day).map(|rows| {
        rows.into_iter()
            .map(|row| {
                let copied = row.copied().to_owned();
                (row.label, row.value, row.copy, copied)
            })
            .collect()
    })
}

#[test]
fn the_sample_decodes_into_expiry_header_payload_and_signature_rows() {
    let rows = rows(SAMPLE, Some(NOW)).unwrap();
    let labels: Vec<&str> = rows.iter().map(|row| row.0.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Expiry",
            "Header",
            "Payload",
            "Signature (not verified — client-side only)"
        ]
    );
    // The sample does not expire, and its Expiry has no Copy.
    assert!(rows[0].1.starts_with("Valid — expires in"));
    assert!(!rows[0].2);
    assert!(rows[1].1.contains("\"alg\": \"HS256\""));
    assert_eq!(rows[3].1, "dummy-sig");
}

#[test]
fn the_payload_shows_dates_and_copies_the_raw_json() {
    let rows = rows(SAMPLE, Some(NOW)).unwrap();
    assert!(
        rows[2]
            .1
            .contains("\"iat\": 1516239022,  // at 1516239022000")
    );
    assert!(
        rows[2]
            .1
            .contains("\"exp\": 9999999999  // at 9999999999000")
    );
    assert_eq!(
        rows[2].3,
        "{\n  \"sub\": \"1234567890\",\n  \"name\": \"John Doe\",\n  \"iat\": 1516239022,\n  \"exp\": 9999999999\n}"
    );
    // The other rows copy what they show.
    assert_eq!(rows[1].1, rows[1].3);
}

#[test]
fn a_token_with_no_exp_has_no_expiry_row_and_neither_has_one_with_no_clock() {
    let token = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.sig";
    assert_eq!(rows(token, Some(NOW)).unwrap().len(), 3);
    assert_eq!(rows(SAMPLE, None).unwrap().len(), 3);
}

#[test]
fn the_source_is_trimmed_as_javascript_trims_it() {
    let padded = format!("\u{feff}\n {SAMPLE} \t");
    assert_eq!(rows(&padded, Some(NOW)), rows(SAMPLE, Some(NOW)));
}

#[test]
fn a_malformed_token_is_the_message_the_status_slot_shows() {
    assert_eq!(
        rows("not.a.jwt!", Some(NOW)),
        Err("Enter a valid JWT token (e.g., eyJhbGciOiJIUzI1NiJ9...)".to_owned())
    );
    assert_eq!(
        rows("e30.W10.sig", Some(NOW)),
        Err("JWT contains invalid header or payload — could not decode segments".to_owned())
    );
}

#[test]
fn an_expired_token_raises_one_notice_that_is_its_expiry() {
    let expired = "eyJhbGciOiJIUzI1NiJ9.eyJleHAiOjF9.sig";
    let fields = token_rows(expired, Some(NOW), &on_that_day).unwrap();
    let said = notices(&fields);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with("Expired "));
    assert_eq!(said[0], fields[0].value);
}

#[test]
fn a_valid_token_and_no_rows_raise_no_notice() {
    let fields = token_rows(SAMPLE, Some(NOW), &on_that_day).unwrap();
    assert_eq!(notices(&fields), Vec::<String>::new());
    assert_eq!(notices(&[]), Vec::<String>::new());
}

/// A row named Expiry is the notice's, and no other row that begins the same.
#[test]
fn only_the_expiry_row_is_a_notice() {
    let rows = [Field::new("Header", "Expired")];
    assert_eq!(notices(&rows), Vec::<String>::new());
}

#[test]
fn load_sample_gives_the_sample_token() {
    assert_eq!(sample().as_deref(), Some(SAMPLE));
}

#[test]
fn markup_in_a_claim_is_a_row_of_text() {
    let token = "eyJhbGciOiJIUzI1NiJ9.eyJhIjoiPGltZyBzcmM9eCBvbmVycm9yPWFsZXJ0KDEpPiJ9.sig";
    let rows = rows(token, Some(NOW)).unwrap();
    assert_eq!(rows[1].1, "{\n  \"a\": \"<img src=x onerror=alert(1)>\"\n}");
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(JwtDecoderEntry(()).into_element().is_ok());
}
