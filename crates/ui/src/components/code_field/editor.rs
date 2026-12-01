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
    value: String,
    on_input: EventHandler<String>,
    on_fault: EventHandler<String>,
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
            on_input,
            on_fault,
        }))
    });
    *latest.borrow_mut() = Latest {
        value: value.to_owned(),
        on_input,
        on_fault,
    };
    let mut editor = use_signal(|| None::<Editor>);
    let value = value.to_owned();
    let (id, placeholder) = (id.to_owned(), placeholder.to_owned());
    let opening = Rc::clone(&latest);
    // Reads no signal, so it runs once: after the first render is in the page.
    use_effect(move || {
        let (id, placeholder, latest) = (id.clone(), placeholder.clone(), Rc::clone(&opening));
        spawn(async move {
            let options = options(&id, &placeholder, latest.borrow().value.clone());
            let heard = Rc::clone(&latest);
            let on_change = move |doc| {
                let on_input = heard.borrow().on_input;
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
            && let Err(error) = editor.set_value(&value)
        {
            let on_fault = latest.borrow().on_fault;
            on_fault.call(error.to_string());
        }
    }));
}
