//! What a first render draws, by name, for the tests of a component that sets
//! attributes by edit.
//!
//! Under `tests/`, which the copied-code gate leaves out: the render helpers of
//! two components read alike.

use std::collections::HashMap;

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

/// The attributes and text a first render draws, by name, and what it
/// creates. Ones that never vary live in the template and are not listed.
pub(crate) struct Drawn {
    pub(crate) attributes: HashMap<&'static str, AttributeValue>,
    pub(crate) texts: Vec<String>,
}

pub(crate) fn draw(app: fn() -> Element) -> Drawn {
    let edits = VirtualDom::new(app).rebuild_to_vec().edits;
    let mut drawn = Drawn {
        attributes: HashMap::new(),
        texts: Vec::new(),
    };
    for edit in edits {
        match edit {
            Mutation::SetAttribute { name, value, .. } => {
                drawn.attributes.insert(name, value);
            }
            Mutation::CreateTextNode { value, .. } => drawn.texts.push(value),
            _ => {}
        }
    }
    drawn
}

/// Whether the render left the attribute off, or set it to nothing.
pub(crate) fn is_unset(drawn: &Drawn, name: &str) -> bool {
    matches!(
        drawn.attributes.get(name),
        None | Some(AttributeValue::None)
    )
}
