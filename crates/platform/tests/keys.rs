//! The document's key listeners, with real events in a headless browser: where
//! a key was pressed, the modifiers it carries, and its release.

#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::rc::Rc;

use platform::events::{KeyDown, KeyTarget, KeyUp, on_document_key_down, on_document_key_up};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

/// Dispatches a key event of `kind` from a new element in the body, then
/// removes the element.
fn press_in(
    tag: &str,
    attribute: Option<&str>,
    kind: &str,
    init: &web_sys::KeyboardEventInit,
) -> Result<(), JsValue> {
    let document = web_sys::window().and_then(|window| window.document());
    let Some((document, body)) = document.and_then(|doc| doc.body().map(|body| (doc, body))) else {
        return Err("a browser test has a document with a body".into());
    };
    let element = document.create_element(tag)?;
    if let Some(name) = attribute {
        element.set_attribute(name, "")?;
    }
    body.append_child(&element)?;
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(kind, init)?;
    element.dispatch_event(&event)?;
    element.remove();
    Ok(())
}

fn space() -> web_sys::KeyboardEventInit {
    let init = web_sys::KeyboardEventInit::new();
    init.set_bubbles(true);
    init.set_code("Space");
    init.set_key(" ");
    init
}

#[wasm_bindgen_test]
fn a_press_says_what_kind_of_element_it_was_made_in() {
    let heard = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&heard);
    let listener = on_document_key_down(move |press: &KeyDown| {
        seen.borrow_mut().push(press.target());
    });
    assert!(listener.is_ok());

    for tag in ["input", "select", "textarea", "button", "a", "div"] {
        assert_eq!(press_in(tag, None, "keydown", &space()), Ok(()));
    }
    // The attribute alone is enough, and it outranks the tag.
    assert_eq!(
        press_in("div", Some("contenteditable"), "keydown", &space()),
        Ok(())
    );
    assert_eq!(
        press_in("button", Some("contenteditable"), "keydown", &space()),
        Ok(())
    );
    drop(listener);

    assert_eq!(
        *heard.borrow(),
        [
            KeyTarget::TextEntry,
            KeyTarget::TextEntry,
            KeyTarget::TextEntry,
            KeyTarget::Control,
            KeyTarget::Control,
            KeyTarget::Other,
            KeyTarget::TextEntry,
            KeyTarget::TextEntry,
        ]
    );
}

#[wasm_bindgen_test]
fn shift_and_alt_count_as_modifiers() {
    let heard = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&heard);
    let listener = on_document_key_down(move |press: &KeyDown| {
        seen.borrow_mut().push(press.modified());
    });
    assert!(listener.is_ok());

    assert_eq!(press_in("div", None, "keydown", &space()), Ok(()));
    let shift = space();
    shift.set_shift_key(true);
    assert_eq!(press_in("div", None, "keydown", &shift), Ok(()));
    let alt = space();
    alt.set_alt_key(true);
    assert_eq!(press_in("div", None, "keydown", &alt), Ok(()));
    drop(listener);

    assert_eq!(*heard.borrow(), [false, true, true]);
}

#[wasm_bindgen_test]
fn a_release_is_heard_until_the_listener_is_dropped() {
    let heard = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&heard);
    let listener = on_document_key_up(move |release: &KeyUp| {
        seen.borrow_mut()
            .push((release.code().to_owned(), release.key().to_owned()));
    });
    assert!(listener.is_ok());

    assert_eq!(press_in("input", None, "keyup", &space()), Ok(()));
    drop(listener);
    assert_eq!(press_in("input", None, "keyup", &space()), Ok(()));

    assert_eq!(*heard.borrow(), [("Space".to_owned(), " ".to_owned())]);
}
