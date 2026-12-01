use dioxus::core::Mutation;

use super::*;

/// The text nodes a render creates, sorted: a render creates them from the
/// bottom of the tree up, so their order says nothing of where they sit.
fn texts(app: fn() -> Element) -> Vec<String> {
    let mut texts: Vec<String> = VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    texts.sort();
    texts
}

#[test]
fn a_field_with_neither_draws_only_its_label() {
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
    assert_eq!(texts(app), ["Octal"]);
}

#[test]
fn the_label_extra_and_the_suffix_are_drawn_beside_the_label_text() {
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
    assert_eq!(texts(app), ["Width", "copy", "locked"]);
}

#[test]
fn a_suffix_alone_leaves_the_label_as_it_was() {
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
    assert_eq!(texts(app), ["Ratio", "copy"]);
}
