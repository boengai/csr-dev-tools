use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::{attributes, text};

fn class(app: fn() -> Element) -> String {
    match attributes(app).get("class") {
        Some(AttributeValue::Text(class)) => class.clone(),
        other => panic!("no class: {other:?}"),
    }
}

#[test]
fn it_is_a_colour_input_named_by_its_aria_label_and_holding_its_value() {
    fn app() -> Element {
        rsx! {
            ColorInput {
                aria_label: "Color picker",
                value: "#3b82f6",
                on_input: move |_| {},
            }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("aria-label"), Some(&text("Color picker")));
    assert_eq!(set.get("value"), Some(&text("#3b82f6")));
}

#[test]
fn it_takes_an_id_for_a_label_to_name_it_by() {
    fn named() -> Element {
        rsx! {
            ColorInput {
                aria_label: "Background Color",
                id: "bg-color",
                value: "#000000",
                on_input: move |_| {},
            }
        }
    }
    fn anonymous() -> Element {
        rsx! {
            ColorInput { aria_label: "Fill", value: "#000000", on_input: move |_| {} }
        }
    }
    assert_eq!(attributes(named).get("id"), Some(&text("bg-color")));
    assert!(matches!(
        attributes(anonymous).get("id"),
        None | Some(AttributeValue::None)
    ));
}

#[test]
fn it_is_a_swatch_unless_it_says_otherwise() {
    fn app() -> Element {
        rsx! {
            ColorInput { aria_label: "Fill", value: "#000000", on_input: move |_| {} }
        }
    }
    let class = class(app);
    assert!(class.contains("h-8") && class.contains("w-12"));
    assert!(!class.contains("w-full"));
}

#[test]
fn the_full_size_is_a_bar_as_wide_as_its_container() {
    fn app() -> Element {
        rsx! {
            ColorInput {
                aria_label: "Color picker",
                size: ColorInputSize::Full,
                value: "#000000",
                on_input: move |_| {},
            }
        }
    }
    let class = class(app);
    assert!(class.contains("h-10") && class.contains("w-full"));
    assert!(!class.contains("w-12"));
}

#[test]
fn it_is_disabled_and_dimmed_only_when_asked() {
    fn off() -> Element {
        rsx! {
            ColorInput {
                aria_label: "Fill",
                disabled: true,
                value: "#000000",
                on_input: move |_| {},
            }
        }
    }
    fn on() -> Element {
        rsx! {
            ColorInput { aria_label: "Fill", value: "#000000", on_input: move |_| {} }
        }
    }
    assert_eq!(
        attributes(off).get("disabled"),
        Some(&AttributeValue::Bool(true))
    );
    assert_eq!(
        attributes(on).get("disabled"),
        Some(&AttributeValue::Bool(false))
    );
    for size in [ColorInputSize::Swatch, ColorInputSize::Full] {
        let class = size.class();
        assert!(class.contains("disabled:opacity-40"));
        assert!(class.contains("disabled:cursor-not-allowed"));
    }
}
