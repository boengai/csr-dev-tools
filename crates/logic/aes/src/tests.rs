//! The blob, its versions and what a failure gives, over a `Crypto` that is a
//! model of the browser's: its key is what it was derived from, and a
//! decryption succeeds only under the very password, salt, rounds and IV the
//! encryption used. So a layout read at the wrong offset, the wrong rounds or
//! the wrong password is refused, as the real tag refuses it.
//! `tests/javascript.rs` runs the same code over the real `crypto.subtle`, and
//! against `main`'s `aes.ts`.

use std::cell::{Cell, RefCell};
use std::future::ready;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use super::*;

/// What the future is ready with: the fake never waits.
fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => unreachable!("the fake settles at once"),
    }
}

/// What a derived key is made of.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Key {
    password: Vec<u8>,
    salt: Vec<u8>,
    iterations: u32,
}

/// A model of `crypto`: its "ciphertext" is the plaintext plus one, then a
/// 16-byte tag over the key and the IV.
#[derive(Default)]
struct Model {
    /// The byte the next random fill starts counting from.
    next_random: Cell<u8>,
    fail_random: Cell<bool>,
    /// The keys derived, in order.
    derived: RefCell<Vec<Key>>,
}

fn tag(key: &Key, iv: &[u8], body: &[u8]) -> [u8; TAG_LENGTH] {
    let mut tag = [0_u8; TAG_LENGTH];
    let parts = key.password.iter().chain(&key.salt).chain(iv).chain(body);
    for (at, byte) in parts.enumerate() {
        tag[at % TAG_LENGTH] = tag[at % TAG_LENGTH]
            .wrapping_mul(31)
            .wrapping_add(*byte)
            .wrapping_add(1);
    }
    // The rounds are part of the tag: 100k and 600k do not open each other's.
    let rounds = key.iterations.to_le_bytes();
    for (at, byte) in tag.iter_mut().enumerate() {
        *byte ^= rounds[at % 4];
    }
    tag
}

impl Crypto for Model {
    type Key = Key;

    fn random(&self, bytes: &mut [u8]) -> Result<(), Failed> {
        if self.fail_random.get() {
            return Err(Failed);
        }
        for byte in bytes {
            *byte = self.next_random.get();
            self.next_random.set(self.next_random.get().wrapping_add(1));
        }
        Ok(())
    }

    fn derive(
        &self,
        password: &[u8],
        salt: &[u8],
        iterations: u32,
    ) -> impl Future<Output = Result<Key, Failed>> {
        let key = Key {
            password: password.to_vec(),
            salt: salt.to_vec(),
            iterations,
        };
        self.derived.borrow_mut().push(key.clone());
        ready(Ok(key))
    }

    fn encrypt(
        &self,
        key: &Key,
        iv: &[u8],
        plaintext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>> {
        let mut out: Vec<u8> = plaintext.iter().map(|byte| byte.wrapping_add(1)).collect();
        let tag = tag(key, iv, &out);
        out.extend_from_slice(&tag);
        ready(Ok(out))
    }

    fn decrypt(
        &self,
        key: &Key,
        iv: &[u8],
        ciphertext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>> {
        ready(open_model(key, iv, ciphertext))
    }
}

/// The model's decryption: the body, if the tag over it is the one for this key
/// and IV.
fn open_model(key: &Key, iv: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, Failed> {
    let split = ciphertext.len().checked_sub(TAG_LENGTH).ok_or(Failed)?;
    let (body, found) = ciphertext.split_at(split);
    if found != tag(key, iv, body) || iv.len() != IV_LENGTH || key.salt.len() != SALT_LENGTH {
        return Err(Failed);
    }
    Ok(body.iter().map(|byte| byte.wrapping_sub(1)).collect())
}

fn seal(plaintext: &str, password: &str) -> String {
    now(encrypt(&Model::default(), plaintext, password)).unwrap()
}

fn open(blob: &str, password: &str) -> Result<String, Failed> {
    now(decrypt(&Model::default(), blob, password))
}

/// A blob in the legacy layout, as `main` wrote it before v2.
fn legacy(plaintext: &str, password: &str, salt: [u8; SALT_LENGTH]) -> String {
    let model = Model::default();
    let iv = [7_u8; IV_LENGTH];
    let key = now(model.derive(password.as_bytes(), &salt, ITERATIONS_V1)).unwrap();
    let ciphertext = now(model.encrypt(&key, &iv, plaintext.as_bytes())).unwrap();
    let mut blob = salt.to_vec();
    blob.extend_from_slice(&iv);
    blob.extend_from_slice(&ciphertext);
    btoa(&blob)
}

// --- what is written ---

#[test]
fn a_blob_is_base64_of_the_version_the_salt_the_iv_and_the_ciphertext() {
    let blob = atob(&seal("hello", "pw")).unwrap();
    // 1 + 16 + 12 + 5 + the tag.
    assert_eq!(blob.len(), 1 + SALT_LENGTH + IV_LENGTH + 5 + TAG_LENGTH);
    assert_eq!(blob[0], VERSION_V2);
    // The model's random counts up: the salt is drawn first, then the IV.
    assert_eq!(blob[1..17], (0..16).collect::<Vec<u8>>());
    assert_eq!(blob[17..29], (16..28).collect::<Vec<u8>>());
    let plaintext_plus_one: Vec<u8> = "hello".bytes().map(|byte| byte + 1).collect();
    assert_eq!(blob[29..34], plaintext_plus_one);
}

#[test]
fn it_is_written_with_the_v2_rounds_from_the_passwords_utf8_and_that_salt() {
    let model = Model::default();
    let blob = now(encrypt(&model, "text", "pässword")).unwrap();
    let derived = model.derived.borrow();
    assert_eq!(derived.len(), 1);
    assert_eq!(derived[0].iterations, 600_000);
    assert_eq!(derived[0].password, "pässword".as_bytes());
    assert_eq!(derived[0].salt, atob(&blob).unwrap()[1..17]);
}

#[test]
fn the_text_is_encrypted_as_utf8() {
    let blob = atob(&seal("é🚀", "pw")).unwrap();
    let body = &blob[29..blob.len() - TAG_LENGTH];
    let expected: Vec<u8> = "é🚀".bytes().map(|byte| byte + 1).collect();
    assert_eq!(body, expected);
}

#[test]
fn a_text_of_nothing_is_encrypted_to_the_tag_alone() {
    let blob = atob(&seal("", "pw")).unwrap();
    assert_eq!(blob.len(), 1 + SALT_LENGTH + IV_LENGTH + TAG_LENGTH);
    assert_eq!(open(&seal("", "pw"), "pw"), Ok(String::new()));
}

/// `should produce different ciphertexts for same input (random salt/iv)`: each
/// blob draws its own salt and IV.
#[test]
fn the_same_text_and_password_give_a_different_blob_each_time() {
    let model = Model::default();
    let first = now(encrypt(&model, "test", "pass")).unwrap();
    let second = now(encrypt(&model, "test", "pass")).unwrap();
    assert_ne!(first, second);
    assert_eq!(open(&first, "pass"), Ok("test".to_owned()));
    assert_eq!(open(&second, "pass"), Ok("test".to_owned()));
}

#[test]
fn a_failing_random_is_a_failed_encryption() {
    let model = Model::default();
    model.fail_random.set(true);
    assert_eq!(now(encrypt(&model, "text", "pw")), Err(Failed));
    assert!(model.derived.borrow().is_empty(), "no key is derived");
}

mod read;
