//! The differential test ADR-0033 §1 asks of an engine that replaces a
//! library: `zip_store` against what jszip wrote for the same files, over the
//! corpus in `jszip/corpus.json`. `jszip/corpus.mjs` writes the corpus with
//! Node and the repository's own jszip, with the clock pinned.
//!
//! Both archives are read by the strict reader (`reader.rs`) and
//! compared entry by entry: name, order, method, DOS date and time, CRC-32 and
//! bytes. The headers' other fields differ on purpose (crate docs), and the
//! reader checks each archive is a plain store one.

use super::reader;
use logic_zip::{ZipTime, zip_store};
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    millis: i64,
    entries: Vec<Item>,
    archive: String,
}

#[derive(Deserialize)]
struct Item {
    path: String,
    bytes: String,
}

fn unhex(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn every_archive_holds_what_jszips_holds() {
    let corpus: Corpus = serde_json::from_str(include_str!("../jszip/corpus.json")).unwrap();
    assert!(corpus.cases.len() >= 19, "the corpus lost its cases");
    for case in corpus.cases {
        let entries: Vec<(String, Vec<u8>)> = case
            .entries
            .iter()
            .map(|item| (item.path.clone(), unhex(&item.bytes)))
            .collect();
        let ours = zip_store(&entries, ZipTime::from_unix_millis(case.millis)).unwrap();
        let theirs = unhex(&case.archive);

        let ours = reader::read(&ours).unwrap_or_else(|why| panic!("{}: ours: {why}", case.name));
        let theirs =
            reader::read(&theirs).unwrap_or_else(|why| panic!("{}: jszip's: {why}", case.name));
        assert_eq!(ours, theirs, "{}", case.name);
    }
}
