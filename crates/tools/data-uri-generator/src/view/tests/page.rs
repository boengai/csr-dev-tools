//! What a render of the whole Tool for a state puts on the page.

use dioxus::core::{AttributeValue, Mutation};
use logic_data_uri::encode_file;

use super::*;

/// The state a render is made for.
#[derive(Clone, PartialEq)]
pub(super) struct Args {
    pub(super) mode: Mode,
    pub(super) file: Option<Rc<Encoded>>,
    pub(super) input: String,
    pub(super) decoding: Decoding,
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
            mode: args.mode,
            file: args.file,
            input: args.input,
            decoding: args.decoding,
            on_files: move |_| {},
            on_input: move |_| {},
            on_mode: move |_| {},
            on_download: move |()| {},
        }
    }
}

fn render(args: Args) -> Page {
    let mut page = Page {
        texts: Vec::new(),
        attributes: Vec::new(),
    };
    for edit in VirtualDom::new_with_props(app, args).rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => page.texts.push(value),
            Mutation::SetAttribute { name, value, .. } => match value {
                AttributeValue::Text(value) => page.attributes.push((name, value)),
                AttributeValue::Bool(value) => page.attributes.push((name, value.to_string())),
                AttributeValue::Int(value) => page.attributes.push((name, value.to_string())),
                _ => {}
            },
            _ => {}
        }
    }
    page
}

/// The Tool open on its upload area.
pub(super) fn empty() -> Page {
    render(Args {
        mode: Mode::Encode,
        file: None,
        input: String::new(),
        decoding: Decoding::Empty,
    })
}

/// The Tool with this file added.
pub(super) fn file(name: &str, file_type: &str, bytes: &[u8]) -> Page {
    render(Args {
        mode: Mode::Encode,
        file: Some(Rc::new(encode_file(name, file_type, bytes))),
        input: String::new(),
        decoding: Decoding::Empty,
    })
}

/// The Tool open to decode, with this pasted.
pub(super) fn pasted(input: &str) -> Page {
    let decoding = crate::session::decoding(input);
    render(Args {
        mode: Mode::Decode,
        file: None,
        input: input.to_owned(),
        decoding,
    })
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
