//! The Certificate Decoder against `main`'s journeys (`e2e/certificate-decoder.spec.ts`),
//! its helpers, and text that is no certificate.

use ui::components::field_list::Field;

use super::*;
use crate::moment::parse_iso;

mod hostile;
mod input_words;
mod javascript;
mod moments;

/// The certificate of the journeys: RSA 2048, valid 2026-02-24 to 2027-02-24.
pub(crate) const RSA: &str =
    include_str!("../../../logic/certificate/tests/fixtures/self_signed_rsa.pem");
/// Valid 2026-02-24 to 2026-02-25.
pub(crate) const SHORT: &str =
    include_str!("../../../logic/certificate/tests/fixtures/short_lived.pem");

/// A day the journeys' certificates are in date on, and a short one is not.
pub(crate) fn march_first() -> i64 {
    parse_iso("2026-03-01T00:00:00.000Z").unwrap()
}

pub(crate) fn decoded(source: &str) -> Vec<(String, String)> {
    certificate_rows(source, march_first())
        .unwrap_or_else(|error| panic!("{error}"))
        .into_iter()
        .map(|row| (row.label, row.value))
        .collect()
}

pub(crate) fn said(source: &str) -> String {
    certificate_rows(source, march_first()).err().unwrap()
}

pub(crate) fn value_of(rows: &[(String, String)], label: &str) -> String {
    rows.iter()
        .find(|(name, _)| name == label)
        .unwrap_or_else(|| panic!("no {label} row in {rows:?}"))
        .1
        .clone()
}

#[test]
fn a_valid_certificate_has_a_row_for_each_thing_main_shows() {
    let rows = decoded(RSA);
    let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Validity",
            "Subject",
            "Issuer",
            "Serial Number",
            "Not Before",
            "Not After",
            "Public Key",
            "Signature Algorithm",
            "Subject Key Identifier",
            "Authority Key Identifier",
            "Basic Constraints (critical)",
            "Subject Alternative Name",
            "Key Usage",
            "Extended Key Usage",
        ]
    );
    assert_eq!(
        value_of(&rows, "Subject"),
        "CN=test.example.com, O=Test Org, C=US"
    );
    assert_eq!(value_of(&rows, "Public Key"), "RSA 2048 bits");
    assert_eq!(value_of(&rows, "Signature Algorithm"), "SHA-256 with RSA");
    assert_eq!(value_of(&rows, "Not Before"), "2026-02-24 (5 days ago)");
    assert_eq!(value_of(&rows, "Not After"), "2027-02-24 (in 360 days)");
    assert_eq!(value_of(&rows, "Validity"), "Valid — expires in 360 days");
    let usage = value_of(&rows, "Key Usage");
    assert!(
        usage.contains("Digital Signature") && usage.contains("Key Encipherment"),
        "{usage}"
    );
    let san = value_of(&rows, "Subject Alternative Name");
    for part in [
        "DNS:test.example.com",
        "DNS:www.test.example.com",
        "IP:127.0.0.1",
    ] {
        assert!(san.contains(part), "{san}");
    }
}

#[test]
fn only_the_dates_and_the_validity_copy_otherwise() {
    let rows = certificate_rows(RSA, march_first()).unwrap();
    let copies: Vec<(&str, bool, &str)> = rows
        .iter()
        .take(7)
        .map(|row| (row.label.as_str(), row.copy, row.copied()))
        .collect();
    assert_eq!(
        copies[0],
        ("Validity", false, "Valid — expires in 360 days")
    );
    assert_eq!(copies[4], ("Not Before", true, "2026-02-24"));
    assert_eq!(copies[5], ("Not After", true, "2027-02-24"));
    assert!(copies[1].1);
    assert_eq!(copies[6], ("Public Key", true, "RSA 2048 bits"));
}

#[test]
fn an_expired_certificate_still_decodes_and_says_so() {
    let now = parse_iso("2027-04-01T00:00:00.000Z").unwrap();
    let rows = certificate_rows(SHORT, now).unwrap();
    assert_eq!(rows[0].value, "Expired — expired 400 days ago");
    assert_eq!(rows::notices(&rows), ["Expired — expired 400 days ago"]);
    assert_eq!(rows[1].value, "CN=expired.example.com, O=Expired Org, C=US");
}

#[test]
fn a_certificate_not_yet_valid_says_so() {
    let now = parse_iso("2026-02-20T00:00:00.000Z").unwrap();
    let rows = certificate_rows(RSA, now).unwrap();
    assert_eq!(rows[0].value, "Not yet valid — starts in 4 days");
    assert_eq!(rows::notices(&rows), ["Not yet valid — starts in 4 days"]);
}

#[test]
fn a_valid_certificate_says_no_notice() {
    let rows = certificate_rows(RSA, march_first()).unwrap();
    assert_eq!(rows::notices(&rows), Vec::<String>::new());
    assert_eq!(
        rows::notices(&[Field::new("Subject", "x")]),
        Vec::<String>::new()
    );
}

#[test]
fn the_source_is_trimmed_as_javascript_trims_it() {
    let padded = format!("\u{feff}\n  {RSA}  \u{a0}\n");
    assert_eq!(decoded(&padded), decoded(RSA));
}

#[test]
fn text_that_is_no_certificate_says_main_s_words() {
    assert_eq!(
        said("this is not a certificate"),
        "Certificate format not recognized. Paste a PEM-encoded certificate (-----BEGIN CERTIFICATE-----)"
    );
}

#[test]
fn a_certificate_that_cannot_be_read_says_the_same() {
    let cut = RSA.replace("-----END CERTIFICATE-----", "");
    let words = "Certificate format not recognized. Paste a PEM-encoded certificate (-----BEGIN CERTIFICATE-----)";
    assert_eq!(said(&cut), words);
    assert_eq!(
        said("-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----"),
        words
    );
    assert_eq!(
        said("-----BEGIN CERTIFICATE-----\naGVsbG8=\n-----END CERTIFICATE-----"),
        words
    );
}
