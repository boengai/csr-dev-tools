//! What `main`'s `LoremIpsumGenerator.tsx`, `lorem-ipsum.spec.ts` and the
//! journeys do with the options. The text is `logic-lorem-ipsum`'s, held to
//! `main`'s there; what is held here is what the Tool does with the options.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

use super::options::{key_of, number, unit_of};
use super::*;
use logic_lorem_ipsum::Unit;

fn lorem(count: f64, unit: Unit, opener: bool) -> Lorem {
    Lorem {
        count,
        opener,
        unit,
    }
}

/// `initial`, saved in the order `main` saves it.
#[test]
fn it_starts_on_three_paragraphs_with_the_opener() {
    let start = Lorem::default();
    assert_eq!(start, lorem(3.0, Unit::Paragraphs, true));
    assert_eq!(
        serde_json::to_string(&start).unwrap(),
        r#"{"count":3.0,"startWithLorem":true,"unit":"paragraphs"}"#
    );
}

/// The persistence golden: `{"count":3,"startWithLorem":false,"unit":"words"}`.
#[test]
fn what_main_saved_is_read_back() {
    let saved: Lorem =
        serde_json::from_str(r#"{"count":3,"startWithLorem":false,"unit":"words"}"#).unwrap();
    assert_eq!(saved, lorem(3.0, Unit::Words, false));
}

/// The layout fixture: a unit that is none of the three does not decode, so the
/// read takes the default (ADR-0032 decision 4) and nothing is rejected.
#[test]
fn a_unit_that_is_none_of_the_three_is_not_an_option() {
    let saved = r#"{"count":3,"startWithLorem":true,"unit":"chapters"}"#;
    assert!(serde_json::from_str::<Lorem>(saved).is_err());
    let text = r#"{"count":"many","startWithLorem":true,"unit":"words"}"#;
    assert!(serde_json::from_str::<Lorem>(text).is_err());
}

/// The journey: text on load, the opener first, no Generate button.
#[test]
fn it_generates_text_on_load() {
    let text = generate(&Lorem::default()).unwrap();
    assert!(text.starts_with("Lorem ipsum dolor sit amet"), "{text}");
    assert_eq!(text.split("\n\n").count(), 3);
}

#[test]
fn it_makes_what_the_options_say() {
    let words = generate(&lorem(10.0, Unit::Words, false)).unwrap();
    assert_eq!(words.split(' ').count(), 10);
    assert!(!words.starts_with("Lorem ipsum"));
    let sentences = generate(&lorem(2.0, Unit::Sentences, true)).unwrap();
    assert_eq!(sentences.matches('.').count(), 3);
    let opened = generate(&lorem(5.0, Unit::Words, true)).unwrap();
    assert_eq!(opened, "Lorem ipsum dolor sit amet,");
}

/// The same options always give the same text, which is why it runs live.
#[test]
fn the_same_options_give_the_same_text() {
    let options = Lorem::default();
    assert_eq!(generate(&options), generate(&options));
}

/// `Math.min(50, Math.max(1, Math.floor(count)))`: a count out of range is
/// held to it, not rejected. A cleared number box is 0.
#[test]
fn a_count_out_of_range_is_held_to_it() {
    let words = |count| generate(&lorem(count, Unit::Words, false)).unwrap();
    assert_eq!(words(0.0).split(' ').count(), 1);
    assert_eq!(words(-4.0).split(' ').count(), 1);
    assert_eq!(words(2.9).split(' ').count(), 2);
    assert_eq!(words(50.0).split(' ').count(), 50);
    assert_eq!(words(51.0).split(' ').count(), 50);
    assert_eq!(words(1e300).split(' ').count(), 50);
    let paragraphs = generate(&lorem(999.0, Unit::Paragraphs, false)).unwrap();
    assert_eq!(paragraphs.split("\n\n").count(), 50);
}

/// Only a count that is not a number is an error, and it goes to the status
/// slot.
#[test]
fn a_count_that_is_not_a_number_is_an_error_for_the_status_slot() {
    for count in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            generate(&lorem(count, Unit::Words, false)),
            Err("Count must be a number".to_owned())
        );
    }
}

/// `parseNumber`: `Number(text)`, and NaN changes nothing. A cleared box is 0.
#[test]
fn the_number_box_text_is_a_number_or_changes_nothing() {
    let reads = |text: &str| {
        let mut options = lorem(7.0, Unit::Words, true);
        options.type_count(text);
        options.count
    };
    assert_eq!(reads("12"), 12.0);
    assert_eq!(reads(" 5 "), 5.0);
    assert_eq!(reads("-3"), -3.0);
    assert_eq!(reads("2.5"), 2.5);
    assert_eq!(reads(""), 0.0);
    assert_eq!(reads("  "), 0.0);
    for not_a_number in ["-", "abc", "inf", "NaN", "1e999"] {
        assert_eq!(reads(not_a_number), 7.0, "{not_a_number:?}");
    }
    assert_eq!(number("4"), Some(4.0));
}

#[test]
fn the_select_values_are_the_saved_units() {
    for unit in [Unit::Paragraphs, Unit::Sentences, Unit::Words] {
        assert_eq!(unit_of(key_of(unit)), Some(unit));
        assert_eq!(
            serde_json::to_string(&unit).unwrap(),
            format!("\"{}\"", key_of(unit))
        );
    }
    assert_eq!(unit_of("chapters"), None);
    assert_eq!(unit_of(""), None);
}

/// What the options drew: each attribute set, as `(name, text)` in order.
fn drawn(options: Lorem) -> Vec<(String, String)> {
    let mut dom = VirtualDom::new_with_props(
        |options: Lorem| {
            let set = use_callback(|_: ui::shells::generator::Edit<Lorem>| {});
            options::draw(&options, set)
        },
        options,
    );
    let set_by = |edit| match edit {
        Mutation::SetAttribute {
            name,
            value: AttributeValue::Text(text),
            ..
        } => Some((name.to_owned(), text)),
        Mutation::SetAttribute {
            name,
            value: AttributeValue::Bool(on),
            ..
        } => Some((name.to_owned(), on.to_string())),
        _ => None,
    };
    dom.rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(set_by)
        .collect()
}

fn attribute<'a>(drawn: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    let set = drawn.iter().filter(|(attribute, _)| attribute == name);
    set.map(|(_, value)| value.as_str()).collect()
}

/// The persistence journey reads the checkbox from what was saved; the slider
/// runs 1 to 50.
#[test]
fn the_options_have_the_ranges_and_values_the_journeys_read() {
    let start = drawn(Lorem::default());
    assert_eq!(attribute(&start, "min"), ["1", "1"]);
    assert_eq!(attribute(&start, "max"), ["50", "50"]);
    assert_eq!(attribute(&start, "value"), ["3", "3"]);
    assert_eq!(attribute(&start, "checked"), ["true"]);
    let saved = drawn(lorem(12.0, Unit::Words, false));
    assert_eq!(attribute(&saved, "value"), ["12", "12"]);
    assert_eq!(attribute(&saved, "checked"), ["false"]);
}
