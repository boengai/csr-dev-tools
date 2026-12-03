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

/// The text a render creates, sorted, since a render makes it in no order a
/// reader can lean on. Fixed text is in a template, not here.
fn texts(app: fn() -> Element) -> Vec<String> {
    let edits = VirtualDom::new(app).rebuild_to_vec().edits;
    let mut texts: Vec<String> = edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    texts.sort_unstable();
    texts
}

#[test]
fn it_is_a_label_and_the_css_in_a_pre() {
    assert!(templates(cell).tags.contains(&"pre"));
    assert_eq!(
        texts(cell),
        [
            "CSS Output",
            "box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);"
        ]
    );
}

fn compact() -> Element {
    rsx! {
        CssOutputCell {
            copy_label: "CSS",
            value: "border-radius: 8px;",
            size: CssOutputSize::Compact,
        }
    }
}

#[test]
fn the_compact_cell_is_labelled_css_and_set_in_extra_small_text() {
    assert_eq!(texts(compact), ["CSS", "border-radius: 8px;"]);
    assert_eq!(
        attributes(compact).get("aria-label"),
        Some(&text("Copy CSS to clipboard"))
    );
    assert_eq!(
        CssOutputSize::Compact.label_class(),
        "text-body-xs font-medium text-gray-400"
    );
    assert!(CssOutputSize::Compact.pre_class().contains("text-body-xs"));
    assert!(CssOutputSize::Default.pre_class().contains("text-sm"));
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
    assert_eq!(texts(app), ["<img src=x onerror=alert(1)>", "CSS Output"]);
    assert!(!attributes(app).contains_key("src"));
}

fn scrollable() -> Element {
    rsx! {
        CssOutputCell {
            copy_label: "CSS animation",
            value: "opacity: 1;",
            scrollable: true,
        }
    }
}

#[test]
fn a_scrollable_cell_holds_the_css_in_a_box_that_scrolls() {
    let found = templates(scrollable);
    assert!(
        found
            .attributes
            .contains(&("class", "max-h-64 overflow-auto"))
    );
    assert!(
        found.tags.windows(2).any(|pair| pair == ["div", "pre"]),
        "the pre is inside the box: {:?}",
        found.tags
    );
    assert_eq!(texts(scrollable), ["CSS Output", "opacity: 1;"]);
}

#[test]
fn a_cell_that_is_not_scrollable_has_no_box() {
    let found = templates(cell);
    assert!(
        !found
            .attributes
            .contains(&("class", "max-h-64 overflow-auto"))
    );
    assert!(!found.tags.windows(2).any(|pair| pair == ["div", "pre"]));
}
