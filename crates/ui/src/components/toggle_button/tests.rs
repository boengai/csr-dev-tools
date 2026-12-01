use std::collections::HashMap;

use dioxus::core::{AttributeValue, Mutation};

use super::*;

/// The attributes set on the one button `app` renders. Ones that never vary,
/// such as its `type`, live in the template and are not listed here.
fn attributes(app: fn() -> Element) -> HashMap<&'static str, AttributeValue> {
    VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute { name, value, .. } => Some((name, value)),
            _ => None,
        })
        .collect()
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

#[test]
fn a_pressed_one_says_so_to_assistive_tech_and_to_its_style() {
    fn app() -> Element {
        rsx! {
            ToggleButton { pressed: true, on_click: move |()| {}, "SHA-256" }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("aria-pressed"), Some(&text("true")));
    assert_eq!(set.get("data-state"), Some(&text("active")));
}

#[test]
fn one_that_is_not_pressed_says_so_too() {
    fn app() -> Element {
        rsx! {
            ToggleButton { pressed: false, on_click: move |()| {}, "MD5" }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("aria-pressed"), Some(&text("false")));
    assert_eq!(set.get("data-state"), Some(&text("inactive")));
}

#[test]
fn its_name_reaches_the_button_and_is_left_off_when_not_given() {
    fn named() -> Element {
        rsx! {
            ToggleButton {
                pressed: false,
                aria_label: "Select MD5 algorithm",
                on_click: move |()| {},
                "MD5"
            }
        }
    }
    fn unnamed() -> Element {
        rsx! {
            ToggleButton { pressed: false, on_click: move |()| {}, "MD5" }
        }
    }
    assert_eq!(
        attributes(named).get("aria-label"),
        Some(&text("Select MD5 algorithm"))
    );
    assert!(matches!(
        attributes(unnamed).get("aria-label"),
        None | Some(AttributeValue::None)
    ));
}
