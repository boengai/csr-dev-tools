//! The differential test: `qr_png_data_url` and `qr_svg_string` against what
//! `main`'s `qrcode` wasm package answered in Node, over
//! `javascript/corpus.json`, which `javascript/corpus.mjs` writes. The corpus
//! holds the texts of `main`'s spec, its journey and what a person types
//! (URLs, Wi-Fi codes, markup, other scripts, emoji, blank text), each under the
//! four error-correction levels; every length from 1 to 40; the capacities of five
//! versions and the lengths on either side of them; texts over the largest
//! capacity; an error-correction level that is not one; empty text; and
//! every size and three colour pairs under one text. A case holds what `main` answered:
//! the SHA-256 of the SVG, and of the PNG's header and pixels (its compressed
//! bytes depend on the zlib backend), or the message it threw.

use std::io::Read;

use flate2::read::ZlibDecoder;
use logic_qrcode::{qr_png_data_url, qr_svg_string};
use logic_shared::{bytes_to_hex, sha256};
use serde::Deserialize;

/// A text, or the printable text of that many bytes.
#[derive(Deserialize)]
#[serde(untagged)]
enum Data {
    Text(String),
    Payload { payload: usize },
}

#[derive(Deserialize)]
struct Case {
    data: Data,
    size: u32,
    fg: String,
    bg: String,
    ec: String,
    png: Option<String>,
    svg: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

fn corpus() -> Option<Corpus> {
    serde_json::from_str(include_str!("javascript/corpus.json")).ok()
}

/// Printable ASCII that differs from byte to byte, as `corpus.mjs` writes it.
fn printable(length: usize) -> String {
    let characters: Vec<char> = (' '..='~').collect();
    (0..length)
        .map(|i| characters[(i * 7 + i / 95) % characters.len()])
        .collect()
}

fn sha_hex(bytes: &[u8]) -> String {
    bytes_to_hex(&sha256::compute(bytes))
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bytes, mut held, mut bits) = (Vec::new(), 0u32, 0);
    for symbol in text.trim_end_matches('=').bytes() {
        let value = ALPHABET.iter().position(|&known| known == symbol)?;
        held = held * 64 + u32::try_from(value).ok()?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from(held >> bits).ok()?);
            held %= 1 << bits;
        }
    }
    Some(bytes)
}

/// The SHA-256 of a PNG's header and inflated pixels, as `corpus.mjs` takes it.
fn pixels_digest(url: &str) -> Option<String> {
    let png = unbase64(url.strip_prefix("data:image/png;base64,")?)?;
    let length = usize::try_from(u32::from_be_bytes(png.get(33..37)?.try_into().ok()?)).ok()?;
    let mut pixels = png.get(16..29)?.to_vec();
    ZlibDecoder::new(png.get(41..41 + length)?)
        .read_to_end(&mut pixels)
        .ok()?;
    Some(sha_hex(&pixels))
}

#[test]
fn every_case_is_what_main_answered() {
    let cases = corpus().unwrap().cases;
    assert_eq!(cases.len(), 494, "the corpus lost its cases");
    for case in cases {
        let text = match &case.data {
            Data::Text(text) => text.clone(),
            Data::Payload { payload } => printable(*payload),
        };
        let at = format!(
            "{:?} at {}px, {} on {}, level {:?}",
            text.chars().take(40).collect::<String>(),
            case.size,
            case.fg,
            case.bg,
            case.ec
        );
        let png = qr_png_data_url(&text, case.size, &case.fg, &case.bg, &case.ec);
        let svg = qr_svg_string(&text, case.size, &case.fg, &case.bg, &case.ec);
        if let Some(error) = case.error {
            assert_eq!(png.err(), Some(error.clone()), "PNG, {at}");
            assert_eq!(svg.err(), Some(error), "SVG, {at}");
        } else {
            assert_eq!(pixels_digest(&png.unwrap()), case.png, "PNG, {at}");
            assert_eq!(
                Some(sha_hex(svg.unwrap().as_bytes())),
                case.svg,
                "SVG, {at}"
            );
        }
    }
}
