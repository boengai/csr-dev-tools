//! Chmod Calculator, `main`'s `src/components/feature/security/ChmodCalculator.tsx`:
//! a file mode as octal, as symbolic and as a grid of checkboxes, each kept in
//! step with the others, with presets, a description and the `chmod` command.
//! It is a `custom` Tool (ADR-0027), so it is built by hand inside the frame,
//! and it saves nothing.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so `main`'s
//! reset on close, to 755, needs no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

mod form;
mod view;

use form::Form;
use view::Screen;

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    ChmodCalculator,
    extern "chmod_calculator" fn ChmodCalculatorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn ChmodCalculatorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::ChmodCalculator.tool().name.to_owned(),
        description: Some(ToolKey::ChmodCalculator.tool().description.to_owned()),
        size: DialogSize::Fit,
        triggers: vec!["Calculate Permissions"],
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
    rsx! {
        Screen {
            form: form(),
            on_preset: move |octal| form.write().preset(octal),
            on_octal: move |value| form.write().type_octal(value),
            on_symbolic: move |value| form.write().type_symbolic(value),
            on_toggle: move |(group, bit)| form.write().toggle(group, bit),
        }
    }
}

#[cfg(test)]
mod tests;
