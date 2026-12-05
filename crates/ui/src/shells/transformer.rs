//! `TransformerShell`, `main`'s `src/components/common/transformer/` (the
//! spec, `docs/ux/transformer.md`): input in one direction, output as you
//! type. Each output kind and source lands in its own `ui(transformer)` PR (ADR-0038 §3).
//!
//! A Tool's module holds only the source and the output it uses (each Tool's
//! module has a byte ceiling). The shell draws the source through a function
//! pointer, so the one a Tool never names is left out: that keeps `CodeMirror`
//! out of a Tool that edits plain text, in its module and in its page. The output is the
//! shell's type parameter, chosen by the props a Tool builds: the type of
//! `compute` says which output kind it is, and no other is drawn.

mod adjust;
mod choice;
mod controlled;
mod controls;
mod formatter;
mod image;
mod keyed;
mod kind;
mod markup;
mod name_toggles;
mod noted;
mod options;
mod output;
mod pickers;
mod presets;
mod run;
mod saved;
mod second;
mod select_check;
mod selects;
mod source;
mod source_button;
mod tool;
mod zones;

use std::rc::Rc;

use dioxus::prelude::*;
use registry::StorageKey;

pub use self::adjust::{Adjust, RowColor, RowRange, TransformerAdjustShellProps};
pub use self::choice::Choice;
pub use self::formatter::{
    BeautifyFirst, Format, MinifyFirst, Opens, TransformerFormatterShellProps,
};
pub use self::image::{TransformerImage, TransformerImageShellProps};
pub use self::keyed::KeyField;
pub use self::kind::{
    Compute, Draw, Fields, Image, ImageWithText, Kind, LightMarkup, Markup, Text, TextForm,
};
pub use self::markup::{TransformerLightMarkupShellProps, TransformerMarkupShellProps};
pub use self::name_toggles::{
    NameField, NameToggles, Press, Toggle, TransformerNameTogglesShellProps,
};
pub use self::noted::Notices;
pub use self::options::{Options, OptionsSelect, Picked};
pub use self::pickers::{Picker, Pickers};
pub use self::presets::{Preset, Presets};
use self::run::use_transform;
pub use self::saved::Stored;
use self::saved::{Fields as SourceOnly, Storage, saved};
pub use self::second::{SecondSource, TransformerSecondShellProps};
pub use self::select_check::{RowCheck, SelectCheck, TransformerSelectCheckShellProps};
pub use self::selects::{Picks, RowSelect, Selects};
use self::source::{Source, code_source, text_source, textarea_source};
pub use self::source_button::SourceButton;
use self::tool::Tool;
pub use self::tool::{
    TransformerChoiceShellProps, TransformerKeyedShellProps, TransformerOptionsShellProps,
    TransformerProps, TransformerSelectsShellProps, TransformerShellProps,
    TransformerTextShellProps,
};
pub use self::zones::{Chosen, TransformerZonesShellProps, Zone, Zones};
use crate::components::split_panel::SplitPanel;
use crate::components::tool_status::ToolStatus;
use crate::entry::{ToolView, Transformer};
use crate::frame::tool_frame::ToolFrame;

/// What the shell draws: a Tool's props, and the source field they take.
#[derive(Props, Clone)]
struct ShellProps {
    tool: Tool,
    source: Source,
    /// Where the source is saved, for a Tool that saves it.
    storage: Option<Storage>,
}

impl PartialEq for ShellProps {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool
            && std::ptr::fn_addr_eq(self.source, other.source)
            && self.storage == other.storage
    }
}

/// A Tool's view takes its source from the constructor, its output from the props:
/// [`TransformerShellProps`] (`fields`), [`TransformerTextShellProps`] (`text`),
/// [`TransformerImageShellProps`] (`image`), [`TransformerMarkupShellProps`] (`markup`).
impl ToolView<Transformer> {
    /// A Transformer Tool's view, its source a one-line `text` field.
    pub fn transformer<K: Kind>(tool: TransformerProps<K>) -> Self {
        Self::shell(Tool::from(tool), text_source, None)
    }

    /// [`transformer`](Self::transformer) for a Tool that saves its source
    /// under `storage_key`, `main`'s `storageKey`: read on mount, written
    /// 300 ms after typing stops, and flushed when the Tool closes or the
    /// page is left. It takes either output kind.
    pub fn transformer_saved<K: Kind>(tool: TransformerProps<K>, storage_key: StorageKey) -> Self {
        Self::shell(
            Tool::from(tool),
            text_source,
            Some(saved::<SourceOnly>(storage_key)),
        )
    }

    /// [`transformer_saved`](Self::transformer_saved) with a [`SourceButton`]
    /// above the status slot, `main`'s "Use my UA": a press sets, runs and saves the source.
    pub fn transformer_saved_source_button<K: Kind>(
        tool: TransformerProps<K>,
        storage_key: StorageKey,
        button: SourceButton,
    ) -> Self {
        Self::shell(
            Tool::from(tool).with_source_button(button),
            text_source,
            Some(saved::<SourceOnly>(storage_key)),
        )
    }

