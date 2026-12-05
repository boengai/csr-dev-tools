//! A source rewrite, `main`'s `renderControls` for SVG Viewer: a button above
//! the status slot that replaces the source with what a function makes of it,
//! and runs the Tool at once (`setFieldsImmediate({ source })`), and a note
//! beside it. A [`SourceButton`](super::SourceButton) gives a fixed text; this
//! one reads the source it rewrites.
//!
//! The note says what the last press did for as long as the source is still
//! its output, and otherwise describes the source as it is. A blank source
//! has none, and the button is disabled for it.
//!
//! A Tool's module holds the row only if the Tool has one: the shell reaches it
//! through the Tool's [`Controls`](super::controls::Controls).

use dioxus::prelude::*;

use super::controls::Controls;
use super::run::Transform;
use super::tool::Tool;
use super::{ToolView, Transformer, code_source};
use crate::components::button::{Button, ButtonSize};
use crate::shells::transformer::kind::Kind;
use crate::shells::transformer::tool::TransformerProps;
use crate::text::trim_js;

/// What a press makes: the source it becomes, and what to say of the rewrite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewritten {
    pub source: String,
    pub note: String,
}

/// A button that rewrites the source.
#[derive(Clone, Copy)]
pub struct Rewrite {
    /// What the button says, which is also its name.
    pub label: &'static str,
    /// The rewrite of a source that is not blank.
    pub apply: fn(&str) -> Rewritten,
    /// What to say of a source that is not blank and no press made.
    pub describe: fn(&str) -> String,
}

impl PartialEq for Rewrite {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
            && std::ptr::fn_addr_eq(self.apply, other.apply)
            && std::ptr::fn_addr_eq(self.describe, other.describe)
    }
}

/// The row, with the label of the output it names.
pub(super) struct RewriteRow {
    pub(super) rewrite: Rewrite,
    pub(super) result_label: String,
}

impl Controls for RewriteRow {
    fn initial(&self) -> String {
        String::new()
    }

    fn label(&self, _: &str) -> String {
        self.result_label.clone()
    }

    fn draw(&self, transform: Transform) -> Element {
        rsx! {
            RewriteControl { transform, rewrite: self.rewrite }
        }
    }
}

/// What the note says for `source`: the last rewrite's while it is still the
/// source, nothing for a blank one, and otherwise the description.
fn note(last: Option<&Rewritten>, source: &str, describe: fn(&str) -> String) -> String {
    match last {
        Some(done) if done.source == source => done.note.clone(),
        _ if trim_js(source).is_empty() => String::new(),
        _ => describe(source),
    }
}

/// A press: the rewrite of the source as it is now, which becomes the source.
fn press(mut transform: Transform, apply: fn(&str) -> Rewritten) -> Rewritten {
    let done = apply(&transform.source());
    transform.replace(done.source.clone());
    done
}

#[component]
fn RewriteControl(transform: Transform, rewrite: Rewrite) -> Element {
    let mut last = use_signal(|| None::<Rewritten>);
    let source = transform.source();
    let note = note(last.read().as_ref(), &source, rewrite.describe);
    // One handler for the control's life: a fresh one on every keystroke would
    // stay allocated until the Tool closes.
    let on_press = use_callback(move |()| last.set(Some(press(transform, rewrite.apply))));
    rsx! {
        div { class: "flex flex-wrap items-center gap-4",
            Button {
                size: ButtonSize::Small,
                disabled: trim_js(&source).is_empty(),
                on_click: on_press,
                "{rewrite.label}"
            }
            if !note.is_empty() {
                p { class: "text-body-xs text-gray-500", "{note}" }
            }
        }
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source is code, with a [`Rewrite`]
    /// button above the status slot. It saves nothing.
    pub fn transformer_code_rewrite<K: Kind>(tool: TransformerProps<K>, rewrite: Rewrite) -> Self {
        let row = RewriteRow {
            rewrite,
            result_label: tool.result_label.clone(),
        };
        Self::shell(Tool::from(tool).with_controls(row), code_source, None)
    }
}

impl Tool {
    /// This Tool with `controls` above its status slot.
    fn with_controls(self, controls: impl Controls + 'static) -> Self {
        Self {
            controls: Some(super::controls::ControlSet::new(controls)),
            ..self
        }
    }
}

#[cfg(test)]
mod tests;
