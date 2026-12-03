use dioxus::core::{AttributeValue, Mutation};

use super::*;
use crate::test_support::templates::templates;
use crate::test_support::{attributes, text};

/// The text a render creates, in the order it creates it: a render places the
/// nodes from the last to the first, so the suffix comes before the label's
/// extra, and that before the label's text.
fn placed(app: fn() -> Element) -> Vec<String> {
    VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

#[test]
fn a_field_with_neither_draws_only_its_label_text() {
    fn app() -> Element {
        rsx! {
            TextField {
                label: "Octal",
                name: "octal",
                placeholder: "755",
                value: "",
                on_input: move |_| {},
            }
        }
    }
    assert_eq!(placed(app), ["Octal"]);
}

#[test]
fn the_label_extra_follows_the_label_text_and_the_suffix_follows_the_input() {
    fn app() -> Element {
        rsx! {
            TextField {
                label: "Width",
                name: "width",
                placeholder: "1920",
                value: "",
                on_input: move |_| {},
                label_extra: rsx! {
                    span { "{\"locked\"}" }
                },
                suffix: rsx! {
                    span { "{\"copy\"}" }
                },
            }
        }
    }
    assert_eq!(placed(app), ["copy", "locked", "Width"]);
}

#[test]
fn a_suffix_alone_follows_the_input_and_leaves_the_label_as_it_was() {
    fn app() -> Element {
        rsx! {
            TextField {
                label: "Ratio",
                name: "ratio",
                placeholder: "16:9",
                value: "",
                on_input: move |_| {},
                suffix: rsx! {
                    span { "{\"copy\"}" }
                },
            }
        }
    }
    assert_eq!(placed(app), ["copy", "Ratio"]);
}

#[test]
fn a_label_extra_alone_follows_the_label_text() {
    fn app() -> Element {
        rsx! {
            TextField {
                label: "Height",
                name: "height",
                placeholder: "1080",
                value: "",
                on_input: move |_| {},
                label_extra: rsx! {
                    span { "{\"locked\"}" }
                },
            }
        }
    }
    assert_eq!(placed(app), ["locked", "Height"]);
}

#[test]
fn a_field_with_no_label_text_draws_no_label_and_is_named_by_its_aria_label() {
    fn app() -> Element {
        rsx! {
            TextField {
                label: "",
                name: "hex",
                placeholder: "#cccccc",
                value: "",
                on_input: move |_| {},
                aria_label: "Background hex value",
            }
        }
    }
    let found = templates(app);
    assert!(!found.tags.contains(&"label"), "{:?}", found.tags);
    assert!(found.tags.contains(&"input"));
    let named = attributes(app);
    assert_eq!(named["aria-label"], text("Background hex value"));
    assert_eq!(placed(app), Vec::<String>::new());
}

#[test]
fn a_label_extra_with_no_label_text_still_draws_the_label() {
    fn app() -> Element {
        rsx! {
            TextField {
                label: "",
                name: "hex",
                placeholder: "",
                value: "",
                on_input: move |_| {},
                label_extra: rsx! {
                    span { "{\"extra\"}" }
                },
            }
        }
    }
    assert!(templates(app).tags.contains(&"label"));
}

#[test]
fn a_labelled_field_draws_its_label_and_no_aria_label_unless_given() {
    fn plain() -> Element {
        rsx! {
            TextField {
                label: "Octal",
                name: "octal",
                placeholder: "755",
                value: "",
                on_input: move |_| {},
            }
        }
    }
    fn named() -> Element {
        rsx! {
            TextField {
                label: "Octal",
                name: "octal",
                placeholder: "755",
                value: "",
                on_input: move |_| {},
                aria_label: "Mode",
            }
        }
    }
    assert!(templates(plain).tags.contains(&"label"));
    assert!(matches!(
        attributes(plain).get("aria-label"),
        None | Some(AttributeValue::None)
    ));
    assert!(templates(named).tags.contains(&"label"));
    assert_eq!(attributes(named)["aria-label"], text("Mode"));
}

/// The `type` the input is given, from its first `SetAttribute`.
fn input_type(app: fn() -> Element) -> String {
    VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "type",
                value: dioxus::core::AttributeValue::Text(value),
                ..
            } => Some(value),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn a_field_is_text_unless_it_says_otherwise() {
    fn plain() -> Element {
        rsx! {
            TextField {
                label: "Octal",
                name: "octal",
                placeholder: "755",
                value: "",
                on_input: move |_| {},
            }
        }
    }
    fn date() -> Element {
        rsx! {
            TextField {
                label: "Date",
                name: "date",
                placeholder: "",
                value: "",
                field_type: FieldType::Date,
                on_input: move |_| {},
            }
        }
    }
    fn time() -> Element {
        rsx! {
            TextField {
                label: "Time",
                name: "time",
                placeholder: "",
                value: "",
                field_type: FieldType::Time,
                on_input: move |_| {},
            }
        }
    }
    fn password() -> Element {
        rsx! {
            TextField {
                label: "Password",
                name: "password",
                placeholder: "",
                value: "",
                field_type: FieldType::Password,
                on_input: move |_| {},
            }
        }
    }
    assert_eq!(input_type(plain), "text");
    assert_eq!(input_type(date), "date");
    assert_eq!(input_type(time), "time");
    assert_eq!(input_type(password), "password");
}
