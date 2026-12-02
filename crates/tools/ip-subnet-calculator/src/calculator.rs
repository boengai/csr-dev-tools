//! The Tool's body: the boxes it holds and the page drawn for them.

use dioxus::prelude::*;
use logic_ip_subnet::Input;

use crate::form::Edit;
use crate::view::Screen;

/// The state of the Tool, which lives as long as the body is shown: the three
/// boxes and the mode, as `main` holds them in one `useState`. The result is
/// worked out from them each time they are drawn.
#[component]
pub(crate) fn Calculator() -> Element {
    let mut input = use_signal(Input::default);
    rsx! {
        Screen {
            input: input(),
            on_edit: move |edit: Edit| {
                let next = edit.apply(&input.read());
                input.set(next);
            },
        }
    }
}
