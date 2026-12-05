//! The differential test: the saving, the download name and the quality text
//! against what `main`'s Image Compressor (`ImageCompressor.tsx`) answered in
//! Node, over `javascript/corpus.json`. `javascript/corpus.mjs` writes the
//! corpus, with each expression as the component writes it. It covers the ties
//! of a percent, a source of no size, names with no extension, and the two
//! texts the number box passes that are not whole numbers.

use logic_image_compress::{download_name, percent_smaller, quality_from_text, quality_text};
use serde::Deserialize;

#[derive(Deserialize)]
struct SavingRow {
    source: u64,
    result: u64,
    saving: Option<u32>,
}

#[derive(Deserialize)]
struct NameRow {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    download: String,
}

#[derive(Deserialize)]
struct QualityRow {
    text: String,
    number: Option<f64>,
    label: String,
}

#[derive(Deserialize)]
struct Corpus {
    savings: Vec<SavingRow>,
    names: Vec<NameRow>,
    qualities: Vec<QualityRow>,
}

#[test]
fn the_saving_is_said_as_javascript_says_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.savings.len() > 500);
    for case in corpus.savings {
        assert_eq!(
            percent_smaller(case.source, case.result),
            case.saving,
            "{} to {}",
            case.source,
            case.result
        );
    }
}

#[test]
fn the_download_is_named_as_javascript_names_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.names.len() > 200);
    for case in corpus.names {
        assert_eq!(
            download_name(&case.name, &case.kind),
            case.download,
            "{:?} as {:?}",
            case.name,
            case.kind
        );
    }
}

#[test]
fn the_quality_is_read_and_written_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.qualities.len() > 100);
    for case in corpus.qualities {
        let number = quality_from_text(&case.text);
        match case.number {
            Some(expected) => assert_eq!(number.to_bits(), expected.to_bits(), "{:?}", case.text),
            None => assert!(number.is_nan(), "{:?}", case.text),
        }
        assert_eq!(quality_text(number), case.label, "{:?}", case.text);
    }
}
