use std::collections::HashMap;

use dioxus::core::{AttributeValue, Mutation};

use super::*;

#[test]
fn text_that_is_not_a_number_shows_the_minimum() {
    assert_eq!(held("", 8.0, 128.0), 8.0);
    assert_eq!(held("-", 8.0, 128.0), 8.0);
    assert_eq!(held("abc", 8.0, 128.0), 8.0);
    assert_eq!(held("inf", 8.0, 128.0), 8.0);
    assert_eq!(held("NaN", 8.0, 128.0), 8.0);
}

#[test]
fn a_number_outside_the_range_is_held_at_the_nearer_end() {
    assert_eq!(held("999", 8.0, 128.0), 128.0);
    assert_eq!(held("2", 8.0, 128.0), 8.0);
    assert_eq!(held("-5", 8.0, 128.0), 8.0);
    assert_eq!(held("0", 8.0, 128.0), 8.0);
}

#[test]
fn a_number_inside_the_range_is_kept_with_its_fraction() {
    assert_eq!(held("16", 8.0, 128.0), 16.0);
    assert_eq!(held("8", 8.0, 128.0), 8.0);
    assert_eq!(held("128", 8.0, 128.0), 128.0);
    assert_eq!(held("0.25", 0.0, 1.0), 0.25);
}

/// Whether `a` is `b` but for the noise of binary arithmetic.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn the_thumb_is_at_the_nearest_step_from_the_minimum() {
    assert_eq!(snapped(17.0, 8.0, 128.0, 5.0), 18.0);
    assert_eq!(snapped(16.0, 8.0, 128.0, 5.0), 18.0);
    assert_eq!(snapped(15.0, 8.0, 128.0, 5.0), 13.0);
    assert_eq!(snapped(13.0, 8.0, 128.0, 5.0), 13.0);
    assert_eq!(snapped(8.0, 8.0, 128.0, 1.0), 8.0);
}

#[test]
fn the_thumb_stops_at_the_last_step_below_the_maximum() {
    assert_eq!(snapped(10.0, 0.0, 10.0, 3.0), 9.0);
    assert_eq!(snapped(128.0, 8.0, 128.0, 7.0), 127.0);
    assert_eq!(snapped(11.0, 1.0, 11.0, 4.0), 9.0);
}

#[test]
fn a_fractional_step_counts_as_the_browser_does() {
    assert!(near(snapped(0.3, 0.0, 1.0, 0.1), 0.3));
    assert!(near(snapped(0.26, 0.0, 1.0, 0.1), 0.3));
    // Halfway between two steps goes up, and a maximum on a step is reached.
    assert!(near(snapped(0.15, 0.0, 1.0, 0.1), 0.2));
    assert!(near(snapped(3.0, 0.1, 3.0, 0.1), 3.0));
    assert!(near(snapped(4e-10, 0.0, 1.0, 1e-10), 4e-10));
}

#[test]
fn a_step_that_is_not_above_zero_is_the_default() {
    assert_eq!(usable(0.1), 0.1);
    assert_eq!(usable(0.0), 1.0);
    assert_eq!(usable(-1.0), 1.0);
    assert_eq!(usable(f64::NAN), 1.0);
    assert_eq!(usable(f64::INFINITY), 1.0);
}

#[test]
fn an_empty_box_and_a_lone_minus_pass_as_typed() {
    assert_eq!(typed(""), Some(String::new()));
    assert_eq!(typed("-"), Some("-".to_owned()));
}

#[test]
fn a_typed_number_loses_its_fraction_downwards() {
    assert_eq!(typed("50"), Some("50".to_owned()));
    assert_eq!(typed("2.9"), Some("2".to_owned()));
    assert_eq!(typed("-0.5"), Some("-1".to_owned()));
    assert_eq!(typed("1e3"), Some("1000".to_owned()));
}

#[test]
fn a_negative_zero_prints_as_a_zero() {
    assert_eq!(typed("-0"), Some("0".to_owned()));
}

