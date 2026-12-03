//! `GeneratorShell`, `main`'s `src/components/common/generator/` (the spec,
//! `docs/ux/generator.md`): options in, output out, with no source text.
//! Built so far: the `random` run with the `list` output, and the `live` run
//! with the `text` and `fields` outputs and, with an option that is typed, the
//! `text` and `swatches` outputs. Each other run and each other output kind
//! lands in its own `ui(generator)` PR (ADR-0038 §3).
//!
//! The Tool draws its options and generates its values; the shell owns the
//! rest: the options saved under the Tool's key, the status slot, the
//! Generate button and its key, the output and what closing the dialog does.

mod action;
mod fields;
mod frame;
mod image;
mod list;
mod live;
mod picture;
mod props;
mod run;
mod saved;
mod swatches;
mod typed;

use dioxus::prelude::*;

use self::action::GenerateAction;
use self::frame::GeneratorFrame;
pub use self::image::{ImageOutput, LiveTypedImageProps, Picture, PictureDownload, PictureFile};
use self::list::list_output;
pub use self::props::{
    Draw, DrawOptions, DrawTypedOptions, Edit, FieldsOutput, Generate, GenerateText,
    GeneratorProps, ListOutput, LiveFieldsProps, LiveProps, LiveTextProps, LiveTypedSwatchesProps,
    LiveTypedTextProps, Options, Swatch, Swatches, SwatchesOutput, TextOutput,
};
use self::run::use_shell;
use self::saved::{Open, ShellProps, open_local};
use crate::entry::{Generator as GeneratorLayout, ToolView};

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
fn GeneratorShell<O: Options>(props: ShellProps<GeneratorProps<O>>) -> Element {
    let ShellProps { tool, open } = props;
    let (mut generator, set_options, generate) = use_shell(tool.generate, tool.storage_key, open);
    let (values, error) = generator.shown();
    rsx! {
        GeneratorFrame {
            title: tool.title.clone(),
            description: tool.description.clone(),
            trigger_label: tool.trigger_label,
            on_reset: move |()| generator.clear(),
            generate,
            error,
            input: rsx! {
                div { class: "flex flex-col gap-4",
                    div { class: "flex flex-col gap-4", {(tool.options)(&generator.options(), set_options)} }
                    GenerateAction { label: tool.generate_label, on_generate: generate }
                }
            },
            output: list_output(tool.output, &values),
        }
    }
}

#[cfg(test)]
mod tests;
