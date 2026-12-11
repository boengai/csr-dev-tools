use dioxus::core::AttributeValue;

use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::test_support::click::{click, click_listeners, with_clicks};
use crate::test_support::{attributes, text};

#[test]
fn its_name_its_test_id_and_its_disabled_state_reach_the_button() {
    fn app() -> Element {
        rsx! {
            Button {
                aria_label: "Download report",
                test_id: "download-btn",
                disabled: true,
                on_click: move |()| {},
            }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("aria-label"), Some(&text("Download report")));
    assert_eq!(set.get("data-testid"), Some(&text("download-btn")));
    assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(true)));
}

#[test]
fn what_a_caller_leaves_out_is_not_set_on_the_button() {
    fn app() -> Element {
        rsx! {
            Button { on_click: move |()| {}, "Load sample" }
        }
    }
    let set = attributes(app);
    for name in ["aria-label", "data-testid"] {
        assert!(
            matches!(set.get(name), None | Some(AttributeValue::None)),
            "{name} is {:?}",
            set.get(name)
        );
    }
    // The interpreter removes a boolean attribute that is false.
    assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(false)));
}

#[test]
fn an_unavailable_button_says_so_and_is_not_disabled() {
    fn app() -> Element {
        rsx! {
            Button { unavailable: true, on_click: move |()| {}, "Download" }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("aria-disabled"), Some(&text("true")));
    // `disabled` would take keyboard focus off it.
    assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(false)));
    let Some(AttributeValue::Text(class)) = set.get("class") else {
        panic!("no class: {set:?}");
    };
    // Whole classes: the base ones hold `disabled:pointer-events-none`.
    for dimmed in ["pointer-events-none", "opacity-50"] {
        assert!(class.split_whitespace().any(|one| one == dimmed), "{class}");
    }
}

#[test]
fn an_available_button_does_not_say_it_is_unavailable() {
    fn app() -> Element {
        rsx! {
            Button { on_click: move |()| {}, "Download" }
        }
    }
    let set = attributes(app);
    let Some(AttributeValue::Text(class)) = set.get("class") else {
        panic!("no class: {set:?}");
    };
    assert!(
        !class
            .split_whitespace()
            .any(|one| one == "pointer-events-none")
    );
    assert!(matches!(
        set.get("aria-disabled"),
        None | Some(AttributeValue::None)
    ));
}

/// Presses the one button of a `Button` that is `unavailable` or not, and
/// counts what its handler did.
fn presses(unavailable: bool) -> u32 {
    #[derive(Clone)]
    struct Presses(Rc<Cell<u32>>);

    let presses = Presses(Rc::default());
    let mut dom = VirtualDom::new(move || {
        let Presses(count) = use_context::<Presses>();
        let unavailable = use_context::<Rc<Cell<bool>>>().get();
        rsx! {
            Button {
                unavailable,
                on_click: move |()| count.set(count.get() + 1),
                "Download"
            }
        }
    })
    .with_root_context(presses.clone())
    .with_root_context(Rc::new(Cell::new(unavailable)));
    with_clicks(|| {
        let [button] = click_listeners(&mut dom)[..] else {
            panic!("one button");
        };
        click(&mut dom, button);
    });
    presses.0.get()
}

#[test]
fn a_press_reaches_the_handler_unless_the_button_is_unavailable() {
    assert_eq!(presses(false), 1);
    assert_eq!(presses(true), 0, "an unavailable button does nothing");
}
