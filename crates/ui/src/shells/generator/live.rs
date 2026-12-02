//! The `live` run with a `text` output, `main`'s `run: { mode: 'live' }` and
//! `kind: 'text'`: Lorem Ipsum, and Markdown Table once it has its typed cells.
//! It is the random shell without the button and the key: a change to an
//! option already generates (`Generator::set_options`), and opening runs the
//! Tool once.

use std::rc::Rc;

use dioxus::prelude::*;

use super::frame::GeneratorFrame;
use super::props::{Edit, LiveTextProps, Options};
use super::run::use_generator;
use super::saved::{Open, ShellProps, open_local};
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
}

#[expect(non_snake_case, reason = "a component, named as one")]
pub(super) fn LiveTextShell<O: Options>(props: ShellProps<LiveTextProps<O>>) -> Element {
    let ShellProps { tool, open } = props;
    let mut generator = use_generator(tool.generate, tool.storage_key, open);
    let set_options = use_callback(move |edit: Edit<O>| generator.set_options(edit));
    let generate = use_callback(move |()| generator.generate());
    let (text, error) = match generator.output() {
        Some(Ok(text)) => (text, None),
        // A stale output beside an error would read as valid.
        Some(Err(error)) => (Rc::default(), Some(error)),
        None => (Rc::default(), None),
    };
    let label = tool.output.label;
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
            output: text_block(label, label, tool.output.placeholder, &text),
        }
    }
}
