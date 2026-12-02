//! Every case of `main`'s `src/utils/data-uri.spec.ts`, and the cases of
//! `e2e/data-uri-generator.spec.ts` that are about text. The differential test
//! against `main`'s own functions is `tests/javascript.rs`.

use super::*;

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

fn png_bytes() -> Vec<u8> {
    atob(PNG).unwrap()
}

mod parse {
    use super::*;

    #[test]
    fn a_valid_image_data_uri_is_read_correctly() {
        let uri = "data:image/png;base64,iVBORw0KGgo=";
        let result = parse_data_uri(uri).unwrap();
        assert_eq!(result.mime_type, "image/png");
        assert_eq!(result.encoding, "base64");
        assert!(result.is_image);
        assert_eq!(result.preview_uri.as_deref(), Some(uri));
        assert!(result.decoded_size > 0);
        assert_eq!(result.data, "iVBORw0KGgo=");
    }

    #[test]
    fn a_font_data_uri_is_no_image_and_has_no_preview() {
        let result = parse_data_uri("data:font/woff2;base64,d09GMgA=").unwrap();
        assert_eq!(result.mime_type, "font/woff2");
        assert_eq!(result.encoding, "base64");
        assert!(!result.is_image);
        assert_eq!(result.preview_uri, None);
    }

    #[test]
    fn a_text_plain_data_uri_is_read_correctly() {
        let result = parse_data_uri("data:text/plain;base64,SGVsbG8=").unwrap();
        assert_eq!(result.mime_type, "text/plain");
        assert_eq!(result.encoding, "base64");
        assert!(!result.is_image);
        assert_eq!(result.preview_uri, None);
        assert_eq!(result.data, "SGVsbG8=");
    }

    #[test]
    fn input_without_the_data_prefix_is_invalid() {
        assert_eq!(parse_data_uri("not-a-data-uri"), Err(InvalidDataUri));
        assert_eq!(InvalidDataUri.to_string(), "Invalid data URI format");
    }

    #[test]
    fn a_uri_missing_its_semicolon_or_comma_is_invalid() {
        assert_eq!(
            parse_data_uri("data:image/pngbase64abc"),
            Err(InvalidDataUri)
        );
        assert_eq!(parse_data_uri("data:image/png;base64"), Err(InvalidDataUri));
    }

    #[test]
    fn the_decoded_size_takes_off_the_base64_padding() {
        // "a" is one byte, `YQ==`, and has two padding characters.
        assert_eq!(
            parse_data_uri("data:text/plain;base64,YQ==")
                .unwrap()
                .decoded_size,
            1
        );
        // "Hello" is five bytes, `SGVsbG8=`, and has one.
        assert_eq!(
            parse_data_uri("data:text/plain;base64,SGVsbG8=")
                .unwrap()
                .decoded_size,
            5
        );
        // "abc" is three bytes, `YWJj`, and has none.
        assert_eq!(
            parse_data_uri("data:text/plain;base64,YWJj")
                .unwrap()
                .decoded_size,
            3
        );
    }

    #[test]
    fn data_that_is_not_base64_is_as_long_as_it_is_written() {
        let result = parse_data_uri("data:text/plain;charset=utf-8,Hello").unwrap();
        assert_eq!(result.encoding, "charset=utf-8");
        assert_eq!(result.decoded_size, 5);
        // JavaScript counts UTF-16 units: an emoji is two.
        assert_eq!(
            parse_data_uri("data:text/plain;x,é🚀")
                .unwrap()
                .decoded_size,
            3
        );
    }

    #[test]
    fn the_type_ends_at_the_first_semicolon_and_the_encoding_at_the_first_comma() {
        let result = parse_data_uri("data:a,b;c,d;e").unwrap();
        assert_eq!(
            (result.mime_type.as_str(), result.encoding.as_str()),
            ("a,b", "c")
        );
        assert_eq!(result.data, "d;e");
    }

    #[test]
    fn the_data_may_be_empty_but_the_type_and_the_encoding_may_not() {
        assert!(parse_data_uri("data:text/plain;base64,").is_ok());
        assert!(parse_data_uri("data:;base64,AAAA").is_err());
        assert!(parse_data_uri("data:text/plain;,AAAA").is_err());
    }

