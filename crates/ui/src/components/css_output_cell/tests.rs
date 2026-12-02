use dioxus::core::Mutation;

use super::*;
use crate::test_support::templates::templates;
use crate::test_support::{attributes, text};

fn cell() -> Element {
    rsx! {
        CssOutputCell {
            copy_label: "CSS box-shadow",
            value: "box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);",
        }
    }
}

/// The text a render creates, in order. Fixed text is in a template, not here.
fn texts(app: fn() -> Element) -> Vec<String> {
    let edits = VirtualDom::new(app).rebuild_to_vec().edits;
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

#[test]
fn it_is_a_label_and_the_css_in_a_pre() {
    assert!(templates(cell).texts.contains(&"CSS Output"));
    assert!(templates(cell).tags.contains(&"pre"));
    assert_eq!(
        texts(cell),
        ["box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);"]
    );
}

#[test]
fn a_change_is_announced_politely() {
    assert!(
        templates(cell)
            .attributes
            .contains(&("aria-live", "polite"))
    );
}

#[test]
fn the_copy_button_is_named_for_what_it_copies() {
    assert_eq!(
        attributes(cell).get("aria-label"),
        Some(&text("Copy CSS box-shadow to clipboard"))
    );
}

#[test]
fn css_that_looks_like_markup_is_text() {
    fn app() -> Element {
        rsx! {
            CssOutputCell { copy_label: "CSS", value: "<img src=x onerror=alert(1)>" }
        }
    }
    assert_eq!(texts(app), ["<img src=x onerror=alert(1)>"]);
    assert!(!attributes(app).contains_key("src"));
}
