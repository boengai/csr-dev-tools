use dioxus::core::{AttributeValue, Mutation};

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
    assert_eq!(
        attributes.get("disabled"),
        Some(&AttributeValue::Bool(false))
    );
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
    assert_eq!(
        attributes.get("disabled"),
        Some(&AttributeValue::Bool(true))
    );
}

#[test]
fn the_label_extra_follows_the_label_text() {
    fn app() -> Element {
        rsx! {
            TextareaField {
                label: "Data URI",
                name: "data-uri-output",
                placeholder: "",
                value: "",
                on_input: move |_| {},
                label_extra: rsx! {
                    span { "{\"copy\"}" }
                },
            }
        }
    }
    let texts: Vec<String> = VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    // A render makes them last first, and an empty value makes no text.
    assert_eq!(texts, ["copy", "Data URI"]);
}
