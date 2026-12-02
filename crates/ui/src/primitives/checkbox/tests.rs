use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::{attributes, attributes_of, text};

pub(crate) mod events;

fn absent(value: Option<&AttributeValue>) -> bool {
    matches!(value, None | Some(AttributeValue::None))
}

#[test]
fn a_checked_box_is_checked_and_an_unchecked_one_is_not() {
    fn on() -> Element {
        rsx! {
            Checkbox { checked: true, on_change: move |_| {} }
        }
    }
    fn off() -> Element {
        rsx! {
            Checkbox { checked: false, on_change: move |_| {} }
        }
    }
    assert_eq!(
        attributes(on).get("checked"),
        Some(&AttributeValue::Bool(true))
    );
    assert_eq!(
        attributes(off).get("checked"),
        Some(&AttributeValue::Bool(false))
    );
}

#[test]
fn its_name_and_its_id_reach_the_input_and_are_left_off_when_not_given() {
    fn named() -> Element {
        rsx! {
            Checkbox {
                checked: false,
                aria_label: "owner read permission",
                id: "import-sql-panel-merge",
                on_change: move |_| {},
            }
        }
    }
    fn unnamed() -> Element {
        rsx! {
            Checkbox { checked: false, on_change: move |_| {} }
        }
    }
    let set = attributes(named);
    assert_eq!(set.get("aria-label"), Some(&text("owner read permission")));
    assert_eq!(set.get("id"), Some(&text("import-sql-panel-merge")));
    let set = attributes(unnamed);
    assert!(
        absent(set.get("aria-label")),
        "aria-label is {:?}",
        set.get("aria-label")
    );
    assert!(absent(set.get("id")), "id is {:?}", set.get("id"));
}

/// Where the test component leaves the signal that checks its box.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Signal<bool>>>>);

/// Once the box is mounted, a change of `checked` reaches the page: the owner
/// sets it from outside the box, as chmod's presets and octal box do.
#[test]
fn a_mounted_box_follows_its_checked_prop() {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let checked = use_signal(|| false);
        use_context::<Kept>().0.set(Some(checked));
        rsx! {
            Checkbox { checked: checked(), on_change: move |_| {} }
        }
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let mut checked = kept.0.get().unwrap();
    vdom.in_runtime(|| checked.set(true));
    let set = attributes_of(vdom.render_immediate_to_vec().edits);
    assert_eq!(set.get("checked"), Some(&AttributeValue::Bool(true)));
}

/// What the owner was called with, in order.
type Log = Rc<RefCell<Vec<bool>>>;

#[test]
fn a_change_calls_the_owner_with_the_state_the_input_now_has() {
    let log = Log::default();
    let mut vdom = VirtualDom::new(|| {
        let log = use_context::<Log>();
        rsx! {
            Checkbox {
                checked: false,
                on_change: move |on| log.borrow_mut().push(on),
            }
        }
    })
    .with_root_context(log.clone());
    let id = events::listeners(&mut vdom, "change")
        .pop()
        .expect("the input listens for change");
    events::send(&vdom, id, "true");
    events::send(&vdom, id, "false");
    assert_eq!(*log.borrow(), [true, false]);
}
