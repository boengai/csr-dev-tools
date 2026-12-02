//! What `main`'s `DataUriGenerator.tsx` draws that the state decides.

use decode::{DOWNLOAD, INVALID, PROMPT};

use super::*;

mod page;

use page::{empty, file, pasted};

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

/// The 70 bytes of the PNG.
fn png() -> Vec<u8> {
    logic_data_uri::file_bytes(&format!("data:image/png;base64,{PNG}")).unwrap_or_default()
}

mod upload {
    use super::*;

    #[test]
    fn the_empty_tool_asks_for_a_file_and_offers_to_decode() {
        let page = empty();
        assert!(page.says("Select file to encode"));
        assert!(page.says("Decode Data URI"));
        assert!(page.says("Drop a file here, or"));
        // Nothing is encoded, so there is no output and no status.
        assert!(!page.says("Data URI"));
        assert!(page.attrs("name").iter().all(|name| *name == "file"));
    }
}

mod encoded {
    use super::*;

    #[test]
    fn a_png_shows_its_name_type_sizes_and_three_outputs() {
        let page = file("test.png", "image/png", &png());
        assert!(page.says("test.png — image/png"));
        assert!(page.says("Original: 70 B — Encoded: 118 B"));
        for label in ["Data URI", "HTML <img> Tag", "CSS url()"] {
            assert!(page.says(label), "{label}");
        }
        assert_eq!(
            page.attrs("name"),
            [
                "data-uri-replace",
                "css-url",
                "html-img-tag",
                "data-uri-output"
            ]
        );
        assert_eq!(page.attrs("rows"), ["3", "3", "4"]);
        // The outputs are not typed over.
        let disabled = page.attrs("disabled");
        assert_eq!(disabled.iter().filter(|set| **set == "true").count(), 3);
        assert!(page.says(CHOOSE_ANOTHER));
    }

    #[test]
    fn a_png_is_previewed_from_its_data_uri() {
        let page = file("test.png", "image/png", &png());
        assert_eq!(page.attrs("alt"), ["Preview of image/png file"]);
        assert_eq!(page.attrs("src"), [format!("data:image/png;base64,{PNG}")]);
    }

    #[test]
    fn a_file_that_is_no_image_is_no_preview() {
        for (kind, bytes) in [
            ("text/html", &b"<script>alert(1)</script>"[..]),
            ("", b"\0"),
        ] {
            let page = file("a.bin", kind, bytes);
            assert!(page.attrs("src").is_empty(), "{kind:?}");
            assert!(!page.says("HTML <img> Tag"), "{kind:?}");
        }
    }

    #[test]
    fn a_font_has_a_css_url_and_no_tag() {
        let page = file("a.woff2", "font/woff2", b"wOF2");
        assert!(page.says("CSS url()"));
        assert!(!page.says("HTML <img> Tag"));
    }

    #[test]
    fn a_text_file_has_the_uri_only() {
        let page = file("a.txt", "text/plain", b"Hello");
        assert!(page.says("a.txt — text/plain"));
        assert!(page.says("Data URI"));
        assert!(!page.says("CSS url()"));
    }

    #[test]
    fn a_file_over_30_kilobytes_is_noticed_in_the_status_slot() {
        let notice =
            "File exceeds 30 KB — consider using a regular file reference for better performance";
        let large = file(
            "large-file.bin",
            "application/octet-stream",
            &vec![0; 31 * 1024],
        );
        assert!(large.says(notice));
        assert!(large.says("large-file.bin — application/octet-stream"));
        assert!(large.says("Original: 31.0 KB — Encoded: 41.4 KB"));
        assert!(!file("small.bin", "", &vec![0; 30 * 1024]).says(notice));
    }

    #[test]
    fn markup_in_a_name_is_text_and_an_entity_in_the_tag() {
        let page = file("<b>&.png", "image/png", b"x");
        assert!(page.says("<b>&.png — image/png"));
    }
}

mod decoding {
    use super::*;

    const HELLO: &str = "data:text/plain;base64,SGVsbG8=";

    #[test]
    fn nothing_pasted_is_a_prompt_and_no_error() {
        let page = pasted("");
        assert!(page.says(PROMPT));
        assert!(!page.says(INVALID));
        assert_eq!(page.attrs("name"), ["decode-input"]);
        assert_eq!(page.attrs("rows"), ["12"]);
        assert!(page.attrs("disabled").iter().all(|set| *set == "false"));
        assert!(page.says(ENCODE_BACK));
        assert_eq!(
            page.attrs("placeholder"),
            ["Paste data URI (e.g., data:image/png;base64,...)"]
        );
    }

    #[test]
    fn a_text_uri_shows_its_type_encoding_and_size() {
        let page = pasted(HELLO);
        assert!(page.says("MIME Type: text/plain"));
        assert!(page.says("Encoding: base64 — Decoded size: 5 B"));
        assert!(page.says(DOWNLOAD));
        assert_eq!(page.attrs("aria-label"), ["Download decoded file"]);
        assert!(!page.says(PROMPT));
        assert_eq!(page.attrs("src"), Vec::<&str>::new());
    }

    #[test]
    fn an_image_uri_is_previewed() {
        let uri = format!("data:image/png;base64,{PNG}");
        let page = pasted(&uri);
        assert_eq!(page.attrs("src"), [uri]);
        assert_eq!(page.attrs("alt"), ["Preview of image/png file"]);
    }

    #[test]
    fn a_uri_that_could_be_markup_is_no_preview() {
        for uri in [
            "data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==",
            "data:text/html;x,<script>alert(1)</script>",
            "data:application/xhtml+xml;base64,AAAA",
        ] {
            let page = pasted(uri);
            assert!(page.attrs("src").is_empty(), "{uri}");
            assert!(page.says(DOWNLOAD), "{uri}");
        }
    }

    #[test]
    fn text_that_is_not_a_uri_is_an_error_and_no_preview_or_download() {
        let page = pasted("not a data uri");
        assert!(page.says(INVALID));
        assert!(page.says(PROMPT));
        assert!(!page.says(DOWNLOAD));
        assert_eq!(page.attrs("aria-label"), Vec::<&str>::new());
        assert_eq!(page.attrs("src"), Vec::<&str>::new());
    }

    #[test]
    fn white_space_around_a_uri_is_trimmed() {
        let page = pasted(&format!("  \n{HELLO}\t"));
        assert!(page.says("MIME Type: text/plain"));
    }
}
