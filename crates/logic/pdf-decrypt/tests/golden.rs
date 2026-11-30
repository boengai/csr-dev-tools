//! Whole results. Each file under `fixtures/golden/` is what develop's wasm
//! build returned for the fixture of that name before the split, and each
//! refusal is the message it threw.

use logic_pdf_decrypt::{DecryptError, decrypt};

macro_rules! written {
    ($($name:literal),*) => {
        [$((
            $name,
            &include_bytes!(concat!("../../../../src/test/fixtures/pdf/", $name))[..],
            &include_bytes!(concat!("fixtures/golden/", $name))[..],
        )),*]
    };
}

macro_rules! refused {
    ($($name:literal: $error:ident),*) => {
        [$((
            $name,
            &include_bytes!(concat!("../../../../src/test/fixtures/pdf/", $name))[..],
            DecryptError::$error,
        )),*]
    };
}

#[test]
fn writes_each_decryptable_fixture_byte_for_byte() {
    for (name, input, expected) in written![
        "aes-128.pdf",
        "aes-256-objstm.pdf",
        "plain.pdf",
        "rc4-128.pdf",
        "rc4-none-default-unused.pdf",
        "rc4-none-filter.pdf"
    ] {
        let out = decrypt(input);
        // Not assert_eq!, which would print both files as byte lists.
        assert!(
            out.as_deref() == Ok(expected),
            "{name}: {}",
            String::from_utf8_lossy(&out.unwrap_or_default())
        );
    }
}

#[test]
fn refuses_each_other_fixture_with_its_error() {
    for (name, input, error) in refused![
        "aes-128-bad-length.pdf": DecryptionFailed,
        "aes-128-clear-attachment.pdf": UnsupportedCryptFilter,
        "locked.pdf": PasswordRequired,
        "rc4-clear-attachment.pdf": UnsupportedCryptFilter,
        "rc4-identity-array.pdf": UnsupportedCryptFilter,
        "rc4-none-default.pdf": UnsupportedCryptFilter
    ] {
        assert_eq!(decrypt(input), Err(error), "{name}");
    }
}

#[test]
fn says_why_in_the_words_react_has_thrown() {
    for (error, message) in [
        (DecryptError::Unreadable, "not a readable PDF"),
        (DecryptError::PasswordRequired, "the PDF needs a password"),
        (
            DecryptError::UnsupportedCryptFilter,
            "the PDF uses encryption this tool can't remove",
        ),
        (
            DecryptError::DecryptionFailed,
            "part of the PDF could not be decrypted",
        ),
    ] {
        assert_eq!(error.to_string(), message);
    }
}
