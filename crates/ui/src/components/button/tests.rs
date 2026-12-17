use dioxus::core::AttributeValue;

use super::*;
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

/// Inside the button, so no parent that hides or scrolls its overflow can cut
/// them off, in the text's colour. `Text` has no padding, so its rings go
/// outside, clear of its glyphs. `Secondary`'s black text is lost against the
/// page, so its rings are white.
#[test]
fn keyboard_focus_draws_rings_on_every_variant_and_size() {
    use ButtonVariant::{Default, Error, Info, Primary, Secondary, Success, Text, Warning};
    let variants = [
        Default, Error, Info, Primary, Secondary, Success, Text, Warning,
    ];
    for variant in variants {
        for size in [ButtonSize::Default, ButtonSize::Large, ButtonSize::Small] {
            let drawn = classes(variant, size);
            let has = |wanted: &str| drawn.split_whitespace().any(|class| class == wanted);
            let at = format!("{variant:?} {size:?}");
            assert!(has("focus-visible:ring-2"), "{at}");
            assert_eq!(has("focus-visible:ring-inset"), variant != Text, "{at}");
            assert_eq!(
                has("focus-visible:ring-white"),
                variant == Secondary,
                "{at}"
            );
        }
    }
}
