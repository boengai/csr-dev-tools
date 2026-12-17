//! A second code field under the source, `main`'s `secondSource` (JSON Schema
//! Validator's schema): another required input to the same `compute`. While
//! either field is blank the output is its placeholder, not an error. Reset
//! clears both. The two are saved together, the source and the second as the
//! fields `F` the Tool names ([`Stored`]).
//!
//! The second field's text is held where a choice is, so it is typed like one
//! (run and saved once the user pauses) and saved with the source with no
//! state of its own.

use dioxus::prelude::*;
use persist::{Store, migrate_json_schema_bag};
use registry::StorageKey;

use super::noted::Notices;
use super::run::Transform;
use super::saved::{Migration, Stored, saved_migrating};
use super::tool::Tool;
use super::{Compute, Kind, Text, ToolView, Transformer, code_source};
use crate::components::code_field::CodeField;

/// The second input, drawn under the source.
#[derive(Clone, Copy, PartialEq)]
pub struct SecondSource {
    pub label: &'static str,
    /// The editor's `name`, which the specs find it by.
    pub name: &'static str,
    pub placeholder: &'static str,
}

/// The props of a `text` output over a source and a [`SecondSource`], `main`'s
/// `TransformerShell` with a `secondSource` and `notices`. Its `compute` takes
/// the source and the second input, both not blank, and returns the text, or
/// why there is none. The notices are said while there is a result.
pub struct TransformerSecondShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy button.
    pub result_label: String,
    pub result_placeholder: String,
    pub second: SecondSource,
    pub notices: Notices,
    pub compute: fn(&str, &str) -> Result<String, String>,
}

/// Draws the second field: what it is, and the pipeline it types into. Held as
/// a pointer so a Tool without one carries no editor for it.
pub(super) type DrawSecond = fn(SecondSource, &Transform) -> Element;

/// A Tool's second input, and the function that draws it.
#[derive(Clone, Copy)]
pub(super) struct SecondControl {
    source: SecondSource,
    draw: DrawSecond,
}

impl PartialEq for SecondControl {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source && std::ptr::fn_addr_eq(self.draw, other.draw)
    }
}

impl SecondControl {
    /// The control for `source`, drawn as a code field.
    pub(super) fn code(source: SecondSource) -> Self {
        Self {
            source,
            draw: code_second,
        }
    }

    /// The field, over what the pipeline holds.
    pub(super) fn field(&self, transform: &Transform) -> Element {
        (self.draw)(self.source, transform)
    }
}

impl From<TransformerSecondShellProps> for Tool {
    fn from(props: TransformerSecondShellProps) -> Self {
        Self {
            title: props.title,
            description: props.description,
            trigger_label: props.trigger_label,
            source_label: props.source_label,
            source_placeholder: props.source_placeholder,
            result_label: props.result_label,
            result_placeholder: props.result_placeholder,
            compute: Compute::Second(props.compute),
            draw: Text::DRAW,
            controls: None,
            source_button: None,
            notices: Some(props.notices),
            second: Some(SecondControl::code(props.second)),
        }
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source and second input are both code,
    /// saved under `storage_key` as the fields `F` the Tool names. A value
    /// saved as `{jsonData, jsonSchema}`, as JSON Schema Validator once did, is
    /// moved to `{source, schema}` when the Tool opens.
    pub fn transformer_code_second_saved<F: Stored>(
        tool: TransformerSecondShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            Tool::from(tool),
            code_source,
            Some(saved_migrating::<F, LegacyBag>(storage_key)),
        )
    }
}

/// `main`'s `migrateStoredBag`.
pub(super) struct LegacyBag;

impl Migration for LegacyBag {
    fn run(store: &dyn Store, key: &str) {
        migrate_json_schema_bag(store, key);
    }
}

/// The second code field, which has the run fail when its bridge does not
/// load, as the source's does.
fn code_second(second: SecondSource, transform: &Transform) -> Element {
    rsx! {
        SecondEditor { second, transform: *transform }
    }
}

/// A component of its own for the handlers it takes: no other Tool needs them,
/// so the shell holds none. Its text is the pipeline's choice, typed like one.
#[component]
fn SecondEditor(second: SecondSource, transform: Transform) -> Element {
    let mut transform = transform;
    let on_input = use_callback(move |value: String| transform.choose_later(value));
    let on_fault = use_callback(move |message: String| transform.fail(message));
    rsx! {
        CodeField {
            label: second.label,
            name: second.name,
            placeholder: second.placeholder,
            value: transform.choice(),
            on_input,
            on_fault,
        }
    }
}