    /// A Transformer Tool's view whose source is a `textarea`, `main`'s
    /// `sourceKind: 'textarea'`: a field that fills the source pane and
    /// scrolls its text.
    pub fn transformer_textarea<K: Kind>(tool: TransformerProps<K>) -> Self {
        Self::shell(Tool::from(tool), textarea_source, None)
    }

    /// [`transformer_textarea`](Self::transformer_textarea) for a Tool that
    /// saves its source under `storage_key`, as
    /// [`transformer_saved`](Self::transformer_saved) does.
    pub fn transformer_textarea_saved<K: Kind>(
        tool: TransformerProps<K>,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            Tool::from(tool),
            textarea_source,
            Some(saved::<SourceOnly>(storage_key)),
        )
    }

    /// A Transformer Tool's view whose source is code, `main`'s default
    /// `sourceKind`: a field that fills the source pane in `CodeMirror`, with
    /// line numbers, bracket matching and search.
    pub fn transformer_code<K: Kind>(tool: TransformerProps<K>) -> Self {
        Self::shell(Tool::from(tool), code_source, None)
    }

    /// [`transformer_code`](Self::transformer_code) for a Tool that saves its
    /// source under `storage_key`, as
    /// [`transformer_textarea_saved`](Self::transformer_textarea_saved) does.
    /// A restored source is the editor's first document.
    pub fn transformer_code_saved<K: Kind>(
        tool: TransformerProps<K>,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            Tool::from(tool),
            code_source,
            Some(saved::<SourceOnly>(storage_key)),
        )
    }

    /// A Transformer Tool's view whose source is a `textarea` and whose `text`
    /// output follows [`Options`]: a select and a row of toggles. What they hold
    /// is saved with the source under `storage_key`, as the fields `F` the Tool
    /// names ([`Stored`]), and restored on mount.
    pub fn transformer_textarea_options_saved<F: Stored>(
        tool: TransformerOptionsShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            Tool::from(tool),
            textarea_source,
            Some(saved::<F>(storage_key)),
        )
    }

    /// A Transformer Tool's view whose source is code and whose `text` output
    /// follows [`Selects`]: a row of selects, some of which show only while
    /// another holds a value. What they hold is saved with the source under
    /// `storage_key`, as the fields `F` the Tool names ([`Stored`]), and
    /// restored on mount.
    pub fn transformer_code_selects_saved<F: Stored>(
        tool: TransformerSelectsShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(Tool::from(tool), code_source, Some(saved::<F>(storage_key)))
    }

    /// Only a saved Tool's constructor names [`saved`], so a Tool that saves
    /// nothing passes `None` and does not carry the code that reads and writes it.
    fn shell(tool: Tool, source: Source, storage: Option<Storage>) -> Self {
        Self::new(rsx! {
            TransformerShell { tool, source, storage }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn TransformerShell(props: ShellProps) -> Element {
    let ShellProps {
        tool,
        source,
        storage,
    } = props;
    let Tool {
        title,
        description,
        trigger_label,
        source_label,
        source_placeholder,
        result_label,
        result_placeholder,
        compute,
        draw,
        controls,
        source_button,
        notices,
        second,
    } = tool;
    let initial = controls
        .as_ref()
        .map_or_else(String::new, |controls| controls.get().initial());
    let mut transform = use_transform(
        compute,
        &initial,
        storage.map(|Storage { key, open }| (open, key.as_str())),
    );
    // One handler for the shell's life: a fresh one on every keystroke would
    // stay allocated until the Tool closes.
    let on_input = use_callback(move |value: String| transform.input(value));
    let on_source_button = use_callback(move |()| {
        if let Some(source) = source_button.and_then(|control| (control.button.source)()) {
            transform.replace(source);
        }
    });
    let result_label = match &controls {
        Some(controls) => controls.get().label(&transform.choice()),
        None => result_label,
    };
    let (rows, error) = match transform.output() {
        Ok(rows) => (rows, None),
        // A stale result beside an error would read as valid output.
        Err(error) => (Rc::from([]), Some(error)),
    };
    // `main` asks for notices of a result, so not of an error or of no result.
    let notices = notices
        .filter(|_| error.is_none() && !rows.is_empty())
        .map_or_else(Vec::new, |notices| notices(&rows));
    rsx! {
        ToolFrame {
            title,
            description,
            triggers: vec![trigger_label],
            // Clears the source and the second input, and keeps the controls.
            on_reset: move |()| transform.reset_of(second.is_some()),
            div { class: "flex w-full grow flex-col gap-4",
                if let Some(controls) = &controls {
                    {controls.get().draw(transform)}
                }
                if let Some(control) = &source_button {
                    {(control.draw)(&control.button, on_source_button)}
                }
                ToolStatus { error, notices }
                SplitPanel {
                    input: rsx! {
                        {
                            source(
                                source_label,
                                source_placeholder,
                                transform.source(),
                                on_input,
                                &transform,
                            )
                        }
                        {second.as_ref().map(|second| second.field(&transform))}
                    },
                    output: rsx! {
                        {draw(&result_label, &result_placeholder, &rows)}
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
