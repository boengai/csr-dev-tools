//! What a render of the whole Tool for a state puts on the page.

use super::*;
use dioxus::core::{AttributeValue, Mutation};

/// The text nodes of a render, in the order they are made, and every
/// attribute it sets, with its namespace: a style property has `style`.
pub(super) struct Page {
    pub(super) texts: Vec<String>,
    attributes: Vec<(&'static str, String, Option<&'static str>)>,
}

pub(super) fn app(grid: Grid) -> Element {
    rsx! {
        Screen {
            grid,
            on_columns: move |_| {},
            on_rows: move |_| {},
            on_gap: move |_| {},
            on_justify: move |_| {},
            on_align: move |_| {},
            on_items: move |_| {},
        }
    }
}

pub(super) fn render(grid: Grid) -> Page {
    let mut page = Page {
        texts: Vec::new(),
        attributes: Vec::new(),
    };
    for edit in VirtualDom::new_with_props(app, grid).rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => page.texts.push(value),
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ns,
                ..
            } => page.attributes.push((name, value, ns)),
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
        let set = self.attributes.iter().filter(|(set, ..)| *set == name);
        set.map(|(_, value, _)| value.as_str()).collect()
    }

    /// What the render set the style property `name` to, in the order it set them.
    pub(super) fn attributes_named(&self, name: &str) -> Vec<&str> {
        let set = self
            .attributes
            .iter()
            .filter(|(set, .., ns)| *set == name && *ns == Some("style"));
        set.map(|(_, value, _)| value.as_str()).collect()
    }

    /// The style properties the render set, but the sliders' widths, as the
    /// browser's `setProperty` takes them, and the names of the attributes
    /// that could carry CSS or script as a string: a `style` and any event
    /// handler.
    pub(super) fn style(&self) -> (Vec<(&str, &str)>, Vec<&str>) {
        let properties = self
            .attributes
            .iter()
            .filter(|(name, .., ns)| *ns == Some("style") && *name != "width");
        let strings = self
            .attributes
            .iter()
            .filter(|(name, ..)| *name == "style" || name.starts_with("on"));
        (
            properties
                .map(|(name, value, _)| (*name, value.as_str()))
                .collect(),
            strings.map(|(name, ..)| *name).collect(),
        )
    }
}
