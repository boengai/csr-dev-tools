//! The differential test: logic-data-uri against what `main`'s own functions
//! (`src/utils/data-uri.ts`, `parseDataUrlToBlob` of `src/utils/file.ts`, and
//! `getMimeExtension` of the Tool) answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers the type and the encoding a file is given, a file of no type, the
//! size warning at its edge, a name with markup, text and binary bytes, Unicode
//! text, white space around a pasted URI that JavaScript's `trim` takes off and
//! Rust's does not, and the data a `fetch` of the URI answers.

use logic_data_uri::{
    encode_file, extension, file_bytes, is_css_compatible_mime_type, is_image_mime_type,
    is_valid_data_uri, parse_data_uri, trim,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    #[serde(rename = "decodeCases")]
    decode: Vec<DecodeCase>,
    #[serde(rename = "fileCases")]
    files: Vec<FileCase>,
    #[serde(rename = "mimeCases")]
    mimes: Vec<MimeCase>,
}

#[derive(Deserialize)]
struct DecodeCase {
    bytes: Option<String>,
    input: String,
    parsed: Option<Parsed>,
    trimmed: String,
    valid: bool,
}

#[derive(Deserialize)]
struct Parsed {
    data: String,
    #[serde(rename = "decodedSize")]
    decoded_size: u64,
    encoding: String,
    extension: String,
    #[serde(rename = "isImage")]
    is_image: bool,
    #[serde(rename = "mimeType")]
    mime_type: String,
    #[serde(rename = "previewUri")]
    preview_uri: Option<String>,
}

#[derive(Deserialize)]
struct FileCase {
    bytes: String,
    #[serde(rename = "fileType")]
    file_type: String,
    name: String,
    repeat: usize,
    result: FileResult,
}

#[derive(Deserialize)]
struct FileResult {
    #[serde(rename = "cssUrl")]
    css_url: Option<String>,
    #[serde(rename = "dataUri")]
    data_uri: Option<String>,
    #[serde(rename = "encodedSize")]
    encoded_size: u64,
    #[serde(rename = "htmlImgTag")]
    html_img_tag: Option<String>,
    #[serde(rename = "isImage")]
    is_image: Option<bool>,
    #[serde(rename = "isLargeFile")]
    is_large_file: bool,
    #[serde(rename = "mimeType")]
    mime_type: String,
    #[serde(rename = "originalSize")]
    original_size: u64,
}

#[derive(Deserialize)]
struct MimeCase {
    css: bool,
    extension: String,
    image: bool,
    #[serde(rename = "mimeType")]
    mime_type: String,
}

#[cfg(test)]
fn corpus() -> Corpus {
    serde_json::from_str(include_str!("javascript/corpus.json")).unwrap()
}

#[cfg(test)]
fn bytes_of(hex: &str) -> Vec<u8> {
    let digits: Vec<u32> = hex.chars().filter_map(|digit| digit.to_digit(16)).collect();
    digits
        .chunks(2)
        .map(|pair| u8::try_from(pair.iter().fold(0, |byte, digit| byte * 16 + digit)).unwrap())
        .collect()
}

#[test]
fn a_file_is_written_as_main_writes_it() {
    let corpus = corpus();
    assert!(corpus.files.len() > 150, "the corpus is not empty");
    for case in corpus.files {
        let bytes = bytes_of(&case.bytes).repeat(case.repeat);
        let result = encode_file(&case.name, &case.file_type, &bytes);
        let label = format!("{} {:?} {} bytes", case.name, case.file_type, bytes.len());
        let expected = case.result;
        assert_eq!(result.mime_type, expected.mime_type, "{label}");
        assert_eq!(result.original_size, expected.original_size, "{label}");
        assert_eq!(result.encoded_size, expected.encoded_size, "{label}");
        assert_eq!(result.is_large_file, expected.is_large_file, "{label}");
        // The big files hold their size, and not their text.
        if expected.data_uri.is_some() {
            assert_eq!(Some(result.data_uri), expected.data_uri, "{label}");
            assert_eq!(result.html_img_tag, expected.html_img_tag, "{label}");
            assert_eq!(result.css_url, expected.css_url, "{label}");
            assert_eq!(Some(result.is_image), expected.is_image, "{label}");
        }
    }
}

#[test]
fn a_pasted_uri_is_read_as_main_reads_it() {
    let corpus = corpus();
    assert!(corpus.decode.len() > 400, "the corpus is not empty");
    for case in corpus.decode {
        assert_eq!(trim(&case.input), case.trimmed, "trim of {:?}", case.input);
        let text = trim(&case.input);
        assert_eq!(is_valid_data_uri(text), case.valid, "{:?}", case.input);
        let parsed = parse_data_uri(text);
        match case.parsed {
            None => assert!(parsed.is_err(), "{:?}", case.input),
            Some(expected) => {
                let parsed = parsed.unwrap_or_else(|_| panic!("{:?} parses", case.input));
                assert_eq!(parsed.data, expected.data, "{:?}", case.input);
                assert_eq!(
                    parsed.decoded_size, expected.decoded_size,
                    "{:?}",
                    case.input
                );
                assert_eq!(parsed.encoding, expected.encoding, "{:?}", case.input);
                assert_eq!(parsed.is_image, expected.is_image, "{:?}", case.input);
                assert_eq!(parsed.mime_type, expected.mime_type, "{:?}", case.input);
                assert_eq!(parsed.preview_uri, expected.preview_uri, "{:?}", case.input);
                assert_eq!(
                    extension(&parsed.mime_type),
                    expected.extension,
                    "{:?}",
                    case.input
                );
            }
        }
    }
}

#[test]
fn the_file_a_uri_decodes_to_is_what_fetch_answers() {
    let wrong: Vec<String> = corpus()
        .decode
        .into_iter()
        .filter(|case| file_bytes(&case.trimmed) != case.bytes.as_deref().map(bytes_of))
        .map(|case| case.trimmed)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_type_is_sorted_as_main_sorts_it() {
    let corpus = corpus();
    assert!(corpus.mimes.len() > 30, "the corpus is not empty");
    for case in corpus.mimes {
        assert_eq!(
            is_image_mime_type(&case.mime_type),
            case.image,
            "{}",
            case.mime_type
        );
        assert_eq!(
            is_css_compatible_mime_type(&case.mime_type),
            case.css,
            "{}",
            case.mime_type
        );
        assert_eq!(
            extension(&case.mime_type),
            case.extension,
            "{}",
            case.mime_type
        );
    }
}
