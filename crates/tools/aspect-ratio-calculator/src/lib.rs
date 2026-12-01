//! Aspect Ratio Calculator, `main`'s
//! `src/components/feature/unit/AspectRatioCalculator.tsx`: a width, a height
//! and a ratio, of which a change to one rewrites another, with a lock to hold
//! one side and presets for the common ratios. It is a `custom` Tool
//! (ADR-0027), so it is built by hand inside the frame, and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body.

use std::time::Duration;

use dioxus::prelude::*;
use logic_aspect_ratio::{Dimension, Input};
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
    AspectRatioCalculator,
    extern "aspect_ratio_calculator" fn AspectRatioCalculatorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn AspectRatioCalculatorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::AspectRatioCalculator.tool().name.to_owned(),
        description: Some(ToolKey::AspectRatioCalculator.tool().description.to_owned()),
        size: DialogSize::Fit,
        triggers: vec!["Calculate"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Calculator {}
        },
    })
}

#[component]
fn Calculator() -> Element {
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
            on_width: move |value| later(form.write().type_width(value)),
            on_height: move |value| later(form.write().type_height(value)),
            on_ratio: move |value| later(form.write().type_ratio(value)),
            on_preset: move |label| {
                form.write().preset(label);
                later(None);
            },
            on_lock: move |side: Dimension| form.write().toggle_lock(side),
        }
    }
}

#[cfg(test)]
mod tests;
