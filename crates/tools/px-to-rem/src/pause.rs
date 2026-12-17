//! The pause before a changed box is solved: `main`'s Tool computation
//! pipeline waits 300 ms after the last keystroke, and a change in that time
//! replaces the solve it was waiting to run.

use std::time::Duration;

use dioxus::prelude::*;
use logic_px_to_rem::Input;
use platform::timers::Timeout;

use crate::form::Form;

const PAUSE: Duration = Duration::from_millis(300);

/// What to call with the job a handler gave back: it replaces the solve the
/// pause is waiting to run, or cancels it when there is none. The solve goes
/// with the Tool that owns the hook.
pub(crate) fn use_pause(mut form: Signal<Form>) -> impl FnMut(Option<Input>) + Copy {
    let mut waiting = use_signal(|| None::<Timeout>);
    move |job| {
        waiting.set(
            job.and_then(|input| Timeout::start(PAUSE, move || form.write().solved(&input)).ok()),
        );
    }
}
