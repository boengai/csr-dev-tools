//! The `live` run, `main`'s `run: { mode: 'live' }`: Lorem Ipsum with a `text`
//! output, Crontab with a `fields` one. It is the random shell without the
//! button and the key: a change to an option already generates
//! (`Generator::set_options`), and opening runs the Tool once.

use std::rc::Rc;

use dioxus::prelude::*;

use super::fields::fields_output;
use super::frame::GeneratorFrame;
use super::props::{LiveFieldsProps, LiveProps, LiveTextProps, Options};
use super::run::use_shell;
use super::saved::{Open, ShellProps, open_local};
use crate::components::field_list::Field;
use crate::entry::{Generator as GeneratorLayout, ToolView};
use crate::shells::text_output::text_block;

impl ToolView<GeneratorLayout> {
    /// A Generator Tool's view for a `live` run and a `text` output. It saves its
    /// options as `generator_random_list` does: at once as they change, reading
    /// them on open without writing, and dropping the output on close.
    pub fn generator_live_text<O: Options>(tool: LiveTextProps<O>) -> Self {
        Self::new(rsx! {
            LiveTextShell::<O> { tool, open: open_local as Open }
        })
    }

    /// A Generator Tool's view for a `live` run and a `fields` output: saved,
    /// run and dropped as `generator_live_text`'s is.
    pub fn generator_live_fields<O: Options>(tool: LiveFieldsProps<O>) -> Self {
        Self::new(rsx! {
            LiveFieldsShell::<O> { tool, open: open_local as Open }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
pub(super) fn LiveTextShell<O: Options>(props: ShellProps<LiveTextProps<O>>) -> Element {
    let label = props.tool.output.label;
    let placeholder = props.tool.output.placeholder;
    live(props, |text: &String| {
        text_block(label, label, placeholder, text)
    })
}

#[expect(non_snake_case, reason = "a component, named as one")]
pub(super) fn LiveFieldsShell<O: Options>(props: ShellProps<LiveFieldsProps<O>>) -> Element {
    let output = props.tool.output;
    live(props, |rows: &Rc<[Field]>| {
        fields_output(output.label, output.placeholder, rows)
    })
}

/// The options and the output in the shell's frame, whatever the Tool makes:
/// `draw` is the output kind's.
fn live<O: Options, T: Clone + Default + 'static, Out: Clone + PartialEq + 'static>(
    props: ShellProps<LiveProps<O, T, Out>>,
    draw: impl FnOnce(&T) -> Element,
) -> Element {
    let ShellProps { tool, open } = props;
    let (mut generator, set_options, generate) = use_shell(tool.generate, tool.storage_key, open);
    let (output, error) = generator.shown();
    rsx! {
        GeneratorFrame {
            error,
            generate,
            on_reset: move |()| generator.clear(),
            title: tool.title.clone(),
            description: tool.description.clone(),
            trigger_label: tool.trigger_label,
            input: rsx! {
                div { class: "flex flex-col gap-4", {(tool.options)(&generator.options(), set_options)} }
            },
            output: draw(&output),
        }
    }
}
