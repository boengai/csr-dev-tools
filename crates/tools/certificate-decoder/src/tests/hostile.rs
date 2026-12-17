//! Certificates that are not what they should be: they must be refused with
//! `main`'s words or read, and never panic or take long (the input is at most
//! 32,768 UTF-16 code units, and every reading below is of such text).

use super::*;
use crate::input::UNRECOGNISED;

/// The base64 of a PEM body, as bytes.
fn der_of(pem: &str) -> Vec<u8> {
    let body: String = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect();
    let mut bytes = Vec::new();
    let (mut bits, mut have) = (0_u32, 0_u32);
    for c in body.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        bits = (bits << 6) | u32::from(value);
        have += 6;
        if have >= 8 {
            have -= 8;
            bytes.push(u8::try_from((bits >> have) & 0xff).unwrap());
        }
    }
    bytes
}

fn pem_of(der: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut body = String::new();
    for chunk in der.chunks(3) {
        let n =
            chunk.iter().fold(0_u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            body.push(char::from(
                SET[usize::try_from((n >> (18 - 6 * i)) & 63).unwrap()],
            ));
        }
        body.extend(std::iter::repeat_n('=', 3 - chunk.len()));
    }
    let lines: Vec<&str> = body
        .as_bytes()
        .chunks(64)
        .map(|l| std::str::from_utf8(l).unwrap())
        .collect();
    format!(
        "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----",
        lines.join("\n")
    )
}

/// Every cut of a certificate, and every byte of it changed, comes back as rows
/// or as `main`'s words.
#[test]
fn a_certificate_cut_or_changed_anywhere_is_read_or_refused() {
    let der = der_of(RSA);
    assert_eq!(pem_of(&der), RSA.trim());
    for end in 0..der.len() {
        let result = certificate_rows(&pem_of(&der[..end]), march_first());
        if let Err(error) = result {
            assert_eq!(error, UNRECOGNISED, "cut at {end}");
        }
    }
    for at in 0..der.len() {
        for byte in [0x00, 0x7f, 0x80, 0xff, der[at] ^ 0x01] {
            let mut changed = der.clone();
            changed[at] = byte;
            if let Err(error) = certificate_rows(&pem_of(&changed), march_first()) {
                assert_eq!(error, UNRECOGNISED, "byte {at} set to {byte}");
            }
        }
    }
}

/// A SEQUENCE of SEQUENCEs thousands deep, in a certificate's place and in an
/// extension's.
#[test]
fn nesting_without_end_is_refused() {
    let mut inner = vec![0x05, 0x00];
    for _ in 0..3000 {
        let mut next = vec![0x30];
        let len = inner.len();
        if len < 128 {
            next.push(u8::try_from(len).unwrap());
        } else {
            let bytes: Vec<u8> = len
                .to_be_bytes()
                .into_iter()
                .skip_while(|b| *b == 0)
                .collect();
            next.push(0x80 | u8::try_from(bytes.len()).unwrap());
            next.extend(bytes);
        }
        next.extend(inner);
        inner = next;
        if inner.len() > 20_000 {
            break;
        }
    }
    assert_eq!(said(&pem_of(&inner)), UNRECOGNISED);
}

#[test]
fn lengths_that_claim_too_much_are_refused() {
    for der in [
        vec![0x30, 0x84, 0xff, 0xff, 0xff, 0xff],
        vec![0x30, 0x89, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        vec![0x30, 0x80, 0x00, 0x00],
        vec![0x30, 0x82, 0x7f, 0xff, 0x30],
        vec![],
        vec![0x30],
        vec![0x30, 0x00],
    ] {
        assert_eq!(said(&pem_of(&der)), UNRECOGNISED, "{der:?}");
    }
}

#[test]
fn many_blocks_are_read_for_the_first_only() {
    let many = format!("{}\n", RSA.trim()).repeat(15);
    assert!(many.len() < 32_768 && many.len() > 20_000);
    assert_eq!(decoded(&many), decoded(RSA));
}

#[test]
fn a_long_san_list_is_read_whole() {
    let rows = decoded(RSA);
    assert!(value_of(&rows, "Subject Alternative Name").contains(", "));
}

#[test]
fn text_of_every_odd_kind_never_panics() {
    let long = "A".repeat(32_000);
    for source in [
        "\u{0}",
        "-----BEGIN CERTIFICATE-----",
        "-----BEGIN CERTIFICATE-----\n-----END CERTIFICATE-----",
        &format!("-----BEGIN CERTIFICATE-----\n{long}\n-----END CERTIFICATE-----"),
        &format!("-----BEGIN CERTIFICATE-----\n{}", "-".repeat(30_000)),
        &"-----BEGIN ".repeat(3000),
        &"-----BEGIN a ".repeat(2500),
        "\u{1f600}\u{1f600}-----BEGIN CERTIFICATE-----",
        "-----BEGIN CERTIFICATE-----\n\u{1f600}\n-----END CERTIFICATE-----",
    ] {
        // Rows or words: either is an answer, and neither is a panic.
        assert!(certificate_rows(source, march_first()).is_ok() || !said(source).is_empty());
    }
}
