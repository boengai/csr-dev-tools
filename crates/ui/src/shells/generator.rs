//! `GeneratorShell`, `main`'s `src/components/common/generator/` (the spec,
//! `docs/ux/generator.md`): options in, output out, with no source text.
//! Built so far: the `random` run and the `list` output. Each other run and
//! each other output kind lands in its own `ui(generator)` PR (ADR-0038 §3).
//!
//! The Tool draws its options and generates its values; the shell owns the
//! rest: the options saved under the Tool's key, the status slot, the
//! Generate button and its key, the output and what closing the dialog does.

mod action;
mod list;
mod props;
mod run;
mod saved;

use std::rc::Rc;

use dioxus::prelude::*;

use self::action::GenerateAction;
use self::list::list_output;
pub use self::props::{DrawOptions, Generate, GeneratorProps, ListOutput, Options};
use self::run::use_generator;
use self::saved::{Open, open_local};
use crate::components::split_panel::SplitPanel;
use crate::components::tool_status::ToolStatus;
use crate::entry::{Generator as GeneratorLayout, ToolView};
use crate::frame::tool_frame::ToolFrame;

/// What the shell draws: a Tool's props, and where it saves.
#[derive(Props)]
struct ShellProps<O: Options> {
    tool: GeneratorProps<O>,
    open: Open,
}

impl<O: Options> Clone for ShellProps<O> {
    fn clone(&self) -> Self {
        Self {
            tool: self.tool.clone(),
            open: self.open,
        }
    }
}

impl<O: Options> PartialEq for ShellProps<O> {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool && std::ptr::fn_addr_eq(self.open, other.open)
    }
}

impl ToolView<GeneratorLayout> {
    /// A Generator Tool's view for a `random` run and a `list` output: Password
    /// and UUID. It saves its options under [`GeneratorProps::storage_key`] at
    /// once as they change. Opening reads them and writes nothing, and
    /// generates; closing drops the output and keeps the options.
    pub fn generator_random_list<O: Options>(tool: GeneratorProps<O>) -> Self {
        Self::new(rsx! {
            GeneratorShell::<O> { tool, open: open_local as Open }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn GeneratorShell<O: Options>(props: ShellProps<O>) -> Element {
    let ShellProps { tool, open } = props;
    let mut generator = use_generator(&tool, open);
    let set_options = use_callback(move |options: O| generator.set_options(options));
    let generate = use_callback(move |()| generator.generate());
    let (values, error) = match generator.output() {
        Some(Ok(values)) => (values, None),
        // A stale output beside an error would read as valid.
        Some(Err(error)) => (Rc::default(), Some(error)),
        None => (Rc::default(), None),
    };
    rsx! {
        ToolFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            triggers: vec![tool.trigger_label],
            on_reset: move |()| generator.clear(),
            // In the body, so it runs when the dialog opens, not when the tile
            // is drawn, and again each time it opens.
            Generates { generate }
            div { class: "flex w-full grow flex-col gap-4",
                ToolStatus { error }
                SplitPanel {
                    input: rsx! {
                        div { class: "flex flex-col gap-4",
                            div { class: "flex flex-col gap-4",
                                {(tool.options)(&generator.options(), set_options)}
                            }
                            GenerateAction { label: tool.generate_label, on_generate: generate }
                        }
                    },
                    output: list_output(tool.output, &values),
                }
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

#[cfg(test)]
mod tests;
