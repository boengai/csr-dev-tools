use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::{attributes, attributes_of, text};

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

/// The variant is the look: the default is `main`'s, and the subtle one is
/// shorter, in body type, and not bold when pressed.
#[test]
fn the_subtle_variant_is_shorter_and_in_body_type() {
    fn default() -> Element {
        rsx! {
            ToggleButton { pressed: true, on_click: move |()| {}, "Dedupe" }
        }
    }
    fn subtle() -> Element {
        rsx! {
            ToggleButton {
                pressed: true,
                variant: ToggleVariant::Subtle,
                on_click: move |()| {},
                "Dedupe"
            }
        }
    }
    let class = |app: fn() -> Element| match attributes(app).get("class") {
        Some(AttributeValue::Text(class)) => class.clone(),
        other => panic!("no class: {other:?}"),
    };
    let (default, subtle) = (class(default), class(subtle));
    assert!(default.contains("font-mono") && default.contains("leading-7"));
    assert!(!default.contains("py-1"));
    assert!(subtle.contains("py-1") && subtle.contains("text-body-xs"));
    assert!(!subtle.contains("font-mono") && !subtle.contains("font-bold"));
    for class in [default, subtle] {
        assert!(class.contains("rounded border"), "{class}");
        assert!(class.contains(" px-3 "), "{class}");
        assert!(!class.contains("min-w-8"), "{class}");
    }
}

/// The compact size is narrower, with a floor of a square, in either variant,
/// and keeps the variant's own type.
#[test]
fn the_compact_size_is_narrow_and_keeps_its_variant() {
    fn compact() -> Element {
        rsx! {
            ToggleButton {
                pressed: true,
                size: ToggleSize::Compact,
                on_click: move |()| {},
                "g"
            }
        }
    }
    let Some(AttributeValue::Text(class)) = attributes(compact).get("class").cloned() else {
        panic!("no class");
    };
    assert!(class.contains("min-w-8 px-2"), "{class}");
    assert!(!class.contains("px-3"), "{class}");
    assert!(class.contains("font-mono"), "{class}");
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

/// Where the test component leaves the signal that presses its button.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Signal<bool>>>>);

/// Once the button is mounted, a change of `pressed` reaches the page: it was
/// built unpressed, and `aria-pressed` and `data-state` follow the prop.
#[test]
fn a_mounted_button_follows_its_pressed_prop() {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let pressed = use_signal(|| false);
        use_context::<Kept>().0.set(Some(pressed));
        rsx! {
            ToggleButton { pressed: pressed(), on_click: move |()| {}, "MD5" }
        }
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let mut pressed = kept.0.get().unwrap();
    vdom.in_runtime(|| pressed.set(true));
    let set = attributes_of(vdom.render_immediate_to_vec().edits);
    assert_eq!(set.get("aria-pressed"), Some(&text("true")));
    assert_eq!(set.get("data-state"), Some(&text("active")));
}
