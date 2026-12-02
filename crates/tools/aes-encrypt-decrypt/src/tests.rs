//! What `main`'s `AesEncryptDecrypt.tsx` and its journeys do with the source
//! and the password.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use super::*;

/// What the conversion is ready with, or panics if it waits: on the host the
/// browser answers at once, that it is not there.
fn ready(waiting: Waiting) -> Result<String, String> {
    match pin!(waiting).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(result) => result,
        Poll::Pending => unreachable!("the host settles at once"),
    }
}

#[test]
fn the_modes_are_encrypt_then_decrypt() {
    let modes: Vec<_> = MODES.iter().map(|mode| (mode.key, mode.label)).collect();
    assert_eq!(modes, [("encrypt", "Encrypt"), ("decrypt", "Decrypt")]);
}

#[test]
fn the_modes_say_what_goes_in_and_what_comes_out() {
    let words: Vec<_> = MODES
        .iter()
        .map(|mode| {
            (
                mode.source_label,
                mode.source_placeholder,
                mode.result_label,
                mode.result_placeholder,
            )
        })
        .collect();
    assert_eq!(
        words,
        [
            (
                "Plaintext",
                "Enter plaintext to encrypt...",
                "Encrypted Output",
                "Enter text and a password to encrypt it"
            ),
            (
                "Encrypted Base64",
                "Paste encrypted Base64 string...",
                "Decrypted Output",
                "Paste the encrypted Base64 and its password to decrypt it"
            )
        ]
    );
}

/// `main` saves the open mode under `csr-dev-tools-aes-encrypt-decrypt-mode`,
/// and `persistSource={false}`: no source is saved, in either mode.
#[test]
fn only_the_mode_is_saved_and_no_source() {
    assert_eq!(
        StorageKey::AES_MODE.as_str(),
        "csr-dev-tools-aes-encrypt-decrypt-mode"
    );
    assert!(MODES.iter().all(|mode| mode.source_key.is_none()));
}

/// `main`'s `FieldForm label="Password" name="dialog-password"
/// placeholder="Enter password..."`, in both modes.
#[test]
fn the_password_is_a_field_in_both_modes() {
    assert_eq!(PASSWORD.label, "Password");
    assert_eq!(PASSWORD.name, "dialog-password");
    assert_eq!(PASSWORD.placeholder, "Enter password...");
    assert_eq!(PASSWORD.only_in, None);
}

/// `A half-filled form is not an error: wait for the password.`
#[test]
fn no_password_is_the_empty_state_in_both_modes() {
    for mode in MODES {
        assert_eq!(
            ready((mode.convert)("some text".to_owned(), String::new())),
            Ok(String::new())
        );
    }
}

/// On the host there is no browser: the conversion answers with the status
/// of the mode, which is what a failure of any kind is on `main`.
#[test]
fn a_failure_is_the_status_of_its_mode() {
    assert_eq!(
        ready((MODES[0].convert)("text".to_owned(), "pw".to_owned())),
        Err("Encryption failed".to_owned())
    );
    assert_eq!(
        ready((MODES[1].convert)("text".to_owned(), "pw".to_owned())),
        Err("Decryption failed — incorrect password or corrupted data".to_owned())
    );
}

#[test]
fn the_status_words_are_main_s() {
    assert_eq!(ENCRYPTION_FAILED, "Encryption failed");
    assert_eq!(
        DECRYPTION_FAILED,
        "Decryption failed \u{2014} incorrect password or corrupted data"
    );
}
