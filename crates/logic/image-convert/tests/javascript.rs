//! The differential test: the name of a result, the quality options and the
//! test of whether a file needs the encoder, against what `main`'s Image
//! Converter (`parseFileName`, `ImageQualitySelectInput.tsx`, `processImage`)
//! answered in Node, over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus, with each function as `main` has it. It covers names with
//! many dots, no dot, a trailing dot, characters outside the basic plane, and
//! a name of 300 characters.

use logic_image_convert::{
    format_of, needs_encoding, output_name, quality_number, quality_options,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct NameRow {
    name: String,
    mime: String,
    extension: String,
    now: i64,
    result: String,
}

#[derive(Deserialize)]
struct OptionRow {
    label: String,
    value: String,
    number: f64,
}

#[derive(Deserialize)]
struct EncodingRow {
    source: String,
    target: String,
    quality: f64,
    encode: bool,
}

#[derive(Deserialize)]
struct Corpus {
    names: Vec<NameRow>,
    options: Vec<OptionRow>,
    encoding: Vec<EncodingRow>,
}

#[test]
fn a_result_is_named_as_javascript_names_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.names.len() > 150);
    for case in corpus.names {
        assert_eq!(
            format_of(&case.mime).map(|format| format.extension),
            Some(case.extension.as_str())
        );
        assert_eq!(
            output_name(&case.name, &case.extension, case.now),
            case.result,
            "{:?} as {}",
            case.name,
            case.mime
        );
    }
}

#[test]
fn the_quality_options_are_main_s_and_read_back_as_javascript_reads_them() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    let options = quality_options();
    assert_eq!(options.len(), corpus.options.len());
    for (ours, theirs) in options.iter().zip(&corpus.options) {
        assert_eq!(ours.0, theirs.value);
        assert_eq!(ours.1, theirs.label);
        assert_eq!(quality_number(&ours.0).to_bits(), theirs.number.to_bits());
    }
}

#[test]
fn a_file_is_encoded_when_main_encodes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.encoding.len() > 800);
    for case in corpus.encoding {
        assert_eq!(
            needs_encoding(&case.source, &case.target),
            case.encode,
            "{:?} to {} at {}",
            case.source,
            case.target,
            case.quality
        );
    }
}
