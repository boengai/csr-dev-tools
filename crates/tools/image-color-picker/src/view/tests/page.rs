//! What a render of the whole Tool for a state puts on the page.

use super::*;

/// The state a render is made for.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Args {
    pub(super) url: Option<String>,
    pub(super) hover: Option<PickedColor>,
    pub(super) palette: Palette,
}

/// The text nodes of a render, in the order they are made, and every
/// attribute it sets, by name.
pub(super) struct Page {
    pub(super) texts: Vec<String>,
    attributes: Vec<(&'static str, String)>,
}

fn app(args: Args) -> Element {
    rsx! {
        Screen {
            url: args.url,
            hover: args.hover,
            palette: args.palette,
            on_files: move |_| {},
            on_pick: move |_| {},
            on_hover: move |_| {},
            on_clear: move |()| {},
        }
    }
}

pub(super) fn render(args: Args) -> Page {
    let mut page = Page {
        texts: Vec::new(),
        attributes: Vec::new(),
    };
    for edit in VirtualDom::new_with_props(app, args).rebuild_to_vec().edits {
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
    /// Whether a text node says exactly `text`.
    pub(super) fn says(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown == text)
    }

    /// What the render set `name` to, in the order it set them.
    pub(super) fn attrs(&self, name: &str) -> Vec<&str> {
        let set = self.attributes.iter().filter(|(set, _)| *set == name);
        set.map(|(_, value)| value.as_str()).collect()
    }
}
