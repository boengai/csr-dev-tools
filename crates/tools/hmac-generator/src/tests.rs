//! What `main`'s `HmacGenerator.tsx` and its journey do with the message, the
//! key and the choices.

use super::*;

#[test]
fn it_starts_on_sha_256_and_hex_and_offers_three_hashes_and_two_encodings() {
    assert_eq!(DEFAULT_ALGORITHM, "SHA-256");
    assert_eq!(DEFAULT_ENCODING, "hex");
    assert_eq!(ALGORITHM_NAMES, ["SHA-256", "SHA-384", "SHA-512"]);
    assert_eq!(ENCODING_NAMES, ["hex", "base64"]);
}

/// The journey's message and key (`e2e/helpers/fixtures.ts`), which it reads
/// back as 64 lowercase hex characters.
#[test]
fn the_journeys_message_and_key_give_a_sha_256_digest_in_hex() {
    let mac = sign("Hello, World!", "my-secret-key", ["SHA-256", "hex"]).unwrap();
    assert_eq!(mac.len(), 64);
    assert!(
        mac.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
}

#[test]
fn the_message_is_signed_under_the_hash_and_encoding_chosen() {
    assert_eq!(
        sign("hello", "secret", ["SHA-256", "hex"]).unwrap(),
        "88aab3ede8d3adf94d26ab90d3bafd4a2083070c3bcce9c014ee04a443847c0b"
    );
    assert_eq!(
        sign("hello", "secret", ["SHA-256", "base64"]).unwrap(),
        "iKqz7ejTrflNJquQ07r9SiCDBww7zOnAFO4EpEOEfAs="
    );
    assert_eq!(
        sign("hello", "secret", ["SHA-384", "hex"]).unwrap().len(),
        96
    );
    assert_eq!(
        sign("hello", "secret", ["SHA-512", "hex"]).unwrap().len(),
        128
    );
}

/// `main` signs the message and the key as typed: whitespace and line breaks
/// count.
#[test]
fn the_message_and_the_key_are_signed_as_typed() {
    let plain = sign("a", "k", ["SHA-256", "hex"]).unwrap();
    assert_ne!(plain, sign(" a\n", "k", ["SHA-256", "hex"]).unwrap());
    assert_ne!(plain, sign("a", " k ", ["SHA-256", "hex"]).unwrap());
}

#[test]
fn a_choice_it_does_not_offer_is_an_error_in_the_status_slot() {
    assert_eq!(
        sign("a", "k", ["SHA-1", "hex"]).unwrap_err(),
        "Unknown algorithm: SHA-1"
    );
    assert_eq!(
        sign("a", "k", ["SHA-256", "binary"]).unwrap_err(),
        "Unknown encoding: binary"
    );
}
