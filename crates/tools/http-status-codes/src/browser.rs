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
            form: form(),
            on_query: move |value| form.write().type_query(value),
            on_category: move |category| form.write().pick(category),
        }
    }
}
