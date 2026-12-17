//! What the native tests of a component read from a render.

use std::collections::HashMap;
use std::sync::Mutex;

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

/// The attributes set on the one element `app` renders. Ones that never vary,
/// such as a button's `type`, live in the template and are not listed here.
pub(crate) fn attributes(app: fn() -> Element) -> HashMap<&'static str, AttributeValue> {
    attributes_of(VirtualDom::new(app).rebuild_to_vec().edits)
}

/// The attributes `edits` set.
pub(crate) fn attributes_of(edits: Vec<Mutation>) -> HashMap<&'static str, AttributeValue> {
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute { name, value, .. } => Some((name, value)),
            _ => None,
        })
        .collect()
}

/// The text a render creates, in the order it creates it. A render places the
/// nodes of a template from the last to the first.
pub(crate) fn texts(app: fn() -> Element) -> Vec<String> {
    VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

pub(crate) fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

/// Held while a test installs an event converter and sends its event. The
/// converter is the process's, and tests run on several threads: one test's
/// converter must not be replaced before its event is handled, and a converter
/// knows only the events its test sends.
pub(crate) static EVENT_CONVERTER: Mutex<()> = Mutex::new(());

#[path = "test_support/tests/click.rs"]
pub(crate) mod click;

#[path = "test_support/tests/drawn.rs"]
pub(crate) mod drawn;

#[path = "test_support/tests/stores.rs"]
pub(crate) mod stores;

#[path = "test_support/tests/templates.rs"]
pub(crate) mod templates;
