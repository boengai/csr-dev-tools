//! What `main`'s `HashGenerator.tsx` and its journeys do with the text and the
//! algorithm.

use super::*;

#[test]
fn it_starts_on_sha_256_and_offers_the_four_algorithms() {
    assert_eq!(DEFAULT_ALGORITHM, "SHA-256");
    assert_eq!(ALGORITHM_NAMES, ["MD5", "SHA-1", "SHA-256", "SHA-512"]);
}

/// The journey's text under its two algorithms.
#[test]
fn the_text_is_hashed_under_the_algorithm_chosen() {
    assert_eq!(
        hash_text("Hello, World!", "SHA-256").unwrap(),
        "dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f"
    );
    assert_eq!(
        hash_text("Hello, World!", "MD5").unwrap(),
        "65a8e27d8879283831b664bd8b7f0ad4"
    );
}

/// `main` hashes the source untrimmed: whitespace and line breaks count.
#[test]
fn the_text_is_hashed_as_typed() {
    assert_ne!(
        hash_text(" a\n", "SHA-1").unwrap(),
        hash_text("a", "SHA-1").unwrap()
    );
    assert_eq!(
        hash_text("a\n", "SHA-1").unwrap(),
        "3f786850e387550fdab836ed7e6dc881de23001b"
    );
}

#[test]
fn an_algorithm_it_does_not_offer_is_an_error_in_the_status_slot() {
    assert_eq!(
        hash_text("a", "SHA-384").unwrap_err(),
        "Unknown algorithm: SHA-384"
    );
}

#[test]
fn every_algorithm_it_offers_is_one_the_logic_knows() {
    for name in ALGORITHM_NAMES {
        assert!(Algorithm::from_name(name).is_some(), "{name}");
    }
}
