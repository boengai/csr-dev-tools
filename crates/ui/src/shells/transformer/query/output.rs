//! The output region: the Tool's rows, with a Copy for all of them in the
//! label.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use dioxus::prelude::*;

use super::{Answer, Queried};
use crate::components::copy_button::CopyButton;
use crate::components::field_list::{Field, FieldList};
use crate::shells::transformer::late::use_late_report;
use crate::shells::transformer::output::placeholder_box;

type Asked = Pin<Box<dyn Future<Output = Result<Answer, String>>>>;

/// The Tool's [`Queried::answer`], as one pointer. Two Tools never share one.
#[derive(Clone, Copy)]
pub(super) struct Ask(pub(super) fn(String, String) -> Asked);

impl PartialEq for Ask {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// What the pipeline ran last. Each run is a new one, equal to no other, so a
/// run over the same text asks again, as `main` computes again: a bridge that
/// did not load gets another try.
#[derive(Clone)]
pub(in crate::shells::transformer) struct Run(pub(in crate::shells::transformer) Rc<[Field]>);

impl PartialEq for Run {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

pub(super) fn ask<Q: Queried>(source: String, expression: String) -> Asked {
    Box::pin(Q::answer(source, expression))
}

/// The shell's [`Draw`](crate::shells::transformer::Draw) for a [`Queried`]
/// Tool. `rows` is what [`request`](super::request) made, and none while the
/// source is blank, when the Tool is not asked and the last answer is dropped.
pub(super) fn query_output<Q: Queried>(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    if rows.is_empty() {
        return region(label, placeholder, None);
    }
    rsx! {
        Answered {
            label: label.to_owned(),
            placeholder: placeholder.to_owned(),
            ask: Ask(ask::<Q>),
            run: Run(Rc::clone(rows)),
        }
    }
}

/// Asks `ask` the run's first row, the label as the second input and the value as
/// the source, again for each new run. The question the last run asked and
/// nobody has answered is dropped when the next one starts, or when the caller
/// goes, so an answer never lands on a newer source.
pub(in crate::shells::transformer) fn use_asked<T: 'static, Fut>(
    run: &Run,
    ask: impl Fn(String, String) -> Fut + Copy + 'static,
) -> Resource<Result<T, String>>
where
    Fut: Future<Output = Result<T, String>> + 'static,
{
    let run = run.clone();
    use_resource(use_reactive!(|run| async move {
        let Some(request) = run.0.first() else {
            return Err(String::new());
        };
        ask(request.value.clone(), request.label.clone()).await
    }))
}

/// Asks the Tool, and draws what it answers. A question still waiting when the
/// next one comes is dropped, so an answer never lands on a newer source.
#[component]
pub(super) fn Answered(label: String, placeholder: String, ask: Ask, run: Run) -> Element {
    let answer = use_asked(&run, ask.0);
    let answer = answer.value();
    let answer = answer.read();
    let (answered, error) = match answer.as_ref() {
        Some(Ok(answered)) => (Some(answered), None),
        Some(Err(error)) => (None, Some(error.as_str())),
        None => (None, None),
    };
    use_late_report(error);
    region(&label, &placeholder, answered)
}

/// The region (`data-slot="tool-output"`). Rows bring the Copy for all of them;
/// without rows there is the placeholder and no Copy, as on `main`.
fn region(label: &str, placeholder: &str, answered: Option<&Answer>) -> Element {
    let answered = answered.filter(|answered| !answered.rows.is_empty());
    rsx! {
        section {
            class: "flex min-h-0 w-full grow flex-col gap-1",
            "aria-label": "{label}",
            "data-has-value": answered.is_some().then_some(""),
            "data-output-kind": "fields",
            "data-slot": "tool-output",
            span { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                span { "{label}" }
                if let Some(answered) = answered {
                    CopyButton {
                        label: label.to_owned(),
                        value: answered.copy_all.clone(),
                    }
                }
            }
            if let Some(answered) = answered {
                FieldList { fields: Rc::clone(&answered.rows) }
            } else {
                {placeholder_box(placeholder)}
            }
        }
    }
}