    #[test]
    fn the_data_is_one_line() {
        for breaker in ["\n", "\r", "\u{2028}", "\u{2029}"] {
            assert_eq!(
                parse_data_uri(&format!("data:text/plain;base64,SGVs{breaker}bG8=")),
                Err(InvalidDataUri)
            );
        }
        // A line break before the data is no matter.
        assert!(parse_data_uri("data:text/plain\n;base64\n,SGVsbG8=").is_ok());
    }

    #[test]
    fn the_prefix_is_in_lower_case() {
        assert_eq!(
            parse_data_uri("DATA:text/plain;base64,SGVsbG8="),
            Err(InvalidDataUri)
        );
    }
}

mod mime_types {
    use super::*;

    #[test]
    fn image_types_are_images() {
        assert!(is_image_mime_type("image/png"));
        assert!(is_image_mime_type("image/jpeg"));
        assert!(is_image_mime_type("image/svg+xml"));
    }

    #[test]
    fn a_font_and_text_are_no_images() {
        assert!(!is_image_mime_type("font/woff2"));
        assert!(!is_image_mime_type("text/plain"));
    }

    #[test]
    fn an_image_and_a_font_take_a_css_url() {
        assert!(is_css_compatible_mime_type("image/png"));
        assert!(is_css_compatible_mime_type("font/woff2"));
        assert!(is_css_compatible_mime_type("application/font-woff"));
        assert!(is_css_compatible_mime_type("application/font-woff2"));
    }

    #[test]
    fn text_and_json_take_none() {
        assert!(!is_css_compatible_mime_type("text/plain"));
        assert!(!is_css_compatible_mime_type("application/json"));
    }
}

mod validity {
    use super::*;

    #[test]
    fn a_data_uri_is_valid() {
        assert!(is_valid_data_uri("data:image/png;base64,iVBORw0KGgo="));
        assert!(is_valid_data_uri("data:text/plain;charset=utf-8,Hello"));
    }

    #[test]
    fn plain_strings_and_partial_matches_are_not() {
        assert!(!is_valid_data_uri("hello world"));
        assert!(!is_valid_data_uri("data:"));
        assert!(!is_valid_data_uri(""));
    }

    #[test]
    fn it_wants_data_where_parsing_does_not() {
        assert!(!is_valid_data_uri("data:text/plain;base64,"));
        assert!(!is_valid_data_uri("data:text/plain;base64,SGVs\nbG8="));
    }
}

#[test]
fn the_size_warning_threshold_is_30_kilobytes() {
    assert_eq!(SIZE_WARNING_THRESHOLD, 30_720);
}

mod encoding {
    use super::*;

    #[test]
    fn a_png_is_a_data_uri_with_an_img_tag_and_a_css_url() {
        let result = encode_file("test.png", "image/png", &png_bytes());
        let uri = format!("data:image/png;base64,{PNG}");
        assert_eq!(result.data_uri, uri);
        assert_eq!(result.encoded_size, uri.len() as u64);
        assert_eq!(result.original_size, 70);
        assert_eq!(result.mime_type, "image/png");
        assert_eq!(result.file_name, "test.png");
        assert!(result.is_image);
        assert!(!result.is_large_file);
        assert_eq!(
            result.html_img_tag,
            Some(format!("<img src=\"{uri}\" alt=\"test.png\" />"))
        );
        assert_eq!(result.css_url, Some(format!("url('{uri}')")));
    }

    #[test]
    fn a_file_with_no_type_is_a_stream_of_octets() {
        let result = encode_file("large-file.bin", "", &[0, 1, 2]);
        assert_eq!(result.mime_type, "application/octet-stream");
        assert_eq!(result.data_uri, "data:application/octet-stream;base64,AAEC");
        assert!(!result.is_image);
        assert_eq!(result.html_img_tag, None);
        assert_eq!(result.css_url, None);
    }

    #[test]
    fn an_empty_file_has_a_uri_with_no_data() {
        let result = encode_file("empty.txt", "text/plain", &[]);
        assert_eq!(result.data_uri, "data:text/plain;base64,");
        assert_eq!(result.original_size, 0);
    }

