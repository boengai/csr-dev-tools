//! [`wrap_tab`] against a real page, in a browser (docs/quality/gates.md →
//! "Browser tests"): focus that left the root with the element that had it.

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{Document, Element, HtmlElement, KeyboardEvent, KeyboardEventInit};

use super::{wrap_fallen_tab, wrap_tab};
use crate::ElementRef;
use crate::events::Listener;

fn missing(what: &str) -> JsValue {
    JsValue::from_str(what)
}

fn document() -> Result<Document, JsValue> {
    web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| missing("a document"))
}

fn body() -> Result<HtmlElement, JsValue> {
    document()?.body().ok_or_else(|| missing("a body"))
}

fn button(element: Option<Element>) -> Result<HtmlElement, JsValue> {
    element
        .and_then(|button| button.dyn_into().ok())
        .ok_or_else(|| missing("a button"))
}

fn wrapped(root: &HtmlElement) -> Result<[Listener; 2], JsValue> {
    let root = ElementRef::of(root.clone().into());
    let made = |error: crate::Error| missing(&error.to_string());
    Ok([
        wrap_tab(&root).map_err(made)?,
        wrap_fallen_tab(&root).map_err(made)?,
    ])
}

/// A root of two buttons in the page, and the buttons.
fn page() -> Result<(HtmlElement, HtmlElement, HtmlElement), JsValue> {
    let root: HtmlElement = document()?
        .create_element("div")?
        .dyn_into()
        .map_err(|_| missing("an HTML element"))?;
    root.set_tab_index(-1);
    root.set_inner_html("<button>first</button><button>last</button>");
    body()?.append_child(&root)?;
    let (first, last) = (
        button(root.first_element_child())?,
        button(root.last_element_child())?,
    );
    Ok((root, first, last))
}

/// Whether Tab pressed on `<body>`, where focus falls when the element that
/// had it is removed, had its default prevented.
fn tab_on_body(shift: bool) -> Result<bool, JsValue> {
    let init = KeyboardEventInit::new();
    init.set_key("Tab");
    init.set_shift_key(shift);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let press = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init)?;
    body()?.dispatch_event(&press)?;
    Ok(press.default_prevented())
}

/// Where focus is, as a test names it.
#[derive(Debug, PartialEq)]
enum Focus {
    Body,
    Root,
    First,
    Last,
}

/// What a Tab press did: whether it was prevented, and where focus is after.
type Pressed = (bool, Focus);

/// Takes focus to `from` (0 for the first button, 1 for the last), removes
/// that button so that focus falls to `<body>`, and presses Tab there.
fn press_after_removing(from: usize, shift: bool) -> Result<Pressed, JsValue> {
    let (root, first, last) = page()?;
    let _wrap = wrapped(&root)?;
    let (removed, kept) = if from == 0 {
        (&first, &last)
    } else {
        (&last, &first)
    };
    removed.focus()?;
    removed.remove();
    if document()?.active_element().as_ref() != Some(body()?.as_ref()) {
        return Err(missing("focus did not fall to the body"));
    }
    let prevented = tab_on_body(shift)?;
    let at = document()?.active_element();
    root.remove();
    let focus = match at {
        Some(at) if &at == root.as_ref() => Focus::Root,
        Some(at) if &at == kept.as_ref() => {
            if from == 0 {
                Focus::Last
            } else {
                Focus::First
            }
        }
        _ => Focus::Body,
    };
    Ok((prevented, focus))
}

/// #306: React's focus trap recovers when the focused element is removed, and
/// a Tab that `<body>` hears never reached the root's listener.
#[wasm_bindgen_test]
fn tab_after_the_focused_last_stop_is_removed_stays_in_the_root() {
    // The browser's own Tab goes on, from the root.
    assert_eq!(press_after_removing(1, false), Ok((false, Focus::Root)));
}

#[wasm_bindgen_test]
fn shift_tab_after_the_focused_first_stop_is_removed_wraps_to_the_last() {
    assert_eq!(press_after_removing(0, true), Ok((true, Focus::Last)));
}

#[wasm_bindgen_test]
fn a_tab_that_body_hears_while_focus_is_in_the_root_is_left_alone() {
    fn outcome() -> Result<Pressed, JsValue> {
        let (root, first, _last) = page()?;
        let _wrap = wrapped(&root)?;
        first.focus()?;
        let prevented = tab_on_body(false)?;
        let kept = document()?.active_element().as_ref() == Some(first.as_ref());
        root.remove();
        Ok((prevented, if kept { Focus::First } else { Focus::Body }))
    }
    assert_eq!(outcome(), Ok((false, Focus::First)));
}
