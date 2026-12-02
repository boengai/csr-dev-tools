//! `crypto.subtle` in a Node process (`webcrypto.mjs`), as the `Crypto` that
//! tests/javascript.rs gives `logic-aes`.

use std::cell::{Cell, RefCell};
use std::fmt::Write as _;
use std::future::Future;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use logic_aes::{Crypto, Failed};
use serde_json::{Value, json};

pub(crate) fn script(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/javascript")
        .join(name)
        .display()
        .to_string()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap_or(());
        text
    })
}

fn unhex(text: &str) -> Vec<u8> {
    let nibble = |digit: u8| {
        char::from(digit)
            .to_digit(16)
            .map_or(0, |value| u8::try_from(value).unwrap_or(0))
    };
    text.as_bytes()
        .chunks(2)
        .map(|pair| nibble(pair[0]) << 4 | nibble(pair[1]))
        .collect()
}

/// `crypto.subtle` in a Node process that answers one request a line, and a
/// counter for the salts and IVs, which is the test's to seed.
pub(crate) struct Node {
    child: Child,
    stdin: RefCell<ChildStdin>,
    stdout: RefCell<BufReader<ChildStdout>>,
    seed: Cell<u32>,
}

impl Node {
    pub(crate) fn start(seed: u32) -> Self {
        let mut child = Command::new("node")
            .arg(script("webcrypto.mjs"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("node is on the path");
        let stdin = RefCell::new(child.stdin.take().unwrap());
        let stdout = RefCell::new(BufReader::new(child.stdout.take().unwrap()));
        Self {
            child,
            stdin,
            stdout,
            seed: Cell::new(seed),
        }
    }

    /// Node's answer to one request.
    fn exchange(&self, request: &Value) -> Value {
        writeln!(self.stdin.borrow_mut(), "{request}").unwrap();
        let mut line = String::new();
        self.stdout.borrow_mut().read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn ask(&self, op: &str, key: &Key, iv: &[u8], data: &[u8]) -> Result<Vec<u8>, Failed> {
        let answer = self.exchange(&json!({
            "op": op, "password": hex(&key.0), "salt": hex(&key.1),
            "iterations": key.2, "iv": hex(iv), "data": hex(data),
        }));
        match answer["data"].as_str() {
            Some(data) if answer["ok"] == true => Ok(unhex(data)),
            _ => Err(Failed),
        }
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.child.kill().unwrap_or(());
    }
}

/// The password, the salt and the rounds.
pub(crate) struct Key(Vec<u8>, Vec<u8>, u32);

impl Crypto for Node {
    type Key = Key;

    fn random(&self, bytes: &mut [u8]) -> Result<(), Failed> {
        for byte in bytes {
            // A linear congruential generator: the salts differ between
            // blobs, and the test is the same on every run.
            self.seed.set(
                self.seed
                    .get()
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223),
            );
            *byte = self.seed.get().to_be_bytes()[0];
        }
        Ok(())
    }

    fn derive(
        &self,
        password: &[u8],
        salt: &[u8],
        iterations: u32,
    ) -> impl Future<Output = Result<Key, Failed>> {
        std::future::ready(Ok(Key(password.to_vec(), salt.to_vec(), iterations)))
    }

    fn encrypt(
        &self,
        key: &Key,
        iv: &[u8],
        plaintext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>> {
        std::future::ready(self.ask("encrypt", key, iv, plaintext))
    }

    fn decrypt(
        &self,
        key: &Key,
        iv: &[u8],
        ciphertext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>> {
        std::future::ready(self.ask("decrypt", key, iv, ciphertext))
    }
}
