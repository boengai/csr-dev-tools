//! A `CodeMirror` editor in a panel, from the bundle with SQL.

use std::cell::RefCell;
use std::rc::Rc;

use bridges::codemirror::{self, Editor, Language, Options, Size};
use dioxus::prelude::*;

/// What an editor opens with and keeps.
#[component]
pub(super) fn CodeBox(
    /// Names the element `CodeMirror` draws in; one box at a time has it.
    name: String,
    label: &'static str,
    placeholder: &'static str,
    height: &'static str,
    #[props(default)] sql: bool,
    value: ReadSignal<String>,
    on_input: EventHandler<String>,
) -> Element {
    let id = format!("db-diagram-{name}");
    let mut editor = use_signal(|| None::<Editor>);
    // The text the editor holds, as far as Rust knows: a `value` equal to it is
    // not sent back to it.
    let held = use_hook(|| Rc::new(RefCell::new(String::new())));
    let (opening, parent) = (Rc::clone(&held), id.clone());
    // Reads no signal, so it runs once: after the element is in the page.
    use_effect(move || {
        let options = Options {
            doc: value.peek().clone(),
            placeholder: Some(placeholder.to_owned()),
            aria_label: Some(label.to_owned()),
            size: Size::Compact,
            language: if sql { Language::Sql } else { Language::None },
            height: Some(height.to_owned()),
            ..Options::default()
        };
        opening.borrow_mut().clone_from(&options.doc);
        let (typed, parent) = (Rc::clone(&opening), parent.clone());
        spawn(async move {
            let url = platform::bridges::CODEMIRROR_LANG.to_string();
            let on_change = move |doc: String| {
                typed.borrow_mut().clone_from(&doc);
                on_input.call(doc);
            };
            match codemirror::mount(&url, &parent, &options, on_change).await {
                Ok(opened) => editor.set(Some(opened)),
                Err(error) => ui::primitives::toast::error(error.to_string()),
            }
        });
    });
    use_effect(move || {
        let value = value.read();
        if let Some(editor) = editor.read().as_ref()
            && *held.borrow() != *value
        {
            held.borrow_mut().clone_from(&value);
            if let Err(error) = editor.set_value(&value) {
                ui::primitives::toast::error(error.to_string());
            }
        }
    });
    rsx! {
        div {
            class: "flex max-h-[90dvh] min-h-0 w-full grow flex-col overflow-scroll [&_.cm-editor]:min-h-0 [&_.cm-editor]:flex-1 [&>div]:flex [&>div]:min-h-0 [&>div]:flex-1 [&>div]:flex-col",
            "data-testid": "code-input-{name}",
            div { id }
        }
    }
}
