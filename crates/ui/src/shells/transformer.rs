//! `TransformerShell`, `main`'s `src/components/common/transformer/` (the
//! spec, `docs/ux/transformer.md`): input in one direction, output as you
//! type. Built so far: the `text`, `textarea` and `code` sources, and the
//! `fields` and `text` outputs. Each other kind lands in its own `ui(transformer)` PR
//! (ADR-0038 §3).
//!
//! A Tool's module holds only the source and the output it uses (each Tool's
//! module has a byte ceiling). The shell draws the source through a function
//! pointer, so the one a Tool never names is left out: that keeps `CodeMirror`
//! out of a Tool that edits plain text, in its module and in its page. The output is the
//! shell's type parameter, chosen by the props a Tool builds: the type of
//! `compute` says which output kind it is, and no other is drawn.

mod kind;
mod output;
mod run;

use std::rc::Rc;

use dioxus::prelude::*;

pub use self::kind::{Compute, Draw, Fields, Kind, Text};
use self::run::{Transform, use_transform};
use crate::components::code_field::CodeField;
use crate::components::split_panel::SplitPanel;
use crate::components::text_field::TextField;
use crate::components::textarea_field::TextareaField;
use crate::components::tool_status::ToolStatus;
use crate::entry::{ToolView, Transformer};
use crate::frame::tool_frame::ToolFrame;

/// What a Transformer Tool hands its shell: [`TransformerShellProps`] for a
/// `fields` output, [`TransformerTextShellProps`] for a `text` one. `K` is the
/// output kind, and only `compute` depends on it.
pub struct TransformerProps<K: Kind> {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy and Download buttons.
    pub result_label: String,
    /// The empty state, phrased as an instruction ("Paste JSON to format it").
    pub result_placeholder: String,
    /// The output for a source that is not blank, or why there is none. The
    /// reason shows in the status slot, never in a toast. `fn(&str) ->
    /// Result<Vec<Field>, String>` for a `fields` output, and `fn(&str) ->
    /// Result<String, String>` for a `text` one.
    pub compute: K::Compute,
}

/// The props of a `fields` output: rows of a label and a value, each with a
/// Copy. Its `compute` returns the rows.
pub type TransformerShellProps = TransformerProps<Fields>;

/// The props of a `text` output, `main`'s default `outputKind`: a block of
/// text, with a Copy in its label that takes all of it. Its `compute` returns
/// the text, which is shown and copied exactly as it is.
pub type TransformerTextShellProps = TransformerProps<Text>;

// Not derived: a derive would ask `K` itself to be `Clone`.
impl<K: Kind> Clone for TransformerProps<K> {
    fn clone(&self) -> Self {
        Self {
            title: self.title.clone(),
            description: self.description.clone(),
            trigger_label: self.trigger_label,
            source_label: self.source_label.clone(),
            source_placeholder: self.source_placeholder.clone(),
            result_label: self.result_label.clone(),
            result_placeholder: self.result_placeholder.clone(),
            compute: self.compute,
        }
    }
}

/// What the shell takes of a Tool's props, whatever the output kind: the
/// `compute` of its kind, and how its output is drawn.
#[derive(Clone)]
struct Tool {
    title: String,
    description: Option<String>,
    trigger_label: &'static str,
    source_label: String,
    source_placeholder: String,
    result_label: String,
    result_placeholder: String,
    compute: Compute,
    draw: Draw,
}

impl<K: Kind> From<TransformerProps<K>> for Tool {
    fn from(props: TransformerProps<K>) -> Self {
        Self {
            title: props.title,
            description: props.description,
            trigger_label: props.trigger_label,
            source_label: props.source_label,
            source_placeholder: props.source_placeholder,
            result_label: props.result_label,
            result_placeholder: props.result_placeholder,
            compute: K::compute(props.compute),
            draw: K::DRAW,
        }
    }
}

/// Two Tools never share a `compute`, so its address tells them apart.
impl PartialEq for Tool {
    fn eq(&self, other: &Self) -> bool {
        self.compute == other.compute
            && std::ptr::fn_addr_eq(self.draw, other.draw)
            && (&self.title, &self.description, self.trigger_label)
                == (&other.title, &other.description, other.trigger_label)
            && (&self.source_label, &self.source_placeholder)
                == (&other.source_label, &other.source_placeholder)
            && (&self.result_label, &self.result_placeholder)
                == (&other.result_label, &other.result_placeholder)
    }
}

