use dioxus::core::Mutation;

use super::*;

/// The text a render creates and where it places it, as a path from the
/// field's `fieldset`, whose first child is the label and whose second is the
/// box: `[0, 0]` is the label's first child, its text, `[0, 1]` the next one
/// in the label, and `[1, 1]` the box's second child, after the input at
/// `[1, 0]`. A render places them from the last to the first, and an empty
/// slot has no text to place.
fn placed(app: fn() -> Element) -> Vec<(String, Vec<u8>)> {
    let mut last_text = None;
    let mut placed = Vec::new();
    for edit in VirtualDom::new(app).rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => last_text = Some(value),
            Mutation::ReplacePlaceholder { path, .. } if path.len() == 2 => {
                placed.extend(last_text.take().map(|text| (text, path.to_vec())));
            }
            _ => {}
        }
    }
    placed
}

fn at(text: &str, path: [u8; 2]) -> (String, Vec<u8>) {
    (text.to_owned(), path.to_vec())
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
    assert_eq!(placed(app), [at("Octal", [0, 0])]);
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
    assert_eq!(
        placed(app),
        [
            at("copy", [1, 1]),
            at("locked", [0, 1]),
            at("Width", [0, 0])
        ]
    );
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
    assert_eq!(placed(app), [at("copy", [1, 1]), at("Ratio", [0, 0])]);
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
    assert_eq!(placed(app), [at("locked", [0, 1]), at("Height", [0, 0])]);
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
