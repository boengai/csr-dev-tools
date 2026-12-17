//! What a render of the whole Tool for a set of boxes puts on the page.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use logic_number_base::Fields;

use crate::view::Screen;

/// The text nodes of a render, in the order they are made, and every
/// attribute it sets, by name.
pub(super) struct Page {
    texts: Vec<String>,
    attributes: Vec<(&'static str, String)>,
}

fn app(fields: Fields) -> Element {
    rsx! {
        Screen { fields, on_input: move |_| {} }
    }
}

pub(super) fn render(fields: Fields) -> Page {
    let mut page = Page {
        texts: Vec::new(),
        attributes: Vec::new(),
    };
    for edit in VirtualDom::new_with_props(app, fields)
        .rebuild_to_vec()
        .edits
    {
        match edit {
            Mutation::CreateTextNode { value, .. } => page.texts.push(value),
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ..
            } => page.attributes.push((name, value)),
            _ => {}
        }
    }
    page
}

impl Page {
    /// How many text nodes say exactly `text`.
    pub(super) fn count(&self, text: &str) -> usize {
        self.texts.iter().filter(|shown| *shown == text).count()
    }

    /// What the render set `name` to, in the order it set them.
    pub(super) fn attrs(&self, name: &str) -> Vec<&str> {
        let set = self.attributes.iter().filter(|(set, _)| *set == name);
        set.map(|(_, value)| value.as_str()).collect()
    }
}
