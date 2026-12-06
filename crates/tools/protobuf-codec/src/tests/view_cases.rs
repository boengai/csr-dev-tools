//! What `main`'s `ProtobufContent` draws that the state decides.

use super::page::{Args, render};
use crate::codec::Action;

mod encode {
    use super::*;

    #[test]
    fn the_encode_dialog_is_the_selects_the_uploads_and_two_code_editors() {
        let page = render(Args::new(Action::Encode));
        assert!(page.names("Message type"));
        assert!(page.says("Upload JSON"));
        let mut ids = page.attrs("data-testid");
        ids.sort_unstable();
        assert_eq!(ids, ["code-input-dialog-source", "code-input-proto-schema"]);
        assert!(page.says("Proto schema input") && page.says("JSON input"));
    }

    #[test]
    fn the_editors_are_named_by_labels_that_are_not_drawn() {
        let page = render(Args::new(Action::Encode));
        let hiding = page
            .attrs("class")
            .into_iter()
            .filter(|c| c.contains("[&_label]:sr-only"));
        assert_eq!(hiding.count(), 2);
    }

    #[test]
    fn with_no_message_type_there_is_no_result_row_and_no_format() {
        let page = render(Args::new(Action::Encode));
        assert!(!page.says("Result"));
        assert!(!page.names("Download encoded result"));
        assert!(!page.says("Base64"));
        assert!(
            page.says("Paste a .proto schema, pick a message type and enter JSON to encode it")
        );
    }

    #[test]
    fn with_a_message_type_the_result_row_and_the_format_sit_below_the_divider() {
        let page = render(Args::new(Action::Encode).with_types(&["Person"]));
        assert!(page.says("Result"));
        assert!(page.names("Copy result to clipboard"));
        assert!(page.names("Download encoded result"));
        for label in ["Base64", "Hex", "Binary"] {
            assert!(page.says(label), "{label}");
        }
        // No label is drawn for the group, which is not named by one.
        assert!(!page.says("Input Format"));
        assert!(
            !page
                .attrs("aria-labelledby")
                .contains(&"protobuf-format-label")
        );
    }
}

mod decode {
    use super::*;

    #[test]
    fn the_decode_dialog_has_the_format_in_the_toolbar_and_a_textarea_source() {
        let page = render(Args::new(Action::Decode));
        assert!(page.says("Input Format"));
        assert_eq!(page.attrs("aria-labelledby"), ["protobuf-format-label"]);
        for label in ["Base64", "Hex", "Binary"] {
            assert!(page.says(label), "{label}");
        }
        assert!(page.says("Upload .pb"));
        assert_eq!(page.attrs("data-testid"), ["code-input-proto-schema"]);
        assert!(page.attrs("name").contains(&"dialog-source"));
        assert!(
            page.attrs("placeholder")
                .contains(&"Paste encoded protobuf data...")
        );
    }

    #[test]
    fn the_result_row_is_above_the_result_with_or_without_message_types() {
        let page = render(Args::new(Action::Decode));
        assert!(page.says("Result"));
        assert!(page.names("Download decoded JSON"));
        assert!(page.says(
            "Paste a .proto schema, pick a message type and paste encoded data to decode it"
        ));
    }

    #[test]
    fn the_select_is_compact_beside_the_format() {
        let decode = render(Args::new(Action::Decode)).attrs("class").join(" ");
        let encode = render(Args::new(Action::Encode)).attrs("class").join(" ");
        assert!(decode.contains("px-2 py-1"));
        assert!(!encode.contains("px-2 py-1"));
    }
}

mod status {
    use super::*;

    #[test]
    fn an_error_is_the_status_and_the_result_is_not_shown() {
        for action in [Action::Encode, Action::Decode] {
            let page = render(Args {
                error: Some("Schema error: broken".to_owned()),
                ..Args::new(action)
            });
            assert!(page.attrs("role").contains(&"alert"), "{action:?}");
            assert!(page.says("Schema error: broken"), "{action:?}");
            assert_eq!(page.attrs("data-has-value"), [] as [&str; 0]);
        }
    }

    #[test]
    fn a_result_is_marked_and_shown_in_the_output() {
        let page = render(Args {
            result: "CgVBbGljZRAeGAE=".to_owned(),
            ..Args::new(Action::Encode).with_types(&["Person"])
        });
        assert_eq!(page.attrs("data-has-value"), [""]);
        assert!(page.says("CgVBbGljZRAeGAE="));
        assert!(
            !page.says("Paste a .proto schema, pick a message type and enter JSON to encode it")
        );
    }

    #[test]
    fn the_output_is_announced_as_it_changes() {
        let page = render(Args::new(Action::Decode));
        assert_eq!(page.attrs("aria-live"), ["polite"]);
    }
}
