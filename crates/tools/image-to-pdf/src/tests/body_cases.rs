//! What the Tool draws before any file is added.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

use crate::body::Body;

/// The text nodes of a render, and every attribute it sets, by name.
fn render() -> (Vec<String>, Vec<(&'static str, AttributeValue)>) {
    let mut texts = Vec::new();
    let mut attributes = Vec::new();
    for edit in VirtualDom::new(Body).rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => texts.push(value),
            Mutation::SetAttribute { name, value, .. } => attributes.push((name, value)),
            _ => {}
        }
    }
    (texts, attributes)
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

#[test]
fn the_empty_tool_asks_for_images_and_shows_no_output() {
    let (texts, _) = render();
    let shows = |expected: &str| texts.iter().any(|shown| shown == expected);
    assert!(shows("Select PNG or JPEG images"), "{texts:?}");
    assert!(!shows("Download") && !shows("PDF preview"), "{texts:?}");
}

#[test]
fn the_picker_takes_several_images_under_main_s_name() {
    let (_, attributes) = render();
    assert!(attributes.contains(&("accept", text("image/png,image/jpeg"))));
    assert!(attributes.contains(&("name", text("image-to-pdf-source"))));
}

#[test]
fn one_image_per_page_is_checked_at_first() {
    let (_, attributes) = render();
    assert!(
        attributes.contains(&("checked", AttributeValue::Bool(true))),
        "{attributes:?}"
    );
    assert!(attributes.contains(&("id", text("image-to-pdf-one-per-page"))));
}
