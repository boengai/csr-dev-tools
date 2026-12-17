//! `GeneratorShell`, `main`'s `src/components/common/generator/` (the spec,
//! `docs/ux/generator.md`): options in, output out, with no source text.
//! Built so far: the `random` run with the `list` output, and with the `files`
//! output when it waits for the browser (`slow`), and the `live` run with the
//! `text` and `fields` outputs and, with an option that is typed, the `text`,
//! `swatches` and `image` outputs. Each other run and each other output kind
//! lands in its own `ui(generator)` PR (ADR-0038 §3).
//!
//! The Tool draws its options and generates its values; the shell owns the
//! rest: the options saved under the Tool's key, the status slot, the
//! Generate button and its key, the output and what closing the dialog does.

pub(in crate::shells) mod action;
mod downloads;
mod fields;
mod files;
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
mod waits;

use dioxus::prelude::*;

use self::action::{GenerateAction, SlowAction};
use self::downloads::use_saver;
use self::files::files_output;
pub use self::files::{FilesOutput, FilesProps, GenerateFiles, GeneratorFile};
use self::frame::random_frame;
pub use self::image::{ImageOutput, LiveTypedImageProps, Picture, PictureDownload, PictureFile};
use self::list::list_output;
pub use self::props::{
    Draw, DrawOptions, DrawTypedOptions, Edit, FieldsOutput, Generate, GenerateText,
    GeneratorProps, ListOutput, LiveFieldsProps, LiveProps, LiveTextProps, LiveTypedSwatchesProps,
    LiveTypedTextProps, Making, Options, Swatch, Swatches, SwatchesOutput, TextOutput,
};
use self::run::use_shell;
use self::saved::{Open, ShellProps, open_local};
use self::waits::Waits;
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

    /// A Generator Tool's view for a `random` run that waits and a `files`
    /// output: RSA Key Generator, whose keys take the browser seconds. Saved,
    /// run and dropped as `generator_random_list`'s is, and it shows nothing of
    /// the run before while the new one is awaited (`main`'s `slow`).
    pub fn generator_random_files<O: Options>(tool: FilesProps<O>) -> Self {
        Self::new(rsx! {
            FilesShell::<O> { tool, open: open_local as Open }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn GeneratorShell<O: Options>(props: ShellProps<GeneratorProps<O>>) -> Element {
    let ShellProps { tool, open } = props;
    let (mut generator, set_options, generate) = use_shell(tool.generate, tool.storage_key, open);
    let (values, error) = generator.shown();
    let action = rsx! {
        GenerateAction { label: tool.generate_label, on_generate: generate }
    };
    let on_reset = EventHandler::new(move |()| generator.clear());
    random_frame(
        &tool,
        error,
        (generate, on_reset),
        (
            (tool.options)(&generator.options(), set_options),
            action,
            list_output(tool.output, &values),
        ),
    )
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn FilesShell<O: Options>(props: ShellProps<FilesProps<O>>) -> Element {
    let ShellProps { tool, open } = props;
    let waits = Waits::new(tool.generate);
    let (mut generator, set_options, generate) = use_shell(waits, tool.storage_key, open);
    let (files, error) = generator.shown();
    let busy = generator.busy();
    let saver = use_saver();
    // Generate and its key wait for the run in hand. An option, and opening,
    // start another and make it stale.
    let press = use_callback(move |()| {
        if !generator.busy() {
            generate.call(());
        }
    });
    let action = rsx! {
        SlowAction { label: tool.generate_label, busy, on_generate: press }
    };
    let on_reset = EventHandler::new(move |()| generator.clear());
    random_frame(
        &tool,
        error,
        (generate, on_reset),
        (
            (tool.options)(&generator.options(), set_options),
            action,
            files_output(tool.output, &files, &saver),
        ),
    )
}

#[cfg(test)]
mod tests;
