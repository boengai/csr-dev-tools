//! The differential test for the sizes: `format_file_size` against what `main`'s
//! `formatFileSize` (`src/utils/file.ts`) answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where `toFixed` and Rust's `{:.1}` differ: a tie, which `toFixed`
//! rounds up and Rust to even. `format_base64_size` has the same thresholds and
//! units, with `chars` for `B`.

use logic_image_base64::{format_base64_size, format_file_size};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    bytes: u64,
    text: String,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[test]
fn a_file_size_is_written_as_javascript_writes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 500, "the corpus is not empty");
    for case in corpus.cases {
        assert_eq!(format_file_size(case.bytes), case.text, "{}", case.bytes);
    }
}

#[test]
fn a_base64_length_is_written_as_a_file_size_is_with_chars_for_bytes() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    for case in corpus.cases {
        let length = usize::try_from(case.bytes).unwrap();
        assert_eq!(
            format_base64_size(length),
            case.text.replacen(" B", " chars", 1),
            "{length}"
        );
    }
}
