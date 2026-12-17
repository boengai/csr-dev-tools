//! A `text` output over a source and a second input whose text the Tool checks
//! somewhere that `compute` cannot wait for: JSON Schema Validator's check runs in
//! a worker, with a deadline, so that a schema that never finishes costs the
//! deadline and not the tab (#725).
//!
//! The shell's pipeline runs 300 ms after the last keystroke as it does for any
//! `text` Tool, but what it makes is only the request: the second input as the
//! row's label and the source as its value. The output asks the Tool for the text
//! ([`Checked::check`]) and draws what it answers. Why there is none shows in the
//! status slot, as SVG Viewer's late error does, and never in the pane or a
//! toast, and a valid answer says [`Checked::VALID`] there. A question still
//! waiting when the next one comes, or when the Tool closes, is dropped: the
//! Tool's future is dropped with it, and the Tool stops its worker from that.
//!
//! The second input is saved with the source, as [`TransformerSecondShellProps`]
//! has it (`second.rs`).
//!
//! [`TransformerSecondShellProps`]: super::TransformerSecondShellProps

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use dioxus::prelude::*;
use registry::StorageKey;

use super::late::{use_late_extras_report, use_late_report};
use super::query::{Run, use_asked};
use super::saved::{Stored, saved_migrating};
use super::second::{LegacyBag, SecondControl, SecondSource};
use super::tool::Tool;
use super::{Compute, ToolView, Transformer, code_source};
use crate::components::field_list::Field;
use crate::shells::text_output::text_block;
use crate::text::trim_js;

/// A Tool whose text for a source and a second input is made by its own check.
pub trait Checked: 'static {
    /// What a valid result says in the status slot, `main`'s `notices`.
    const VALID: &'static str;

    /// The text for a source and a second input that are not blank, or why there
    /// is none. The future is dropped when the answer is no longer wanted, and
    /// the Tool stops what it started then.
    fn check(source: String, second: String) -> impl Future<Output = Result<String, String>>;
}

/// The props of a `text` output over a source and a [`SecondSource`] that a
/// [`Checked`] Tool answers: [`TransformerSecondShellProps`](super::TransformerSecondShellProps)
/// without a `compute` or `notices`, which the Tool's [`Checked`] has instead.
pub struct TransformerCheckedShellProps {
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
}

type Asked = Pin<Box<dyn Future<Output = Result<String, String>>>>;

/// The Tool's [`Checked::check`], as one pointer. Two Tools never share one.
#[derive(Clone, Copy)]
struct Ask(fn(String, String) -> Asked);

impl PartialEq for Ask {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

fn ask<C: Checked>(source: String, second: String) -> Asked {
    Box::pin(C::check(source, second))
}

/// What the shell's pipeline makes: not the text, but the one row the output asks
/// the Tool about, the second input its label and the source its value. While the
/// second input is blank there is none: that is the empty state, not an error.
#[expect(
    clippy::unnecessary_wraps,
    reason = "`Compute::ChosenFields` takes a `compute` that can fail"
)]
fn request(source: &str, second: &str) -> Result<Vec<Field>, String> {
    if trim_js(second).is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![Field::new(second, source)])
}

fn checked_tool<C: Checked>(props: TransformerCheckedShellProps) -> Tool {
    Tool {
        title: props.title,
        description: props.description,
        trigger_label: props.trigger_label,
        source_label: props.source_label,
        source_placeholder: props.source_placeholder,
        result_label: props.result_label,
        result_placeholder: props.result_placeholder,
        compute: Compute::ChosenFields(request),
        draw: checked_output::<C>,
        controls: None,
        source_button: None,
        notices: None,
        second: Some(SecondControl::code(props.second)),
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source and second input are both code and
    /// whose text a [`Checked`] Tool makes, saved under `storage_key` as the fields
    /// `F` the Tool names. A value saved as `{jsonData, jsonSchema}` is moved to
    /// `{source, schema}` when the Tool opens, as
    /// [`transformer_code_second_saved`](Self::transformer_code_second_saved) does.
    pub fn transformer_code_second_checked_saved<C: Checked, F: Stored>(
        tool: TransformerCheckedShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            checked_tool::<C>(tool),
            code_source,
            Some(saved_migrating::<F, LegacyBag>(storage_key)),
        )
    }
}

/// The shell's [`Draw`](super::Draw) for a [`Checked`] Tool. `rows` is what
/// [`request`] made, and none while either input is blank, when the Tool is not
/// asked and the last answer is dropped.
fn checked_output<C: Checked>(label: &str, placeholder: &str, rows: &Rc<[Field]>) -> Element {
    if rows.is_empty() {
        return text_block(label, label, placeholder, "");
    }
    rsx! {
        Checking {
            label: label.to_owned(),
            placeholder: placeholder.to_owned(),
            ask: Ask(ask::<C>),
            valid: C::VALID,
            run: Run(Rc::clone(rows)),
        }
    }
}

/// Asks the Tool, and draws what it answers. While the next answer is awaited the
/// last one stays, as `main` keeps its result until the next run.
#[component]
fn Checking(
    label: String,
    placeholder: String,
    ask: Ask,
    valid: &'static str,
    run: Run,
) -> Element {
    let answer = use_asked(&run, ask.0);
    let answer = answer.value();
    let answer = answer.read();
    let (text, error) = match answer.as_ref() {
        Some(Ok(text)) => (text.as_str(), None),
        Some(Err(error)) => ("", Some(error.as_str())),
        None => ("", None),
    };
    use_late_report(error);
    let says_valid = answer.as_ref().is_some_and(Result::is_ok);
    use_late_extras_report(
        if says_valid {
            vec![valid.to_owned()]
        } else {
            Vec::new()
        },
        None,
    );
    text_block(&label, &label, &placeholder, text)
}

#[cfg(test)]
mod tests;
