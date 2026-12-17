//! The Tool's body: the four boxes it holds and the pause before a change to
//! one of them is solved.

use std::time::Duration;

use dioxus::prelude::*;
use logic_number_base::Fields;
use platform::timers::Timeout;

use crate::view::Screen;

/// How long after the last keystroke a changed box is solved, as `main`'s
/// Tool computation pipeline waits.
const PAUSE: Duration = Duration::from_millis(300);

/// The state of the Tool, which lives as long as the body is shown.
#[component]
pub(crate) fn Converter() -> Element {
    let mut fields = use_signal(Fields::default);
    // The solve the pause is waiting to run. A new change replaces it, a
    // cleared box cancels it, and it goes with the Tool.
    let mut waiting = use_signal(|| None::<Timeout>);
    rsx! {
        Screen {
            fields: fields(),
            on_input: move |(field, text)| {
                let job = fields.write().type_into(field, text);
                waiting
                    .set(
                        job
                            .and_then(|job| {
                                Timeout::start(PAUSE, move || fields.write().solved(&job)).ok()
                            }),
                    );
            },
        }
    }
}
