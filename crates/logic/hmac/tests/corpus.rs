//! `generate` against Node's `WebCrypto`, the HMAC the browser has natively: a
//! corpus of messages and keys (empty and spaced, multi-line, Unicode, and
//! keys either side of each block size) under every hash and encoding.
//!
//! `corpus.tsv` is one line per case, `message`, `key`, algorithm, encoding and
//! the expected MAC, tab-separated, with `\n`, `\r`, `\t` and `\\` escaped in
//! the message and the key. It was written by Node 24's
//! `crypto.webcrypto.subtle`: `importKey('raw', key, { name: 'HMAC', hash })`,
//! then `sign('HMAC', key, message)`, as hex or `Buffer.toString('base64')`.

use logic_hmac::{Algorithm, Encoding, generate};

/// Undoes the escapes the corpus holds.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next() {
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some(other) => other,
            None => '\\',
        });
    }
    out
}

#[test]
fn every_case_of_the_corpus_is_what_webcrypto_signs() {
    let corpus = include_str!("corpus.tsv");
    let mut cases = 0;
    for line in corpus.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [message, key, algorithm, encoding, expected] = fields[..] else {
            panic!("a corpus line has five fields: {line}");
        };
        let algorithm = Algorithm::from_name(algorithm).expect("a hash it offers");
        let encoding = Encoding::from_name(encoding).expect("an encoding it offers");
        assert_eq!(
            generate(&unescape(message), &unescape(key), algorithm, encoding),
            expected,
            "{line}"
        );
        cases += 1;
    }
    assert_eq!(cases, 108);
}
