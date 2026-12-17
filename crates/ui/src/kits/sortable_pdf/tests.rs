//! What the kit draws and keeps, without a browser. What needs one (pdf.js,
//! object URLs, the drag) is the Chromium run of the PR.

mod ahead;
mod bag;
mod cards;
mod compile;
mod layout;

use dioxus::prelude::*;

use crate::test_support::templates::{Templates, templates};

/// The text of a render, static or written, in one list.
fn words(app: fn() -> Element) -> Vec<String> {
    let found: Templates = templates(app);
    found
        .texts
        .iter()
        .map(|text| (*text).to_owned())
        .chain(found.written)
        .collect()
}