#[test]
fn text_that_is_not_a_number_passes_nothing() {
    assert_eq!(typed("abc"), None);
    assert_eq!(typed("--"), None);
    assert_eq!(typed("inf"), None);
    assert_eq!(typed("NaN"), None);
}

#[test]
fn the_fill_is_the_share_of_the_range_below_the_value() {
    assert_eq!(fill_percent(8.0, 8.0, 128.0), 0.0);
    assert_eq!(fill_percent(68.0, 8.0, 128.0), 50.0);
    assert_eq!(fill_percent(128.0, 8.0, 128.0), 100.0);
}

#[test]
fn an_empty_range_has_no_fill() {
    assert_eq!(fill_percent(5.0, 5.0, 5.0), 0.0);
    assert_eq!(fill_percent(5.0, 9.0, 5.0), 0.0);
}

/// The attributes the page sets on the elements `app` renders, which differ by
/// element: the ones that never vary, such as `type`, are in the template.
fn attributes(app: fn() -> Element) -> Vec<HashMap<&'static str, AttributeValue>> {
    let mut by_element: Vec<(usize, HashMap<&'static str, AttributeValue>)> = Vec::new();
    for edit in VirtualDom::new(app).rebuild_to_vec().edits {
        if let Mutation::SetAttribute {
            name, value, id, ..
        } = edit
        {
            let at = id.0;
            match by_element.iter_mut().find(|(element, _)| *element == at) {
                Some((_, set)) => {
                    set.insert(name, value);
                }
                None => by_element.push((at, HashMap::from([(name, value)]))),
            }
        }
    }
    by_element.into_iter().map(|(_, set)| set).collect()
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

fn length() -> Element {
    rsx! {
        Slider {
            label: "Length",
            min: 8.0,
            max: 128.0,
            value: "999",
            on_change: move |_| {},
        }
    }
}

#[test]
fn the_label_names_the_number_box_and_the_range_points_at_the_label() {
    let sets = attributes(length);
    let label = sets
        .iter()
        .find(|set| set.contains_key("for"))
        .expect("the label has a `for`");
    let target = label["for"].clone();
    let own_id = label["id"].clone();
    assert!(
        sets.iter()
            .any(|set| set.get("id") == Some(&target) && set.get("value") == Some(&text("999"))),
        "the label's `for` is the number box's id: {sets:?}"
    );
    assert!(
        sets.iter()
            .any(|set| set.get("aria-labelledby") == Some(&own_id) && set.get("step").is_some()),
        "the range is labelled by the label's own id: {sets:?}"
    );
}

#[test]
fn the_range_shows_the_held_value_and_the_number_box_the_owners_text() {
    let sets = attributes(length);
    let range = sets
        .iter()
        .find(|set| set.contains_key("aria-labelledby"))
        .expect("the range has a label");
    assert_eq!(range.get("value"), Some(&text("128")));
    assert_eq!(range.get("min"), Some(&text("8")));
    assert_eq!(range.get("max"), Some(&text("128")));
    assert_eq!(range.get("step"), Some(&text("1")));
    let number = sets
        .iter()
        .find(|set| set.contains_key("value") && !set.contains_key("aria-labelledby"))
        .expect("the number box has a value");
    assert_eq!(number.get("value"), Some(&text("999")));
}

#[test]
fn two_sliders_have_ids_that_differ() {
    fn two() -> Element {
        rsx! {
            Slider {
                label: "Length",
                min: 8.0,
                max: 128.0,
                value: "16",
                on_change: move |_| {},
            }
            Slider {
                label: "Count",
                min: 1.0,
                max: 20.0,
                value: "1",
                on_change: move |_| {},
            }
        }
    }
    let ids: Vec<_> = attributes(two)
        .into_iter()
        .filter_map(|mut set| set.remove("aria-labelledby"))
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}

mod events;

use events::{Listeners, Log, send};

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
