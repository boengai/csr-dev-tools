//! The differential test: the PEM and the size check against what `main`'s
//! `arrayBufferToPem` and `RsaKeyGenerator.tsx` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus, running
//! `main`'s own function on fixed DER of every length up to 199 bytes and of
//! the lengths a browser exports.

use logic_rsa::{key_bits, pem};
use serde::Deserialize;

#[derive(Deserialize)]
struct Block {
    der: String,
    label: String,
    pem: String,
}

#[derive(Deserialize)]
struct Size {
    size: f64,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Corpus {
    pems: Vec<Block>,
    sizes: Vec<Size>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

fn bytes(hex: &str) -> Vec<u8> {
    let digits: Vec<u32> = hex.chars().filter_map(|digit| digit.to_digit(16)).collect();
    digits
        .chunks(2)
        .filter_map(|pair| u8::try_from(pair[0] * 16 + pair[1]).ok())
        .collect()
}

#[test]
fn the_blocks_are_the_ones_main_writes() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.pems.len() > 200, "the corpus lost its inputs");
    for block in corpus.pems {
        let der = bytes(&block.der);
        assert_eq!(
            pem(&der, &block.label),
            block.pem,
            "{} bytes as {}",
            der.len(),
            block.label
        );
    }
}

#[test]
fn the_sizes_are_refused_as_main_refuses_them() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.sizes.len() > 10);
    for case in corpus.sizes {
        assert_eq!(key_bits(case.size).err(), case.error, "{}", case.size);
    }
}
