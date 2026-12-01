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
use ui::components::tool_status::ToolStatus;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

mod form;
mod view;

use form::Form;
use view::{Grid, Inputs, Presets, Readouts};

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
    let current = form();
    rsx! {
        div { class: "flex w-full grow flex-col gap-6",
            Presets {
                active: current.octal().to_owned(),
                on_pick: move |octal| form.write().preset(octal),
            }
            Inputs {
                octal: current.octal().to_owned(),
                symbolic: current.symbolic().to_owned(),
                on_octal: move |value| form.write().type_octal(value),
                on_symbolic: move |value| form.write().type_symbolic(value),
            }
            ToolStatus { error: current.error().map(str::to_owned) }
            Grid {
                state: current.state(),
                on_toggle: move |(group, bit)| form.write().toggle(group, bit),
            }
            Readouts {
                description: current.description(),
                command: current.command(),
            }
        }
    }
}

#[cfg(test)]
mod tests;
