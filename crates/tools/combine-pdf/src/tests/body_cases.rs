//! What the Tool draws before any file is added.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

use crate::body::Body;

/// The text nodes of a render, and every attribute it sets, by name.
fn render() -> (Vec<String>, Vec<(&'static str, String)>) {
    let mut texts = Vec::new();
    let mut attributes = Vec::new();
    for edit in VirtualDom::new(Body).rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => texts.push(value),
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ..
            } => attributes.push((name, value)),
            _ => {}
        }
    }
    (texts, attributes)
}

#[test]
fn the_empty_tool_asks_for_files() {
    let (texts, _) = render();
    assert!(texts.iter().any(|shown| shown == "Select PDF files"));
}

#[test]
fn nothing_is_compiled_so_there_is_nothing_to_download_or_preview() {
    let (texts, _) = render();
    assert!(!texts.iter().any(|shown| shown == "Download"));
    assert!(!texts.iter().any(|shown| shown == "PDF preview"));
}

#[test]
fn the_picker_takes_several_pdfs_under_main_s_name() {
    let (_, attributes) = render();
    let of = |name: &str| -> Vec<&str> {
        attributes
            .iter()
            .filter(|(attribute, _)| *attribute == name)
            .map(|(_, value)| value.as_str())
            .collect()
    };
    assert_eq!(of("accept"), ["application/pdf"]);
    assert_eq!(of("name"), ["combine-pdf-source"]);
}
