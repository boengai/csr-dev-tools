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
