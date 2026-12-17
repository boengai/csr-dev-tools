//! What the Tool computes: `main`'s `ProtobufCodec.spec.ts` (the direction
//! profiles) and the schema's `computeFn` of its orchestrator.

use super::{PERSON, PERSON_JSON};
use crate::codec::{Action, Input, Outcome, Types, download, read_types, run, selected};
use crate::upload::utf8_text;

fn input<'a>(source: &'a str, format: &'a str) -> Input<'a> {
    Input {
        schema: PERSON,
        message_type: "Person",
        source,
        format,
    }
}

mod types {
    use super::*;

    #[test]
    fn a_blank_schema_has_no_types_and_no_error() {
        for schema in ["", "  \n\t ", "\u{feff}"] {
            assert_eq!(read_types(schema), Types::default(), "{schema:?}");
        }
    }

    #[test]
    fn the_top_level_messages_are_the_types_in_the_order_written() {
        let schema = "message A { message Inner { string x = 1; } }\nenum E { Z = 0; }\nmessage B { string y = 1; }";
        let types = read_types(schema);
        assert_eq!(types.names, ["A", "B"]);
        assert_eq!(types.error, None);
    }

    #[test]
    fn a_schema_with_no_message_has_none() {
        assert_eq!(read_types("syntax = \"proto3\";"), Types::default());
    }

    #[test]
    fn a_schema_that_does_not_parse_says_so_with_no_types() {
        let types = read_types("message M { string a = ; }");
        assert_eq!(types.names, Vec::<String>::new());
        let error = types.error.unwrap_or_default();
        assert!(error.starts_with("Schema error: "), "{error}");
    }
}

mod selection {
    use super::*;

    fn names() -> Vec<String> {
        ["A", "B"].map(str::to_owned).to_vec()
    }

    #[test]
    fn the_pick_stands_while_the_schema_has_it() {
        assert_eq!(selected(&names(), "B"), "B");
    }

    #[test]
    fn the_first_stands_in_for_a_pick_that_is_gone_or_never_made() {
        assert_eq!(selected(&names(), "C"), "A");
        assert_eq!(selected(&names(), ""), "A");
    }

    #[test]
    fn with_no_types_there_is_none() {
        assert_eq!(selected(&[], "A"), "");
    }
}

mod running {
    use super::*;

    #[test]
    fn nothing_to_run_is_no_outcome() {
        for (schema, message_type, source) in [
            ("", "Person", PERSON_JSON),
            ("  ", "Person", PERSON_JSON),
            (PERSON, "", PERSON_JSON),
            (PERSON, "Person", ""),
            (PERSON, "Person", " \n\t\u{feff}"),
        ] {
            let nothing = Input {
                schema,
                message_type,
                source,
                format: "base64",
            };
            assert!(nothing.is_empty(Action::Encode));
            assert_eq!(run(Action::Encode, nothing), Outcome::Empty);
        }
    }

    #[test]
    fn a_message_is_encoded_in_each_format() {
        let encode = |format| run(Action::Encode, input(PERSON_JSON, format));
        assert_eq!(encode("base64"), Outcome::Done("CgVBbGljZRAeGAE=".into()));
        assert_eq!(
            encode("hex"),
            Outcome::Done("0a05416c696365101e1801".into())
        );
        assert_eq!(
            encode("binary"),
            Outcome::Done("\n\u{5}Alice\u{10}\u{1e}\u{18}\u{1}".into())
        );
    }

    #[test]
    fn a_message_is_decoded_from_each_format() {
        let json = |outcome| match outcome {
            Outcome::Done(text) => serde_json::from_str::<serde_json::Value>(&text).ok(),
            _ => None,
        };
        let expected = serde_json::from_str::<serde_json::Value>(PERSON_JSON).ok();
        for (source, format) in [
            ("CgVBbGljZRAeGAE=", "base64"),
            ("0a05416c696365101e1801", "hex"),
            ("\n\u{5}Alice\u{10}\u{1e}\u{18}\u{1}", "binary"),
        ] {
            let decoded = run(Action::Decode, input(source, format));
            assert_eq!(json(decoded), expected, "{format}");
        }
    }

