use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::{attributes, text};

mod events;

#[test]
fn its_state_and_id_reach_the_input() {
    fn on() -> Element {
        rsx! {
            Switch { checked: true, id: "bg-animation", on_change: move |_| {} }
        }
    }
    let set = attributes(on);
    assert_eq!(set.get("checked"), Some(&AttributeValue::Bool(true)));
    assert_eq!(set.get("id"), Some(&text("bg-animation")));
}

/// What the owner was called with, in order.
type Log = Rc<RefCell<Vec<bool>>>;

#[component]
fn Logged(checked: bool) -> Element {
    let log = use_context::<Log>();
    rsx! {
        Switch {
            checked,
            id: "bg-animation",
            on_change: move |on| log.borrow_mut().push(on),
        }
    }
}

/// A switch drawn with `checked`, sent `sent` to its `name` listener.
fn asked(checked: bool, name: &'static str, sent: events::Sent) -> Vec<bool> {
    let log = Log::default();
    let mut vdom =
        VirtualDom::new_with_props(Logged, LoggedProps { checked }).with_root_context(log.clone());
    events::send(&mut vdom, name, sent);
    log.borrow().clone()
}

#[test]
fn a_change_asks_for_the_state_the_input_now_has() {
    assert_eq!(asked(false, "change", events::Sent::Checked(true)), [true]);
    assert_eq!(asked(true, "change", events::Sent::Checked(false)), [false]);
}

#[test]
fn enter_asks_for_the_other_state_and_another_key_asks_for_nothing() {
    let enter = || events::Sent::Key(Key::Enter);
    assert_eq!(asked(false, "keydown", enter()), [true]);
    assert_eq!(asked(true, "keydown", enter()), [false]);
    let escape = events::Sent::Key(Key::Escape);
    assert_eq!(asked(false, "keydown", escape), [] as [bool; 0]);
}
