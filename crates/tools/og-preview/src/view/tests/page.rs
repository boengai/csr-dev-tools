//! What a render of the whole Tool for a config puts on the page.

use super::*;

/// The text nodes of a render, in the order they are made, and every
/// attribute it sets, by name.
pub(super) struct Page {
    pub(super) texts: Vec<String>,
    attributes: Vec<(&'static str, String)>,
}

fn app(config: Config) -> Element {
    rsx! {
        Screen { config, on_input: move |_| {} }
    }
}

pub(super) fn render(config: Config) -> Page {
    let mut page = Page {
        texts: Vec::new(),
        attributes: Vec::new(),
    };
    for edit in VirtualDom::new_with_props(app, config)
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
