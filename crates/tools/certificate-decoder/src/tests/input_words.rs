//! What is said of text before any certificate is read, and where it stops.

use super::*;
use crate::input::{UNRECOGNISED, check};

const KEY: &str = "This appears to be a private key. Only paste certificates for security.";
const LABEL: &str =
    "This does not appear to be a certificate. Paste a PEM-encoded X.509 certificate.";

#[test]
fn a_private_key_is_refused_before_anything_else() {
    for pem in [
        "-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEA...fake...\n-----END RSA PRIVATE KEY-----",
        "-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----",
        "-----BEGIN ENCRYPTED PRIVATE KEY-----",
        "-----BEGINPRIVATE KEY-----",
        "-----BEGIN CERTIFICATE-----\n-----BEGIN PRIVATE KEY-----",
        "x -----BEGIN CERTIFICATE----- -----BEGIN PRIVATE KEY-----",
    ] {
        assert_eq!(said(pem), KEY, "{pem:?}");
    }
}

/// A `.` stops at a line end, so the two halves on two lines do not make a
/// key, though they still make a block of a label that is not a certificate's.
#[test]
fn a_key_is_one_line_s_words() {
    for end in ["\n", "\r", "\u{2028}", "\u{2029}", "\r\n"] {
        let text = format!("-----BEGIN{end}PRIVATE KEY-----");
        assert_eq!(check(&text), Err(LABEL.to_owned()), "{text:?}");
    }
    for space in ["\t", "\u{b}", "\u{c}", "\u{a0}", "\u{feff}", " "] {
        let text = format!("-----BEGIN{space}PRIVATE KEY-----");
        assert_eq!(check(&text), Err(KEY.to_owned()), "{text:?}");
    }
}

#[test]
fn a_pem_block_that_is_no_certificate_says_so() {
    for pem in [
        "-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----",
        "-----BEGIN CERTIFICATE REQUEST-----\nAAAA\n-----END CERTIFICATE REQUEST-----",
        "-----BEGIN X509 CRL-----",
        "-----BEGIN  A B  -----",
        "-----BEGIN\u{a0}ab\u{3000}-----",
        "junk -----BEGIN a_1-----",
    ] {
        assert_eq!(said(pem), LABEL, "{pem:?}");
    }
}

#[test]
fn a_label_main_s_pattern_does_not_read_is_no_block() {
    for pem in [
        "-----BEGIN-----",
        "-----BEGIN -----",
        "-----BEGIN a-----",
        "-----BEGIN ab",
        "-----BEGINab-----",
        "-----BEGIN -ab-----",
        "-----BEGIN a-b-----",
        "-----BEGIN ab----",
        "-----BEGIN \u{e9}\u{e9}-----",
        "-----BEGIN a\u{e9}b-----",
        "begin ab-----",
    ] {
        assert_eq!(check(pem), Err(UNRECOGNISED.to_owned()), "{pem:?}");
    }
}

#[test]
fn a_block_after_another_is_still_found() {
    assert_eq!(
        check("-----BEGIN x-----\n-----BEGIN PUBLIC KEY-----"),
        Err(LABEL.to_owned())
    );
}

#[test]
fn a_certificate_header_anywhere_lets_the_text_be_read() {
    assert_eq!(check("junk -----BEGIN CERTIFICATE-----"), Ok(()));
}

/// `length` counts UTF-16 code units: an emoji is two, as it is in `main`.
#[test]
fn the_size_is_counted_in_utf16_code_units() {
    let header = "-----BEGIN CERTIFICATE-----";
    let fits = format!("{header}{}", "a".repeat(32_768 - header.len()));
    assert_eq!(check(&fits), Ok(()));
    let over = format!("{fits}a");
    let words = "Input too large. Certificates are typically under 4 KB.";
    assert_eq!(check(&over), Err(words.to_owned()));
    let emoji = format!(
        "{header}{}",
        "\u{1f600}".repeat((32_768 - header.len()) / 2 + 1)
    );
    assert_eq!(check(&emoji), Err(words.to_owned()));
    let even = format!(
        "{header}{}",
        "\u{1f600}".repeat((32_768 - header.len()) / 2)
    );
    assert_eq!(check(&even), Ok(()));
}

#[test]
fn too_large_comes_before_a_private_key() {
    let big = format!("-----BEGIN PRIVATE KEY-----{}", "a".repeat(33_000));
    assert_eq!(
        said(&big),
        "Input too large. Certificates are typically under 4 KB."
    );
}

/// The cases of `main`'s `parsePemCertificate` spec for the checks before the reading.
#[test]
fn the_spec_s_oversized_input_and_request_are_refused_as_it_expects() {
    let oversized = format!(
        "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----",
        "A".repeat(40_000)
    );
    assert_eq!(
        said(&oversized),
        "Input too large. Certificates are typically under 4 KB."
    );
    let request = "-----BEGIN CERTIFICATE REQUEST-----\nMIICYDCCAUgCAQAwGzEZMBcGA1UE...fake...\n-----END CERTIFICATE REQUEST-----";
    assert_eq!(said(request), LABEL);
    assert_eq!(
        said("-----BEGIN PRIVATE KEY-----\nABC\n-----END PRIVATE KEY-----"),
        KEY
    );
    assert_eq!(
        check("-----BEGIN CERTIFICATE-----\nABC\n-----END CERTIFICATE-----"),
        Ok(())
    );
}
