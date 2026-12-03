//! What every Generator shell draws around its options and its output: the
//! Tool's frame, the status slot and the two panes. The run and the output kind
//! are the shells' own.

use dioxus::prelude::*;

use super::props::{Draw, GeneratorProps, LiveProps, Options};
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

/// A `random` Tool's frame: the `options` it drew with the `action` that
/// generates again under them, and the `output`.
pub(super) fn random_frame<O: Options, G, Out>(
    tool: &GeneratorProps<O, G, Out>,
    error: Option<String>,
    (generate, on_reset): (Callback<()>, EventHandler<()>),
    (options, action, output): (Element, Element, Element),
) -> Element {
    rsx! {
        GeneratorFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            trigger_label: tool.trigger_label,
            on_reset,
            generate,
            error,
            input: rsx! {
                div { class: "flex flex-col gap-4",
                    div { class: "flex flex-col gap-4", {options} }
                    {action}
                }
            },
            output,
        }
    }
}

/// A `live` Tool's frame: its title, trigger and description, the `error` and
/// the `input` and `output` it drew.
pub(super) fn live_frame<O: Options, T, Out, D: Draw>(
    tool: &LiveProps<O, T, Out, D>,
    error: Option<String>,
    generate: Callback<()>,
    on_reset: EventHandler<()>,
    input: Element,
    output: Element,
) -> Element {
    rsx! {
        GeneratorFrame {
            error,
            generate,
            on_reset,
            title: tool.title.clone(),
            description: tool.description.clone(),
            trigger_label: tool.trigger_label,
            input: rsx! {
                div { class: "flex flex-col gap-4", {input} }
            },
            output,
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
