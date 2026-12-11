//! #821 items 2 to 4, as `main` fixed them in #1025: what a file is read as,
//! what is empty, and a result of zero bytes.

use super::PERSON;
use crate::codec::{Action, Input, Outcome, download, run};
use crate::upload::{Upload, read_upload};

fn input<'a>(source: &'a str, format: &'a str) -> Input<'a> {
    Input {
        schema: PERSON,
        message_type: "Person",
        source,
        format,
    }
}

const BYTES: [u8; 4] = [0x30, 0x38, 0x30, 0x31];

fn source_of(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

#[test]
fn a_pb_or_bin_file_is_binary_even_when_every_byte_is_a_hex_digit() {
    for name in ["a.pb", "a.bin", "A.PB", "dir.v1/a.Bin"] {
        let read = read_upload(Action::Decode, name, &BYTES);
        assert_eq!(read.format.as_deref(), Some("binary"), "{name}");
        assert_eq!(read.source, "0801", "{name}");
        assert_eq!(
            read.notice.as_deref(),
            Some("Read as binary. Pick Hex or Base64 if the file holds that text."),
            "{name}"
        );
    }
    // The same bytes, byte for byte, as the file holds, not as UTF-8 text.
    let read = read_upload(Action::Decode, "a.pb", &[0x0a, 0xff, 0x80]);
    assert_eq!(read.source, source_of(&[0x0a, 0xff, 0x80]));
}

#[test]
fn any_other_file_is_detected_from_its_text() {
    for name in ["a.txt", "a.protobuf", "pb", "a.pb.txt", "a.pbx", ""] {
        let read = read_upload(Action::Decode, name, &BYTES);
        assert_eq!(read.format.as_deref(), Some("hex"), "{name}");
        assert_eq!(read.notice.as_deref(), Some("Auto-detected format: hex"));
    }
    let read = read_upload(Action::Decode, "a.txt", b"CgVBbGljZRAeGAE=");
    assert_eq!(read.format.as_deref(), Some("base64"));
    assert_eq!(read.source, "CgVBbGljZRAeGAE=");
    let bytes = [0x0a, 0x05, 0xff, 0x01];
    let read = read_upload(Action::Decode, "a.txt", &bytes);
    assert_eq!(read.format.as_deref(), Some("binary"));
    assert_eq!(read.source, source_of(&bytes));
}

/// No protobuf message starts with those bytes, so the file is text, and its
/// byte-order mark is not part of the text.
#[test]
fn a_pb_file_that_starts_with_a_byte_order_mark_is_text() {
    let read = read_upload(Action::Decode, "a.pb", b"\xEF\xBB\xBF0801");
    assert_eq!(
        read,
        Upload {
            format: Some("hex".to_owned()),
            notice: Some("Auto-detected format: hex".to_owned()),
            source: "0801".to_owned(),
        }
    );
}

#[test]
fn an_encode_upload_is_the_text_of_the_file_with_no_format_or_notice() {
    for name in ["a.json", "a.pb"] {
        let read = read_upload(Action::Encode, name, b"\xEF\xBB\xBF{\"a\":1}");
        assert_eq!(
            read,
            Upload {
                format: None,
                notice: None,
                source: "{\"a\":1}".to_owned(),
            }
        );
    }
}

fn whitespace_source(action: Action, format: &str) -> bool {
    let source = Input {
        schema: PERSON,
        message_type: "Person",
        source: " \u{a0}",
        format,
    };
    source.is_empty(action)
}

#[test]
fn binary_bytes_to_decode_are_empty_only_when_there_are_none() {
    assert!(!whitespace_source(Action::Decode, "binary"));
    let nothing = Input {
        source: "",
        ..input("", "binary")
    };
    assert!(nothing.is_empty(Action::Decode));
    // Hex and Base64 text, and a JSON source, still trim.
    assert!(whitespace_source(Action::Decode, "hex"));
    assert!(whitespace_source(Action::Decode, "base64"));
    assert!(whitespace_source(Action::Encode, "binary"));
    assert!(whitespace_source(Action::Encode, "hex"));
}

/// Field 4, varint 32 is the two bytes `0x20 0x20`, which look like nothing.
#[test]
fn whitespace_bytes_are_decoded() {
    let schema = "message M { int32 d = 4; }";
    let bytes = Input {
        schema,
        message_type: "M",
        source: "  ",
        format: "binary",
    };
    let Outcome::Done(text) = run(Action::Decode, bytes) else {
        unreachable!("whitespace bytes are a message")
    };
    assert!(text.contains("\"d\": 32"), "{text}");
    let text = Input {
        format: "hex",
        ..bytes
    };
    assert_eq!(run(Action::Decode, text), Outcome::Empty);
}

/// A message with no fields set is zero bytes, which is a result.
#[test]
fn an_empty_message_encodes_to_zero_bytes_in_each_format() {
    for format in ["base64", "hex", "binary"] {
        let empty = Input {
            source: "{}",
            ..input("{}", format)
        };
        assert_eq!(
            run(Action::Encode, empty),
            Outcome::Done(String::new()),
            "{format}"
        );
    }
}

#[test]
fn a_result_of_zero_bytes_downloads_as_an_empty_file() {
    let binary = download(Action::Encode, "", "Person", "binary", 7);
    assert_eq!(binary.name, "encoded_Person_7.pb");
    assert_eq!(binary.bytes, [] as [u8; 0]);
    let text = download(Action::Encode, "", "Person", "hex", 7);
    assert_eq!(text.name, "encoded_Person_7.pb.txt");
    assert_eq!(text.bytes, [] as [u8; 0]);
}