    #[test]
    fn a_font_takes_a_css_url_and_no_img_tag() {
        let result = encode_file("a.woff2", "font/woff2", b"wOF2");
        assert!(result.css_url.is_some());
        assert_eq!(result.html_img_tag, None);
    }

    #[test]
    fn a_file_over_30_kilobytes_is_large() {
        let at = vec![0; 30 * 1024];
        let over = vec![0; 30 * 1024 + 1];
        assert!(!encode_file("a.bin", "", &at).is_large_file);
        assert!(encode_file("a.bin", "", &over).is_large_file);
        // 31 KB, as the journey adds it.
        assert!(
            encode_file(
                "large-file.bin",
                "application/octet-stream",
                &vec![0; 31 * 1024]
            )
            .is_large_file
        );
    }

    #[test]
    fn the_name_in_the_tag_has_its_markup_as_entities() {
        let result = encode_file("a&b<c>\"d'.png", "image/png", b"x");
        let tag = result.html_img_tag.unwrap();
        assert!(tag.ends_with("alt=\"a&amp;b&lt;c&gt;&quot;d&#39;.png\" />"));
        assert_eq!(result.file_name, "a&b<c>\"d'.png");
    }
}

mod download {
    use super::*;

    #[test]
    fn the_extension_is_the_subtype() {
        assert_eq!(extension("image/png"), "png");
        assert_eq!(extension("application/json"), "json");
    }

    #[test]
    fn three_subtypes_are_renamed() {
        assert_eq!(extension("image/svg+xml"), "svg");
        assert_eq!(extension("text/javascript"), "js");
        assert_eq!(extension("text/plain"), "txt");
    }

    #[test]
    fn a_type_with_no_subtype_is_a_bin() {
        assert_eq!(extension("nothing"), "bin");
        assert_eq!(extension("text/"), "");
        assert_eq!(extension("a/b/c"), "b");
    }

    #[test]
    fn base64_data_is_decoded_to_its_bytes() {
        assert_eq!(
            file_bytes("data:text/plain;base64,SGVsbG8="),
            Some(b"Hello".to_vec())
        );
        assert_eq!(
            file_bytes(&format!("data:image/png;base64,{PNG}")),
            Some(png_bytes())
        );
    }

    #[test]
    fn other_data_is_percent_decoded() {
        assert_eq!(
            file_bytes("data:text/plain;charset=utf-8,Hello%20W%C3%B6rld"),
            Some("Hello Wörld".as_bytes().to_vec())
        );
        assert_eq!(file_bytes("data:text/plain;x,100%"), Some(b"100%".to_vec()));
        assert_eq!(
            file_bytes("data:text/plain;x,%zz%4"),
            Some(b"%zz%4".to_vec())
        );
    }

    #[test]
    fn a_failure_is_none() {
        assert_eq!(file_bytes("data:text/plain;base64,a"), None);
        assert_eq!(file_bytes("data:text/plain;base64,@@@@"), None);
        assert_eq!(file_bytes("not a data uri"), None);
    }

    #[test]
    fn a_hash_ends_the_data() {
        assert_eq!(
            file_bytes("data:text/plain;x,abc#def"),
            Some(b"abc".to_vec())
        );
    }

    #[test]
    fn the_first_comma_ends_the_head() {
        assert_eq!(
            file_bytes("data:te,xt/plain;base64,SGVsbG8="),
            Some(b"xt/plain;base64,SGVsbG8=".to_vec())
        );
    }
}

mod trimming {
    use super::*;

    #[test]
    fn white_space_is_what_javascript_calls_it() {
        assert_eq!(trim("\u{feff} \u{a0}\t x \n\u{2028}\u{3000}"), "x");
        // The next line is not white space to JavaScript.
        assert_eq!(trim("\u{85}x\u{85}"), "\u{85}x\u{85}");
        // Nor is the Mongolian vowel separator, or a zero width space.
        assert_eq!(trim("\u{180e}x\u{200b}"), "\u{180e}x\u{200b}");
    }
}
