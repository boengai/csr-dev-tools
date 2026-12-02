//! What every Generator shell draws around its options and its output: the
//! Tool's frame, the status slot and the two panes. The run and the output kind
//! are the shells' own.

use dioxus::prelude::*;

use crate::components::split_panel::SplitPanel;
use crate::components::tool_status::ToolStatus;
use crate::frame::tool_frame::ToolFrame;

/// The Tool's dialog (or page) with `error` in the status slot above `input`
/// and `output`. `generate` runs once each time the body mounts, which is when
/// the dialog opens, and `on_reset` when it closes.
#[component]
pub(super) fn GeneratorFrame(
    title: String,
    description: Option<String>,
    trigger_label: &'static str,
    on_reset: EventHandler<()>,
    generate: Callback<()>,
    error: Option<String>,
    input: Element,
    output: Element,
) -> Element {
    rsx! {
        ToolFrame {
            title,
            description,
            triggers: vec![trigger_label],
            on_reset,
            // In the body, so it runs when the dialog opens, not when the tile
            // is drawn, and again each time it opens.
            Generates { generate }
            div { class: "flex w-full grow flex-col gap-4",
                ToolStatus { error }
                SplitPanel { input, output }
            }
        }
    }
}

/// Runs the Tool once, when the dialog's body mounts: `main`'s
/// `GeneratorOnOpen`.
#[component]
fn Generates(generate: Callback<()>) -> Element {
    use_effect(move || generate.call(()));
    rsx! {}
}
