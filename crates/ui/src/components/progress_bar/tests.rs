use super::*;
use crate::test_support::{attributes_of, text};

/// What a bar of this `value` sets on its elements.
fn bar(value: f64) -> std::collections::HashMap<&'static str, dioxus::core::AttributeValue> {
    fn app(value: f64) -> Element {
        rsx! {
            ProgressBar { value }
        }
    }
    attributes_of(
        VirtualDom::new_with_props(app, value)
            .rebuild_to_vec()
            .edits,
    )
}

#[test]
fn the_bar_is_filled_to_its_percent() {
    let set = bar(40.0);
    assert_eq!(set.get("width"), Some(&text("40%")));
    assert_eq!(set.get("aria-valuenow"), Some(&text("40")));
}

#[test]
fn a_value_out_of_range_is_held_to_it() {
    assert_eq!(bar(-5.0).get("width"), Some(&text("0%")));
    assert_eq!(bar(250.0).get("width"), Some(&text("100%")));
    assert_eq!(bar(f64::NAN).get("width"), Some(&text("0%")));
}
