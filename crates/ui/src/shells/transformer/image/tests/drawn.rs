//! What drawing an image output writes.

use std::rc::Rc;

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

use crate::components::field_list::Field;
use crate::shells::transformer::Draw;
use crate::test_support::templates::Templates;

/// What drawing an image output writes: the edits, which hold what varies, and
/// the templates, which hold what does not.
pub(super) struct Drawn(pub(super) Vec<Mutation>, pub(super) Templates);

impl Drawn {
    pub(super) fn of(draw: Draw, rows: Rc<[Field]>) -> Self {
        let app = move |rows: Rc<[Field]>| draw("QR Code", "Type text to make a QR code", &rows);
        let edits = VirtualDom::new_with_props(app, rows.clone())
            .rebuild_to_vec()
            .edits;
        let mut templates = Templates::default();
        VirtualDom::new_with_props(app, rows).rebuild(&mut templates);
        Self(edits, templates)
    }

    /// Whether a template sets `name` to `value` for good.
    pub(super) fn fixed(&self, name: &str, value: &str) -> bool {
        self.1.attributes.contains(&(name, value))
    }

    pub(super) fn attribute(&self, name: &str) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|edit| match edit {
                Mutation::SetAttribute {
                    name: set,
                    value: AttributeValue::Text(text),
                    ..
                } if *set == name => Some(text.clone()),
                Mutation::SetAttribute {
                    name: set,
                    value: AttributeValue::Bool(on),
                    ..
                } if *set == name => Some(on.to_string()),
                _ => None,
            })
            .collect()
    }

    pub(super) fn texts(&self) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|edit| match edit {
                Mutation::CreateTextNode { value, .. } => Some(value.clone()),
                _ => None,
            })
            .collect()
    }
}
