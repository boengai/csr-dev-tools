//! The differential test for the blob, both ways, against `javascript/aes.ts`,
//! the React build's code (ADR-0041), run in Node (it needs `node` on the path):
//!
//! 1. Blobs `aesEncrypt` made in Node, and legacy v1 blobs written as `main`
//!    wrote them before v2 (one whose salt begins with the version byte, which
//!    is read as v2 first), are decrypted by `logic_aes::decrypt`.
//! 2. Blobs `logic_aes::encrypt` made are decrypted by `aesDecrypt`.
//!
//! Each case is also given what `aesDecrypt` answers for it, a wrong password,
//! a blob cut short, a changed byte and text that is not Base64 included, and
//! `logic_aes` must give the same: the text, or nothing.
//!
//! The primitives are Node's `crypto.subtle` (`javascript/webcrypto.mjs`),
//! under the parameters of `aes.ts`, as the browser's are in the Tool. What is
//! tested is the layout, the version dispatch and the Base64.

#![cfg(test)]

#[path = "javascript/node.rs"]
mod node;

use std::future::Future;
use std::io::Write;
use std::pin::pin;
use std::process::{Command, Stdio};
use std::task::{Context, Poll, Waker};

use logic_aes::{Failed, decrypt, encrypt};
use logic_base64_codec::{atob, btoa};
use serde_json::{Value, json};

use self::node::{Node, hex, script};

fn react_command() -> Command {
    let mut node = Command::new("node");
    node.arg(script("react.mjs"));
    node
}

/// `aes.ts`'s answers to `requests`, one for each, in order.
fn react(requests: &[Value]) -> Vec<Value> {
    let mut child = react_command()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("node is on the path");
    // The pipe closes when it is dropped, at the end of the statement: that is
    // what tells the script the requests are all there.
    child
        .stdin
        .take()
        .unwrap()
        .write_all(Value::Array(requests.to_vec()).to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "react.mjs failed");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => unreachable!("Node answers at once"),
    }
}

const PLAINTEXTS: [&str; 7] = [
    "hello",
    "top secret",
    "こんにちは 🚀 é",
    "a\nb\tc\r\nd",
    "{\"name\":\"John\",\"age\":30}",
    "\u{feff}starts with a byte order mark",
    "x",
];
const PASSWORDS: [&str; 4] = [
    "hunter2",
    "pässwörd 🔑",
    "p",
    "a long password that is longer than a block of a hash",
];

#[test]
fn what_aes_ts_encrypts_decrypts_in_rust_and_what_it_refuses_is_refused() {
    // Blobs from `aesEncrypt`, and the legacy layout, one with a salt that
    // begins with the version byte.
    let mut made = Vec::new();
    let mut passwords = Vec::new();
    for (at, plaintext) in PLAINTEXTS.iter().enumerate() {
        made.push(json!({"op": "encrypt", "plaintext": plaintext, "password": PASSWORDS[at % 4]}));
        passwords.push(PASSWORDS[at % 4]);
    }
    let salts = [
        [7_u8; 16],
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
        [1; 16],
    ];
    for (at, salt) in salts.iter().enumerate() {
        made.push(json!({
            "op": "legacy", "plaintext": PLAINTEXTS[at], "password": PASSWORDS[at % 4],
            "salt": hex(salt), "iv": hex(&[9_u8; 12]),
        }));
        passwords.push(PASSWORDS[at % 4]);
    }
    let blobs: Vec<String> = react(&made)
        .iter()
        .map(|made| made["blob"].as_str().unwrap().to_owned())
        .collect();

    // What each is asked for: the right password, a wrong one, every kind of
    // damage, and what is not Base64.
    let mut asked: Vec<(String, String)> = Vec::new();
    for (at, blob) in blobs.iter().enumerate() {
        let password = passwords[at].to_owned();
        let bytes = atob(blob).unwrap();
        asked.push((blob.clone(), password.clone()));
        asked.push((blob.clone(), "wrong".to_owned()));
        asked.push((btoa(&bytes[..bytes.len() - 1]), password.clone()));
        asked.push((btoa(&bytes[..20]), password.clone()));
        let mut flipped = bytes.clone();
        flipped[bytes.len() - 1] ^= 1;
        asked.push((btoa(&flipped), password.clone()));
        let mut flipped = bytes.clone();
        flipped[20] ^= 0x80;
        asked.push((btoa(&flipped), password.clone()));
        asked.push((format!(" {}\n", blob.trim_end_matches('=')), password));
    }
    for junk in ["", "!!! not base64 !!!", "AA", "AAAA"] {
        asked.push((junk.to_owned(), "pw".to_owned()));
    }
    let requests: Vec<Value> = asked
        .iter()
        .map(|(blob, password)| json!({"op": "decrypt", "blob": blob, "password": password}))
        .collect();
    let expected = react(&requests);

    let crypto = Node::start(1);
    let (mut opened, mut refused) = (0, 0);
    for ((blob, password), expected) in asked.iter().zip(&expected) {
        let got = now(decrypt(&crypto, blob, password));
        if let Some(text) = expected["text"].as_str().filter(|_| expected["ok"] == true) {
            assert_eq!(got.as_deref(), Ok(text), "{blob} under {password}");
            opened += 1;
        } else {
            assert_eq!(got, Err(Failed), "{blob} under {password}");
            refused += 1;
        }
    }
    // The cases are not all one kind: the right password opens, the rest refuse.
    assert!(opened >= 2 * blobs.len(), "{opened} opened");
    assert!(refused >= 5 * blobs.len(), "{refused} refused");
}

#[test]
fn what_rust_encrypts_decrypts_in_aes_ts() {
    let crypto = Node::start(42);
    let mut blobs = Vec::new();
    for (at, plaintext) in PLAINTEXTS.iter().enumerate() {
        let password = PASSWORDS[at % 4];
        let blob = now(encrypt(&crypto, plaintext, password)).unwrap();
        // The layout `main` writes: the version byte, the salt, the IV, the
        // ciphertext and its tag, and nothing more.
        let bytes = atob(&blob).unwrap();
        assert_eq!(bytes[0], 1);
        assert_eq!(bytes.len(), 1 + 16 + 12 + plaintext.len() + 16);
        blobs.push((blob, password, *plaintext));
    }
    // Two blobs of the same text differ: the salt and the IV are drawn.
    let again = now(encrypt(&crypto, PLAINTEXTS[0], PASSWORDS[0])).unwrap();
    assert_ne!(again, blobs[0].0);
    blobs.push((again, PASSWORDS[0], PLAINTEXTS[0]));

    let mut requests: Vec<Value> = blobs
        .iter()
        .map(|(blob, password, _)| json!({"op": "decrypt", "blob": blob, "password": password}))
        .collect();
    requests.push(json!({"op": "decrypt", "blob": blobs[0].0, "password": "wrong"}));
    let answers = react(&requests);
    for ((blob, _, plaintext), answer) in blobs.iter().zip(&answers) {
        assert_eq!(answer["ok"], true, "aes.ts refused {blob}");
        // `TextDecoder` drops a byte order mark that the text began with.
        let expected = plaintext.strip_prefix('\u{feff}').unwrap_or(plaintext);
        assert_eq!(answer["text"], expected, "{blob}");
    }
    assert_eq!(
        answers[blobs.len()]["ok"],
        false,
        "a wrong password gives nothing in aes.ts too"
    );
}
