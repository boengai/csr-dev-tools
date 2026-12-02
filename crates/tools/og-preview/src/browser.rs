//! The Tool's body: the form it holds and the page drawn for it.

use dioxus::prelude::*;

use crate::form::Form;
use crate::view::Screen;

/// The state of the Tool, which lives as long as the body is shown.
#[component]
pub(crate) fn Browser() -> Element {
    let mut form = use_signal(Form::default);
    rsx! {
        Screen {
            config: form().config().clone(),
            on_input: move |(field, value)| form.write().type_into(field, value),
        }
    }
}
