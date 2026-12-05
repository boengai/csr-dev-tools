//! The output region of the `markup` kind, `main`'s `MarkupOutput` in its
//! pane: a label with a Copy, over the sanitised markup.
//!
//! This is the one place in the UI where markup reaches the page. It is written
//! with `dangerous_inner_html` from a [`SanitizedMarkup`], which only the
//! bridge's facades can make, and from nothing else: a test reads the sources
//! and fails on any other use.

use std::rc::Rc;

use bridges::dompurify::sanitize_markup;
use bridges::{BridgeError, SanitizedMarkup};
use dioxus::prelude::*;

use crate::components::copy_button::CopyButton;
use crate::components::field_list::Field;
use crate::shells::transformer::output::{placeholder_box, text_of};

/// What the pane shows of a source that is not empty.
#[derive(Debug, PartialEq)]
enum Preview<'a> {
    /// No answer yet: the bridge is loading, or sanitising. The Tool's markup
    /// is not shown, and nor is that of an earlier run that failed.
    Pending,
    /// What the bridge made of the markup. While the next run is pending, it
    /// is still what the last run made, which was sanitised.
    Ready(&'a SanitizedMarkup),
    /// The bridge did not load, or threw.
    Failed(&'a BridgeError),
}

/// `answer` is the last run's, and `finished` says whether a run is still
/// pending after it.
fn preview(answer: Option<&Result<SanitizedMarkup, BridgeError>>, finished: bool) -> Preview<'_> {
    match answer {
        Some(Ok(markup)) => Preview::Ready(markup),
        Some(Err(error)) if finished => Preview::Failed(error),
        _ => Preview::Pending,
    }
}

pub(in crate::shells::transformer) fn markup_output(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    output(label, placeholder, rows, false)
}

pub(in crate::shells::transformer) fn light_markup_output(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    output(label, placeholder, rows, true)
}

/// The region for the one row the shell keeps: the placeholder while it is
/// empty, and otherwise the markup once it is sanitised. The sanitising runs in
/// a component of its own, which is there only while there is markup, so
/// emptying the source drops the last answer rather than keeping it for the
/// next markup.
fn output(label: &str, placeholder: &str, rows: &Rc<[Field]>, light: bool) -> Element {
    let raw = text_of(rows);
    if raw.is_empty() {
        return region(label, String::new(), false, placeholder_box(placeholder));
    }
    rsx! {
        Sanitised { label: label.to_owned(), raw: raw.to_owned(), light }
    }
}

/// Sanitises `raw` with the bridge, and draws what comes of it. A run still
/// waiting when `raw` changes is dropped, so an answer never lands on a newer
/// source.
#[component]
fn Sanitised(label: String, raw: String, light: bool) -> Element {
    let answer = use_resource(use_reactive!(|raw| async move {
        sanitize_markup(&platform::bridges::DOMPURIFY.to_string(), &raw).await
    }));
    let finished = answer.finished();
    let answer = answer.value();
    let answer = answer.read();
    match preview(answer.as_ref(), finished) {
        Preview::Ready(markup) => region(
            &label,
            markup.as_str().to_owned(),
            true,
            shown(markup, light),
        ),
        Preview::Failed(error) => region(&label, String::new(), false, failure(error)),
        Preview::Pending => region(&label, String::new(), false, pending()),
    }
}

/// The region (`data-slot="tool-output"`): the label with its Copy, then the
/// body. Copy takes `copy`, which is what the body shows, and is disabled
/// while there is none.
fn region(label: &str, copy: String, has_value: bool, body: Element) -> Element {
    rsx! {
        section {
            class: "flex min-h-0 w-full grow flex-col gap-1",
            "aria-label": "{label}",
            "data-has-value": has_value.then_some(""),
            "data-output-kind": "markup",
            "data-slot": "tool-output",
            span { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                span { "{label}" }
                CopyButton { label: label.to_owned(), value: copy }
            }
            {body}
        }
    }
}

/// The only `dangerous_inner_html` in the UI. `main`'s `[&_svg]` classes scale
/// a lone SVG down to the pane.
fn shown(markup: &SanitizedMarkup, light: bool) -> Element {
    let ground = if light {
        "bg-white"
    } else {
        "bg-gray-950 prose-invert"
    };
    rsx! {
        div {
            class: "prose min-h-0 max-w-none grow overflow-auto rounded-sm border border-gray-800 p-4 [&_svg]:mx-auto [&_svg]:h-auto [&_svg]:max-w-full {ground}",
            "data-slot": "markup-preview",
            dangerous_inner_html: markup.as_str(),
        }
    }
}

fn pending() -> Element {
    rsx! {
        div {
            class: "flex min-h-24 grow items-center justify-center rounded-sm border border-gray-800 bg-gray-950 p-4 text-body-sm text-gray-600",
            "aria-busy": "true",
            "data-slot": "output-pending",
            role: "status",
            "Preparing the preview…"
        }
    }
}

fn failure(error: &BridgeError) -> Element {
    rsx! {
        div {
            class: "flex min-h-24 grow items-center justify-center rounded-sm border border-gray-800 bg-gray-950 p-4 text-body-sm whitespace-pre-line text-error",
            "data-slot": "output-error",
            role: "alert",
            "The preview could not be made: {error}"
        }
    }
}

#[cfg(test)]
mod tests;
