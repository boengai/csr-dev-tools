//! A query over a code source, `main`'s `renderControls` and `copyAll` for
//! `JSONPath` Evaluator: a one-line field for the expression, a button that loads
//! a sample source, and a cheatsheet of expressions. The output is `fields`
//! rows with a Copy for all of them.
//!
//! The rows come from an Engine bridge, which `compute` cannot wait for. So
//! `compute` only hands the output the source and the expression, and the
//! output asks the Tool for the rows ([`Queried::answer`]). Why there are none
//! shows in the status slot, as SVG Viewer's late error does. While the next
//! answer is awaited, the last one stays, as `main` keeps its result until the
//! next run.
//!
//! The expression is held where a choice is, so it is typed like one and saved
//! with the source.

mod controls;
mod output;

use std::future::Future;
use std::marker::PhantomData;
use std::rc::Rc;

use persist::{Store, migrate_jsonpath_bag};
use registry::StorageKey;

use self::controls::{OnClose, QueryRow};
use self::output::query_output;
pub(super) use self::output::{Run, use_asked};
use super::controls::ControlSet;
use super::saved::{Migration, Stored, saved_migrating};
use super::tool::Tool;
use super::{Compute, SourceButton, ToolView, Transformer, code_source};
use crate::components::field_list::Field;

/// The expression field, and what sits with it.
#[derive(Clone, Copy, PartialEq)]
pub struct Query {
    pub label: &'static str,
    /// The input's `name`, which the specs find it by.
    pub name: &'static str,
    pub placeholder: &'static str,
    /// What the field holds when nothing was saved.
    pub initial: &'static str,
    /// The button beside the field, which gives the source a sample.
    pub sample: SourceButton,
    /// Names the button that opens the cheatsheet.
    pub cheatsheet_label: &'static str,
    /// Each expression and what it matches. A press of one puts it in the
    /// field.
    pub cheatsheet: &'static [(&'static str, &'static str)],
}

/// What the Tool answers for a source and an expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The output's rows. None is the empty state.
    pub rows: Rc<[Field]>,
    /// What the Copy in the output's label takes. Empty disables it.
    pub copy_all: String,
}

/// A Tool whose rows an Engine bridge makes from its source and an expression.
pub trait Queried: 'static {
    const QUERY: Query;

    /// The key an older version saved `{expression, jsonInput}` under.
    const OLDER_KEY: StorageKey;

    /// The rows for a source that is not blank and the expression as typed, or
    /// why there are none.
    fn answer(source: String, expression: String) -> impl Future<Output = Result<Answer, String>>;

    /// Run when the Tool closes, to drop what its bridge keeps.
    fn closed();
}

/// The props of a `fields` output over a source and a [`Query`], which the
/// Tool's [`Queried`] answers.
pub struct TransformerQueryShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy button.
    pub result_label: &'static str,
    pub result_placeholder: String,
}

/// What the shell's pipeline runs: not the rows, but the one row the output
/// asks the Tool about, the expression its label and the source its value.
#[expect(
    clippy::unnecessary_wraps,
    reason = "`Compute::ChosenFields` takes a `compute` that can fail"
)]
fn request(source: &str, expression: &str) -> Result<Vec<Field>, String> {
    Ok(vec![Field::new(expression, source)])
}

fn query_tool<Q: Queried>(props: TransformerQueryShellProps) -> Tool {
    Tool {
        title: props.title,
        description: props.description,
        trigger_label: props.trigger_label,
        source_label: props.source_label,
        source_placeholder: props.source_placeholder,
        result_label: String::new(),
        result_placeholder: props.result_placeholder,
        compute: Compute::ChosenFields(request),
        draw: query_output::<Q>,
        controls: Some(ControlSet::new(QueryRow {
            query: Q::QUERY,
            closed: OnClose(Q::closed),
            result_label: props.result_label,
        })),
        source_button: None,
        notices: None,
        second: None,
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view with a code source and a [`Query`], saved
    /// under `storage_key` as the fields `F` the Tool names. What an older
    /// version saved under [`Queried::OLDER_KEY`] is moved there when the Tool
    /// opens.
    pub fn transformer_code_query_saved<Q: Queried, F: Stored>(
        tool: TransformerQueryShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            query_tool::<Q>(tool),
            code_source,
            Some(saved_migrating::<F, OlderBag<Q>>(storage_key)),
        )
    }
}

/// `main`'s `migrateLegacyBag`.
struct OlderBag<Q>(PhantomData<Q>);

impl<Q: Queried> Migration for OlderBag<Q> {
    fn run(store: &dyn Store, key: &str) {
        migrate_jsonpath_bag(store, Q::OLDER_KEY.as_str(), key, Q::QUERY.initial);
    }
}

#[cfg(test)]
mod tests;
