//! `main`'s `src/utils/rsa-key-generator.spec.ts`, case for case, and the
//! size check of `RsaKeyGenerator.tsx`.

use super::*;

/// The PEM of the bytes `1..=5`, which no browser made.
fn public(der: &[u8]) -> String {
    pem(der, PUBLIC_LABEL)
}

fn private(der: &[u8]) -> String {
    pem(der, PRIVATE_LABEL)
}

/// `wraps buffer with PUBLIC KEY header and footer`
#[test]
fn it_wraps_a_buffer_with_the_public_key_header_and_footer() {
    let block = public(&[1, 2, 3, 4, 5]);
    assert!(block.starts_with("-----BEGIN PUBLIC KEY-----"));
    assert!(block.ends_with("-----END PUBLIC KEY-----"));
    assert_eq!(
        block,
        "-----BEGIN PUBLIC KEY-----\nAQIDBAU=\n-----END PUBLIC KEY-----"
    );
}

/// `produces lines no longer than 64 characters (excluding header/footer)`
#[test]
fn it_breaks_the_body_into_lines_of_at_most_64_characters() {
    let block = public(&[0; 256]);
    let lines: Vec<&str> = block.split('\n').collect();
    let body = &lines[1..lines.len() - 1];
    assert!(body.len() > 1, "the buffer made one line");
    for line in body {
        assert!(line.len() <= 64, "{line}");
    }
    // 256 bytes are 344 characters: five full lines and one of 24.
    assert_eq!(body.len(), 6);
    assert!(body[..5].iter().all(|line| line.len() == 64));
    assert_eq!(body[5].len(), 24);
}

/// `wraps buffer with PRIVATE KEY header and footer`
#[test]
fn it_wraps_a_buffer_with_the_private_key_header_and_footer() {
    let block = private(&[10, 20, 30]);
    assert!(block.starts_with("-----BEGIN PRIVATE KEY-----"));
    assert!(block.ends_with("-----END PRIVATE KEY-----"));
}

/// A body of exactly 64 characters is one line, with no empty line after it.
#[test]
fn a_body_that_fills_a_line_makes_no_empty_line() {
    let block = public(&[0xff; 48]);
    assert_eq!(block.split('\n').count(), 3);
    assert_eq!(block.split('\n').nth(1).map(str::len), Some(64));
}

/// `arrayBufferToPem` of an empty buffer: `match` finds no line, so the body is
/// an empty string between its two newlines.
#[test]
fn no_bytes_are_a_block_with_an_empty_line() {
    assert_eq!(
        public(&[]),
        "-----BEGIN PUBLIC KEY-----\n\n-----END PUBLIC KEY-----"
    );
}

/// `returns different public and private keys` and `produces different key
/// pairs on consecutive calls`, which need a browser for the keys: here that
/// the PEM of different bytes differs, and of the same bytes does not. The
/// browser half is driven in Chromium.
#[test]
fn different_bytes_make_different_blocks() {
    assert_ne!(public(&[1, 2, 3]), private(&[1, 2, 3]));
    assert_ne!(public(&[1, 2, 3]), public(&[1, 2, 4]));
    assert_eq!(public(&[1, 2, 3]), public(&[1, 2, 3]));
}

#[test]
fn the_two_sizes_main_offers_are_asked_for_as_they_are() {
    assert_eq!(key_bits(2048.0), Ok(2048));
    assert_eq!(key_bits(4096.0), Ok(4096));
}

/// The fixture `{ keySize: 1024 }` of the layout contract, and the numbers
/// near the two sizes.
#[test]
fn any_other_size_is_refused_with_main_s_reason() {
    for size in [
        1024.0,
        3072.0,
        0.0,
        -2048.0,
        2047.0,
        2048.5,
        4097.0,
        1e300,
        f64::NAN,
        f64::INFINITY,
    ] {
        assert_eq!(key_bits(size), Err(KEY_SIZE_ERROR.to_owned()), "{size}");
    }
}
