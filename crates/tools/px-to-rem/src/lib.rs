//! PX to REM, `main`'s `src/components/feature/unit/UnitPxToRem.tsx`: a length
//! in pixels and in root font sizes, of which a change to one rewrites the
//! other, and a base font size they are worked at. It is a `custom` Tool
//! (ADR-0027), so it is built by hand inside the frame, and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body.

use std::time::Duration;

use dioxus::prelude::*;
use logic_px_to_rem::Input;
use platform::timers::Timeout;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

mod form;
mod view;

use form::Form;
use view::Screen;

/// How long after the last keystroke a changed box is solved, as `main`'s
/// Tool computation pipeline waits.
const PAUSE: Duration = Duration::from_millis(300);

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    PxToRem,
    extern "px_to_rem" fn PxToRemEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn PxToRemEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::PxToRem.tool().name.to_owned(),
        description: Some(ToolKey::PxToRem.tool().description.to_owned()),
        size: DialogSize::Fit,
        triggers: vec!["Convert"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Converter {}
        },
    })
}

#[component]
fn Converter() -> Element {
    let mut form = use_signal(Form::default);
    // The solve the pause is waiting to run. Replacing or clearing it cancels
    // it, and it goes with the Tool.
    let mut pending = use_signal(|| None::<Timeout>);
    let mut later = move |job: Option<Input>| {
        pending.set(
            job.and_then(|input| Timeout::start(PAUSE, move || form.write().solved(&input)).ok()),
        );
    };
    rsx! {
        Screen {
            form: form(),
            on_px: move |value| later(form.write().type_px(value)),
            on_rem: move |value| later(form.write().type_rem(value)),
            on_base: move |value| later(Some(form.write().type_base(value))),
        }
    }
}

#[cfg(test)]
mod tests;
