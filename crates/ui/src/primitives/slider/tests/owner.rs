//! What the slider gives its owner, from events sent to the rendered slider.

use dioxus::core::{AttributeValue, Mutation};

use super::events::{Listeners, Log, send};
use super::*;

fn reports() -> Element {
    let log = use_context::<Log>();
    rsx! {
        Slider {
            label: "Length",
            min: 8.0,
            max: 128.0,
            value: "999",
            on_change: move |text: String| log.borrow_mut().push(text),
        }
    }
}

/// Renders a slider whose owner holds "999", and sends `payload` as `name` to
/// the `nth` element that listens for it. Returns what the owner was called with.
fn heard(name: &str, nth: usize, payload: Option<&str>) -> Vec<String> {
    let log = Log::default();
    let mut dom = VirtualDom::new(reports).with_root_context(log.clone());
    let ids = Listeners::of(&mut dom).named(name);
    send(&dom, name, ids[nth], payload);
    log.take()
}

#[test]
fn the_range_gives_the_owner_the_text_the_browser_sends() {
    assert_eq!(heard("input", 0, Some("17")), ["17"]);
    assert_eq!(heard("input", 0, Some("0.5")), ["0.5"]);
}

#[test]
fn the_number_box_gives_the_owner_what_was_typed_by_the_rule() {
    assert_eq!(heard("input", 1, Some("2.9")), ["2"]);
    assert_eq!(heard("input", 1, Some("")), [""]);
    assert_eq!(heard("input", 1, Some("abc")), Vec::<String>::new());
}

#[test]
fn the_number_box_losing_focus_gives_the_owner_the_held_value() {
    assert_eq!(heard("blur", 0, None), ["128"]);
}

#[test]
fn a_step_that_is_not_above_zero_reaches_the_range_as_the_default() {
    fn flat() -> Element {
        rsx! {
            Slider {
                label: "Length",
                min: 0.0,
                max: 0.8,
                step: 0.0,
                value: "0.75",
                on_change: move |_| {},
            }
        }
    }
    let sets = attributes(flat);
    let range = sets
        .iter()
        .find(|set| set.contains_key("aria-labelledby"))
        .expect("the range has a label");
    assert_eq!(range.get("step"), Some(&text("1")));
    assert_eq!(range.get("value"), Some(&text("0")));
}

/// Whether the page is told to write the owner's text into the number box
/// again. A value that has not changed is not written, so the browser would
/// go on showing what was typed.
fn rewritten_after(typed: Option<&str>) -> bool {
    let log = Log::default();
    let mut dom = VirtualDom::new(reports).with_root_context(log);
    let listening = Listeners::of(&mut dom);
    let inputs = listening.named("input");
    let blurs = listening.named("blur");
    if let Some(text) = typed {
        send(&dom, "input", inputs[1], Some(text));
    }
    send(&dom, "blur", blurs[0], None);
    dom.process_events();
    dom.render_immediate_to_vec().edits.iter().any(|edit| {
        matches!(edit, Mutation::SetAttribute { name: "value", value: AttributeValue::Text(text), .. } if text == "999")
    })
}

#[test]
fn the_number_box_is_written_again_when_it_loses_focus_showing_what_the_owner_does_not_hold() {
    // The owner holds "999" and ignores what it is told.
    assert!(rewritten_after(Some("50.7")));
}

#[test]
fn the_number_box_is_left_alone_when_it_shows_what_the_owner_holds() {
    assert!(!rewritten_after(Some("999")));
    assert!(!rewritten_after(None));
}
