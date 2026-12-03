//! What the options drew, as a test reads it.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use ui::shells::generator::Edit;

use crate::draw;
use crate::options::Options;

/// What the options drew: the text attributes set, and the text nodes made.
pub(super) struct Drawn {
    pub(super) attributes: Vec<(String, String)>,
    pub(super) texts: Vec<String>,
}

impl Drawn {
    pub(super) fn has(&self, name: &str, value: &str) -> bool {
        self.attributes.iter().any(|(n, v)| n == name && v == value)
    }
}

pub(super) fn drawn(options: Options) -> Drawn {
    let mut dom = VirtualDom::new_with_props(
        |options: Options| {
            let set = use_callback(|_: Edit<Options>| {});
            let typed = use_callback(|_: Edit<Options>| {});
            draw::draw(&options, set, typed)
        },
        options,
    );
    let mut drawn = Drawn {
        attributes: Vec::new(),
        texts: Vec::new(),
    };
    for edit in dom.rebuild_to_vec().edits {
        match edit {
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(text),
                ..
            } => drawn.attributes.push((name.to_owned(), text)),
            Mutation::CreateTextNode { value, .. } => drawn.texts.push(value),
            _ => {}
        }
    }
    drawn
}
