use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::click::{click, click_listeners, with_clicks};
use crate::test_support::templates::templates;
use crate::test_support::{attributes, texts};

/// Every attribute a render sets, in order: a badge and its button both set an
/// `aria-label`, which a map keeps one of.
fn all_attributes(app: fn() -> Element) -> Vec<(&'static str, AttributeValue)> {
    VirtualDom::new(app)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            dioxus::core::Mutation::SetAttribute { name, value, .. } => Some((name, value)),
            _ => None,
        })
        .collect()
}

fn text_value(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

fn entry(id: &str, kind: &str) -> Entry {
    Entry {
        badge: Badge {
            glyph: "T",
            label: format!("{kind} type"),
            tone: BadgeTone::Blue,
        },
        id: id.to_owned(),
        label: format!("{id} - {kind} type"),
        name: id.to_owned(),
    }
}

fn browser(
    entries: Vec<Entry>,
    selected: Option<&str>,
    picked: Rc<RefCell<Vec<String>>>,
) -> VirtualDom {
    #[derive(Clone)]
    struct Props(Vec<Entry>, Option<String>);
    VirtualDom::new(|| {
        let Props(entries, selected) = use_context::<Props>();
        let picked = use_context::<Rc<RefCell<Vec<String>>>>();
        rsx! {
            SchemaBrowser {
                filter: rsx! {
                    span { "filter" }
                },
                entries,
                selected,
                empty: "No types match filter",
                on_select: move |id| picked.borrow_mut().push(id),
                detail: rsx! {
                    span { "detail" }
                },
            }
        }
    })
    .with_root_context(Props(entries, selected.map(str::to_owned)))
    .with_root_context(picked)
}

fn class_of(set: &std::collections::HashMap<&'static str, AttributeValue>) -> String {
    match set.get("class") {
        Some(AttributeValue::Text(class)) => class.clone(),
        other => panic!("no class: {other:?}"),
    }
}

/// An entry's button is named as the Tool words it, and the selected one says
/// so to assistive technology and to its style.
#[test]
fn the_selected_entry_says_so() {
    fn selected() -> Element {
        rsx! {
            Item {
                entry: entry("User", "Object"),
                active: true,
                on_select: move |_| {},
            }
        }
    }
    fn other() -> Element {
        rsx! {
            Item {
                entry: entry("Post", "Object"),
                active: false,
                on_select: move |_| {},
            }
        }
    }
    let set = all_attributes(selected);
    assert!(
        set.contains(&("aria-label", text_value("User - Object type"))),
        "{set:?}"
    );
    assert!(
        set.contains(&("aria-label", text_value("Object type"))),
        "the badge: {set:?}"
    );
    assert!(
        set.contains(&("aria-current", text_value("true"))),
        "{set:?}"
    );
    assert!(
        set.contains(&("data-state", text_value("active"))),
        "{set:?}"
    );
    let set = all_attributes(other);
    assert!(
        set.iter()
            .all(|(name, value)| *name != "aria-current" || *value == AttributeValue::None),
        "{set:?}"
    );
    assert!(
        set.contains(&("data-state", text_value("inactive"))),
        "{set:?}"
    );
}

/// A click on an entry hands its id to the Tool.
#[test]
fn clicking_an_entry_selects_it() {
    let picked = Rc::default();
    let mut dom = browser(
        vec![entry("User", "Object"), entry("Post", "Object")],
        None,
        Rc::clone(&picked),
    );
    let listeners = click_listeners(&mut dom);
    assert_eq!(listeners.len(), 2);
    with_clicks(|| click(&mut dom, listeners[1]));
    assert_eq!(*picked.borrow(), ["Post"]);
}

/// With no entry left the list says so, and with some it does not.
#[test]
fn an_empty_list_says_why() {
    fn none() -> Element {
        rsx! {
            SchemaBrowser {
                filter: rsx! {},
                entries: vec![],
                selected: None,
                empty: "No types match filter",
                on_select: move |_| {},
                detail: rsx! {},
            }
        }
    }
    fn some() -> Element {
        rsx! {
            SchemaBrowser {
                filter: rsx! {},
                entries: vec![entry("User", "Object")],
                selected: None,
                empty: "No types match filter",
                on_select: move |_| {},
                detail: rsx! {},
            }
        }
    }
    assert!(texts(none).contains(&"No types match filter".to_owned()));
    assert!(!texts(some).contains(&"No types match filter".to_owned()));
}

/// The filter, the entries and the detail are all drawn, and the detail is
/// announced as it changes.
#[test]
fn the_filter_the_list_and_the_detail_are_drawn() {
    fn app() -> Element {
        rsx! {
            SchemaBrowser {
                filter: rsx! {
                    span { "filter" }
                },
                entries: vec![entry("User", "Object")],
                selected: None,
                empty: "",
                on_select: move |_| {},
                detail: rsx! {
                    span { "detail" }
                },
            }
        }
    }
    let found = templates(app);
    for text in ["filter", "detail"] {
        assert!(found.texts.contains(&text), "{text}: {:?}", found.texts);
    }
    assert!(
        found.attributes.contains(&("aria-live", "polite")),
        "{:?}",
        found.attributes
    );
    let drawn = texts(app);
    assert!(drawn.contains(&"User".to_owned()), "{drawn:?}");
}

/// A badge is named for assistive technology and takes its colour from its
/// tone.
#[test]
fn a_badge_has_a_name_and_a_tone() {
    fn badge() -> Element {
        rsx! {
            KindBadge { glyph: "E", label: "Enum type", tone: BadgeTone::Green }
        }
    }
    let set = attributes(badge);
    assert_eq!(
        set.get("aria-label"),
        Some(&AttributeValue::Text("Enum type".to_owned()))
    );
    let class = class_of(&set);
    assert!(
        class.contains("border-green-700 bg-green-900/50 text-green-300"),
        "{class}"
    );
    assert!(class.contains("h-6 w-6"), "{class}");
}

/// Each tone is its own colour.
#[test]
fn every_tone_is_a_colour_of_its_own() {
    let tones = [
        BadgeTone::Blue,
        BadgeTone::Gray,
        BadgeTone::Green,
        BadgeTone::Orange,
        BadgeTone::Purple,
        BadgeTone::Teal,
    ];
    let mut classes: Vec<&str> = tones.iter().map(|tone| tone.class()).collect();
    classes.sort_unstable();
    classes.dedup();
    assert_eq!(classes.len(), tones.len());
}
