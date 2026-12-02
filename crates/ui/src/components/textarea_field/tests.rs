use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::{attributes, text};

#[test]
fn a_field_is_four_rows_and_open_to_typing_unless_it_says() {
    fn app() -> Element {
        rsx! {
            TextareaField {
                label: "Source",
                name: "source",
                placeholder: "",
                value: "",
                on_input: move |_| {},
            }
        }
    }
    let attributes = attributes(app);
    assert_eq!(attributes.get("rows"), Some(&AttributeValue::Int(4)));
    assert!(matches!(
        attributes.get("data-disabled"),
        None | Some(AttributeValue::None)
    ));
}

#[test]
fn a_disabled_field_is_marked_for_its_box_and_its_textarea() {
    fn app() -> Element {
        rsx! {
            TextareaField {
                label: "Data URI",
                name: "data-uri-output",
                placeholder: "",
                value: "data:text/plain;base64,SGVsbG8=",
                on_input: move |_| {},
                rows: 12,
                disabled: true,
            }
        }
    }
    let attributes = attributes(app);
    assert_eq!(attributes.get("rows"), Some(&AttributeValue::Int(12)));
    assert_eq!(attributes.get("data-disabled"), Some(&text("true")));
    assert!(attributes.contains_key("disabled"));
}
