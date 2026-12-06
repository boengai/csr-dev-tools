use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Mutation};

use super::*;
use crate::primitives::checkbox::tests::events;
use crate::test_support::templates::templates;
use crate::test_support::{attributes, text, texts};

fn absent(value: Option<&AttributeValue>) -> bool {
    matches!(value, None | Some(AttributeValue::None))
}

fn colours() -> Vec<RadioOption> {
    vec![
        RadioOption::new("red", "Red"),
        RadioOption::new("green", "Green"),
        RadioOption::new("blue", "Blue"),
    ]
}

/// What a render sets on each radio, in the order it sets it: the inputs' own
/// `attribute`, without the group's.
fn each(edits: Vec<Mutation>, attribute: &str) -> Vec<AttributeValue> {
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute { name, value, .. } if name == attribute => Some(value),
            _ => None,
        })
        .collect()
}

fn rendered(app: fn() -> Element) -> Vec<Mutation> {
    VirtualDom::new(app).rebuild_to_vec().edits
}

#[test]
fn the_picked_option_is_checked_and_the_others_are_not() {
    fn group() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "green", on_change: move |_| {} }
        }
    }
    let checked = each(rendered(group), "checked");
    assert_eq!(
        checked,
        [
            AttributeValue::Bool(false),
            AttributeValue::Bool(true),
            AttributeValue::Bool(false)
        ]
    );
}

#[test]
fn a_value_that_is_no_options_leaves_every_radio_unpicked() {
    fn group() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "", on_change: move |_| {} }
        }
    }
    assert_eq!(
        each(rendered(group), "checked"),
        [
            AttributeValue::Bool(false),
            AttributeValue::Bool(false),
            AttributeValue::Bool(false)
        ]
    );
}

#[test]
fn the_group_is_a_radiogroup_named_by_what_it_is_given_and_left_bare_otherwise() {
    fn named() -> Element {
        rsx! {
            RadioGroup {
                options: colours(),
                value: "red",
                aria_label: "Background",
                aria_labelledby: "bg-label",
                id: "bg",
                on_change: move |_| {},
            }
        }
    }
    fn bare() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "red", on_change: move |_| {} }
        }
    }
    let set = attributes(named);
    assert_eq!(set.get("aria-label"), Some(&text("Background")));
    assert_eq!(set.get("aria-labelledby"), Some(&text("bg-label")));
    assert_eq!(set.get("id"), Some(&text("bg")));
    let set = attributes(bare);
    for name in ["aria-label", "aria-labelledby", "id"] {
        assert!(absent(set.get(name)), "{name} is {:?}", set.get(name));
    }
}

#[test]
fn the_labels_are_the_options_text_in_order() {
    fn group() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "red", on_change: move |_| {} }
        }
    }
    let labels = texts(group);
    assert_eq!(labels, ["Red", "Green", "Blue"]);
}

/// The role and the key handling are the browser's, from the element: an
/// input of any other type, or a group without its role, would lose them.
#[test]
fn the_options_are_native_radios_in_a_radiogroup() {
    fn group() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "red", on_change: move |_| {} }
        }
    }
    let found = templates(group);
    assert!(
        found.attributes.contains(&("type", "radio")),
        "{:?}",
        found.attributes
    );
    assert!(
        found.attributes.contains(&("role", "radiogroup")),
        "{:?}",
        found.attributes
    );
    assert!(!found.attributes.contains(&("type", "checkbox")));
    assert_eq!(found.tags.iter().filter(|tag| **tag == "input").count(), 3);
}

#[test]
fn each_radio_has_its_options_value() {
    fn group() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "red", on_change: move |_| {} }
        }
    }
    let values = each(rendered(group), "value");
    assert_eq!(values, [text("red"), text("green"), text("blue")]);
}

/// Native radios group by name across the page: one group's radios share a
/// name, and no other group's has it.
#[test]
fn a_groups_radios_share_one_name_and_another_group_has_another() {
    fn page() -> Element {
        rsx! {
            RadioGroup { options: colours(), value: "red", on_change: move |_| {} }
            RadioGroup { options: colours(), value: "red", on_change: move |_| {} }
        }
    }
    let names = each(rendered(page), "name");
    assert_eq!(names.len(), 6);
    let distinct: std::collections::BTreeSet<String> =
        names.iter().map(|name| format!("{name:?}")).collect();
    assert_eq!(distinct.len(), 2, "the names are {names:?}");
    assert!(names[..3].iter().all(|name| *name == names[0]));
    assert!(names[3..].iter().all(|name| *name == names[3]));
}

/// Once the group is mounted, a change of `value` reaches the page: the owner
/// sets it from outside the group.
#[test]
fn a_mounted_group_follows_its_value_prop() {
    #[derive(Clone, Default)]
    struct Kept(Rc<std::cell::Cell<Option<Signal<String>>>>);
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let value = use_signal(|| "red".to_owned());
        use_context::<Kept>().0.set(Some(value));
        rsx! {
            RadioGroup { options: colours(), value: value(), on_change: move |_| {} }
        }
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let mut value = kept.0.get().unwrap();
    vdom.in_runtime(|| value.set("green".to_owned()));
    let checked = each(vdom.render_immediate_to_vec().edits, "checked");
    // Only the two that changed are written: red is off and green is on.
    assert!(checked.contains(&AttributeValue::Bool(true)));
    assert!(checked.contains(&AttributeValue::Bool(false)));
    assert_eq!(checked.len(), 2);
}

#[test]
fn a_change_calls_the_owner_with_the_value_of_the_radio_that_changed() {
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let mut vdom = VirtualDom::new(|| {
        let log = use_context::<Rc<RefCell<Vec<String>>>>();
        rsx! {
            RadioGroup {
                options: colours(),
                value: "red",
                on_change: move |value| log.borrow_mut().push(value),
            }
        }
    })
    .with_root_context(log.clone());
    let ids = events::listeners(&mut vdom, "change");
    assert_eq!(ids.len(), 3);
    // The listeners are in document order: red, green, blue.
    events::send(&vdom, ids[1], "true");
    events::send(&vdom, ids[2], "true");
    assert_eq!(*log.borrow(), ["green", "blue"]);
}
