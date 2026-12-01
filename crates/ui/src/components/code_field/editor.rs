//! The editor inside a [`CodeField`](super::CodeField): opened once its
//! element is in the page, and kept in step with the field's value.

use std::cell::RefCell;
use std::rc::Rc;

use bridges::codemirror::{self, Editor, Options};
use dioxus::prelude::*;

/// What the editor needs of the last render. It outlives the render that
/// started it: the bridge loads after that, and `CodeMirror` calls back long
/// after it.
struct Latest {
    /// The text the editor opens with, kept until the effect that opens it
    /// takes it. From then on the editor holds the document, and `shown` says
    /// which.
    value: String,
    opening: bool,
    shown: Shown,
    on_input: EventHandler<String>,
    on_fault: EventHandler<String>,
}

/// The document the editor holds, as far as Rust knows: the one it opened
/// with, or last reported, or was last given. A `value` equal to it is not sent
/// again, which a keystroke's round trip would otherwise do.
#[derive(Default)]
struct Shown(Option<String>);

impl Shown {
    fn hold(&mut self, doc: &str) {
        match &mut self.0 {
            Some(held) => doc.clone_into(held),
            None => self.0 = Some(doc.to_owned()),
        }
    }

    /// The editor refused a document: what it holds is not known, so the next
    /// `value` is sent whatever it is.
    fn forget(&mut self) {
        self.0 = None;
    }

    /// Whether the editor must be given `value`, which it then holds.
    fn needs(&mut self, value: &str) -> bool {
        let differs = self.0.as_deref() != Some(value);
        if differs {
            self.hold(value);
        }
        differs
    }
}

/// The id of the element `CodeMirror` draws in, for the field `id`.
pub(super) fn editor_id(id: &str) -> String {
    format!("{id}-editor")
}

/// The textbox takes the id a `<label for>` names, and the label's id.
pub(super) fn options(id: &str, placeholder: &str, doc: String) -> Options {
    Options {
        doc,
        placeholder: Some(placeholder.to_owned()),
        id: Some(id.to_owned()),
        aria_labelledby: Some(format!("{id}-label")),
        ..Options::default()
    }
}

/// Opens the editor in the field's element once it is in the page, and drops
/// it, with that element, when the field goes.
pub(super) fn use_code_editor(
    id: &str,
    placeholder: &str,
    value: &str,
    on_input: EventHandler<String>,
    on_fault: EventHandler<String>,
) {
    let latest = use_hook(|| {
        Rc::new(RefCell::new(Latest {
            value: String::new(),
            opening: false,
            shown: Shown::default(),
            on_input,
            on_fault,
        }))
    });
    let mut editor = use_signal(|| None::<Editor>);
    {
        let mut latest = latest.borrow_mut();
        // Only the opening reads it: after that, `value` is told to the editor.
        if !latest.opening {
            value.clone_into(&mut latest.value);
        }
        (latest.on_input, latest.on_fault) = (on_input, on_fault);
    }
    let value = value.to_owned();
    let (id, placeholder) = (id.to_owned(), placeholder.to_owned());
    let opening = Rc::clone(&latest);
    // Reads no signal, so it runs once: after the first render is in the page.
    use_effect(move || {
        let (id, placeholder, latest) = (id.clone(), placeholder.clone(), Rc::clone(&opening));
        spawn(async move {
            let doc = {
                let mut latest = latest.borrow_mut();
                latest.opening = true;
                let doc = std::mem::take(&mut latest.value);
                latest.shown.hold(&doc);
                doc
            };
            let options = options(&id, &placeholder, doc);
            let heard = Rc::clone(&latest);
            let on_change = move |doc: String| {
                let on_input = {
                    let mut heard = heard.borrow_mut();
                    heard.shown.hold(&doc);
                    heard.on_input
                };
                on_input.call(doc);
            };
            let url = platform::bridges::CODEMIRROR.to_string();
            match codemirror::mount(&url, &editor_id(&id), &options, on_change).await {
                Ok(opened) => editor.set(Some(opened)),
                Err(error) => {
                    let on_fault = latest.borrow().on_fault;
                    on_fault.call(error.to_string());
                }
            }
        });
    });
    // Runs again when the editor opens, for a value that changed while it loaded.
    use_effect(use_reactive!(|value| {
        if let Some(editor) = editor.read().as_ref()
            && latest.borrow_mut().shown.needs(&value)
            && let Err(error) = editor.set_value(&value)
        {
            let on_fault = {
                let mut latest = latest.borrow_mut();
                latest.shown.forget();
                latest.on_fault
            };
            on_fault.call(error.to_string());
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> Shown {
        let mut shown = Shown::default();
        shown.hold("{}");
        shown
    }

    /// What the user typed comes back as `value`: the editor has it.
    #[test]
    fn a_value_the_editor_already_holds_is_not_sent_again() {
        assert!(!shown().needs("{}"));
    }

    /// Back to a document the editor held before is a change like any other.
    #[test]
    fn a_value_that_differs_is_sent_once_and_then_held() {
        let mut shown = shown();
        assert!(shown.needs("[1]"));
        assert!(!shown.needs("[1]"));
        assert!(shown.needs("{}"));
    }

    /// A document the editor refused is not one it holds: asking for it again
    /// sends it again.
    #[test]
    fn a_value_the_editor_refused_is_sent_again() {
        let mut shown = shown();
        assert!(shown.needs("[1]"));
        shown.forget();
        assert!(shown.needs("[1]"));
        assert!(!shown.needs("[1]"));
    }
}