    #[test]
    fn a_failure_is_the_message_of_the_codec() {
        let invalid = run(Action::Encode, input("{not json", "base64"));
        assert!(matches!(&invalid, Outcome::Failed(message) if !message.is_empty()));
        let unknown = run(
            Action::Encode,
            Input {
                message_type: "Missing",
                ..input(PERSON_JSON, "base64")
            },
        );
        assert!(matches!(unknown, Outcome::Failed(_)));
        let malformed = run(Action::Decode, input("!!!invalid-base64!!!", "base64"));
        assert!(matches!(malformed, Outcome::Failed(_)));
    }

    /// What the codec makes of a format that is none of the three, which a
    /// saved value can hold: the answer of `main`'s own, as the corpus has it.
    #[test]
    fn a_format_the_codec_does_not_know_is_an_empty_result() {
        let unknown = run(Action::Encode, input(PERSON_JSON, "rot13"));
        assert_eq!(unknown, Outcome::Done(String::new()));
    }

    #[test]
    fn each_direction_names_what_it_failed_to_do() {
        assert_eq!(Action::Encode.fallback_error(), "Failed to encode protobuf");
        assert_eq!(Action::Decode.fallback_error(), "Failed to decode protobuf");
    }
}

mod downloads {
    use super::*;

    #[test]
    fn binary_output_downloads_as_bytes_with_an_octet_stream_type() {
        let file = download(Action::Encode, "\n\u{5}A\u{1ff}", "MyMessage", "binary", 7);
        assert_eq!(file.name, "encoded_MyMessage_7.pb");
        assert_eq!(file.mime_type, "application/octet-stream");
        // One byte a character, the low eight bits of each.
        assert_eq!(file.bytes, [0x0a, 0x05, 0x41, 0xff]);
    }

    #[test]
    fn other_output_downloads_as_text() {
        let file = download(Action::Encode, "dGVzdA==", "MyMessage", "base64", 7);
        assert_eq!(file.name, "encoded_MyMessage_7.pb.txt");
        assert_eq!(file.mime_type, "text/plain");
        assert_eq!(file.bytes, b"dGVzdA==");
        let hex = download(Action::Encode, "0a", "MyMessage", "hex", 7);
        assert_eq!(hex.name, "encoded_MyMessage_7.pb.txt");
    }

    #[test]
    fn a_decode_downloads_json_whatever_the_format() {
        for format in ["base64", "hex", "binary"] {
            let file = download(
                Action::Decode,
                "{\"bar\":\"hello\"}",
                "MyMessage",
                format,
                7,
            );
            assert_eq!(file.name, "decoded_MyMessage_7.json");
            assert_eq!(file.mime_type, "application/json");
            assert_eq!(file.bytes, b"{\"bar\":\"hello\"}");
        }
    }

    #[test]
    fn a_name_keeps_letters_digits_hyphens_and_underscores() {
        let file = download(Action::Decode, "{}", "a.b-C_9 é😀", "base64", 0);
        // The space, the accent and each of the emoji's two UTF-16 units, then the stamp.
        assert_eq!(file.name, "decoded_a_b-C_9_____0.json");
    }
}

mod text {
    use super::*;

    #[test]
    fn bytes_are_read_as_utf8_with_the_byte_order_mark_dropped() {
        assert_eq!(utf8_text(b"\xEF\xBB\xBF{\"a\":1}"), "{\"a\":1}");
        assert_eq!(utf8_text("é".as_bytes()), "é");
    }

    #[test]
    fn bytes_that_are_not_utf8_become_replacement_characters() {
        assert_eq!(utf8_text(&[0x0a, 0xff, 0x41]), "\n\u{fffd}A");
    }
}

mod profiles {
    use super::*;

    #[test]
    fn each_direction_has_its_own_labels() {
        assert_eq!(Action::Encode.title(), "Protobuf Encode");
        assert_eq!(Action::Decode.title(), "Protobuf Decode");
        assert_eq!(Action::Encode.upload_label(), "Upload JSON");
        assert_eq!(Action::Decode.upload_label(), "Upload .pb");
        assert_eq!(Action::Encode.upload_name(), "upload-json");
        assert_eq!(Action::Decode.upload_name(), "upload-pb");
        assert_eq!(Action::Encode.upload_accept(), ".json,application/json");
        assert_eq!(Action::Decode.upload_accept(), ".pb,.bin,.txt,.protobuf");
        assert_eq!(Action::Encode.download_label(), "Download encoded result");
        assert_eq!(Action::Decode.download_label(), "Download decoded JSON");
    }
}