/// Draws the source field: its label, a sample input, its text, what it does
/// with an edit, and the run it can fail, for a field that cannot work (a
/// bridge that did not load).
type Source = fn(String, String, String, EventHandler<String>, &Transform) -> Element;

/// What the shell draws: a Tool's props, and the source field they take.
#[derive(Props, Clone)]
struct ShellProps {
    tool: Tool,
    source: Source,
}

impl PartialEq for ShellProps {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool && std::ptr::fn_addr_eq(self.source, other.source)
    }
}

/// `main`'s `sourceKind: 'text'`: one line.
fn text_source(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    _: &Transform,
) -> Element {
    rsx! {
        TextField {
            label,
            name: SOURCE_NAME,
            placeholder,
            value,
            on_input,
        }
    }
}

/// `main`'s `sourceKind: 'textarea'`: several lines.
fn textarea_source(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    _: &Transform,
) -> Element {
    rsx! {
        TextareaField {
            label,
            name: SOURCE_NAME,
            placeholder,
            value,
            on_input,
        }
    }
}

/// `main`'s `sourceKind: 'code'`, its default: several lines in `CodeMirror`.
fn code_source(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    transform: &Transform,
) -> Element {
    rsx! {
        CodeSource {
            label,
            placeholder,
            value,
            on_input,
            transform: *transform,
        }
    }
}

/// The code field, which has the run fail when its bridge does not load, so the
/// status slot says why. A component of its own for the handler that takes: no
/// other kind needs one, so the shell holds none.
#[component]
fn CodeSource(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    transform: Transform,
) -> Element {
    let mut transform = transform;
    let on_fault = use_callback(move |message: String| transform.fail(message));
    rsx! {
        CodeField {
            label,
            name: SOURCE_NAME,
            placeholder,
            value,
            on_input,
            on_fault,
        }
    }
}

/// The source field's `name`, which the specs find it by.
const SOURCE_NAME: &str = "dialog-source";

/// A Transformer Tool's view takes its source from the constructor and its
/// output from the props: [`TransformerShellProps`] for `fields`,
/// [`TransformerTextShellProps`] for `text`.
impl ToolView<Transformer> {
    /// A Transformer Tool's view, its source a one-line `text` field.
    pub fn transformer<K: Kind>(tool: TransformerProps<K>) -> Self {
        Self::new(rsx! {
            TransformerShell { tool: Tool::from(tool), source: text_source as Source }
        })
    }

    /// A Transformer Tool's view whose source is a `textarea`, `main`'s
    /// `sourceKind: 'textarea'`: a field that fills the source pane and
    /// scrolls its text.
    pub fn transformer_textarea<K: Kind>(tool: TransformerProps<K>) -> Self {
        Self::new(rsx! {
            TransformerShell { tool: Tool::from(tool), source: textarea_source as Source }
        })
    }

    /// A Transformer Tool's view whose source is code, `main`'s default
    /// `sourceKind`: a field that fills the source pane in `CodeMirror`, with
    /// line numbers, bracket matching and search.
    pub fn transformer_code<K: Kind>(tool: TransformerProps<K>) -> Self {
        Self::new(rsx! {
            TransformerShell { tool: Tool::from(tool), source: code_source as Source }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn TransformerShell(props: ShellProps) -> Element {
    let ShellProps { tool, source } = props;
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
    } = tool;
    let mut transform = use_transform(compute);
    // One handler for the shell's life: a fresh one on every keystroke would
    // stay allocated until the Tool closes.
    let on_input = use_callback(move |value: String| transform.input(value));
    let (rows, error) = match transform.output() {
        Ok(rows) => (rows, None),
        // A stale result beside an error would read as valid output.
        Err(error) => (Rc::from([]), Some(error)),
    };
    rsx! {
        ToolFrame {
            title,
            description,
            triggers: vec![trigger_label],
            // Clears the source and keeps the controls.
            on_reset: move |()| transform.reset(),
            div { class: "flex w-full grow flex-col gap-4",
                ToolStatus { error }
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
