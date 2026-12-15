use std::collections::BTreeMap;

use dioxus::core::{Mutation, VirtualDom};
use persist::{MemoryStore, Store};
use serde_json::Value;

use super::super::stars::{BYTES, scattered};
use super::super::{LazySettings, LazyStars};
use super::*;
use crate::components::code_field::tests::settle;
use crate::primitives::checkbox::tests::events;
use crate::test_support::templates::Templates;

const GOLDEN: &str = include_str!("../../../../../e2e/stored-values/golden.json");
const KEY: &str = "settings";

/// A golden entry for the key: what storage holds, and the value React then
/// holds in its envelope.
struct Golden {
    id: String,
    current: bool,
    stored: String,
    expected: Value,
}

fn goldens() -> Vec<Golden> {
    let golden: Value = serde_json::from_str(GOLDEN).unwrap();
    let entries = golden["entries"].as_array().unwrap().iter();
    let ours = entries.filter(|entry| entry["key"] == KEY);
    ours.map(|entry| Golden {
        id: entry["id"].as_str().unwrap().to_owned(),
        current: entry["shape"] == "current",
        stored: entry["stored"][KEY].as_str().unwrap().to_owned(),
        expected: entry["expected"].clone(),
    })
    .collect()
}

fn animates(envelope: &Value) -> bool {
    envelope["state"]["value"]["showBackgroundAnimation"]
        .as_bool()
        .unwrap()
}

#[test]
fn every_golden_value_reads_as_react_reads_it_and_writes_nothing() {
    let goldens = goldens();
    assert!(goldens.len() >= 7, "{} entries", goldens.len());
    for golden in goldens {
        let store: MemoryStore = [(KEY, golden.stored.clone())].into_iter().collect();
        let read = Stored::load(&store);
        let on = animates(&golden.expected);
        assert_eq!(
            read.state.value.show_background_animation, on,
            "{}",
            golden.id
        );
        // The main module must not leave out a visitor whose stars are on.
        assert!(!on || could_animate(&store), "{}", golden.id);
        let untouched = BTreeMap::from([(KEY.to_owned(), golden.stored)]);
        assert_eq!(store.snapshot(), untouched, "{}", golden.id);
    }
}

#[test]
fn a_change_is_written_in_reacts_shape() {
    for golden in goldens() {
        let store: MemoryStore = [(KEY, golden.stored.clone())].into_iter().collect();
        let mut read = Stored::load(&store);
        let on = animates(&golden.expected);
        read.set_animation(&store, on);
        let written = store.get(KEY).unwrap().unwrap();
        let value: Value = serde_json::from_str(&written).unwrap();
        assert_eq!(value, golden.expected, "{}", golden.id);
        if golden.current {
            assert_eq!(written, golden.stored, "{}: not React's text", golden.id);
        }
        read.set_animation(&store, !on);
        let written = store.get(KEY).unwrap().unwrap();
        let value: Value = serde_json::from_str(&written).unwrap();
        assert_eq!(animates(&value), !on, "{}", golden.id);
    }
}

#[test]
fn only_a_saved_text_that_says_true_could_animate() {
    assert!(!could_animate(&MemoryStore::default()));
    let off = r#"{"state":{"value":{"showBackgroundAnimation":false}},"version":0}"#;
    let store: MemoryStore = [(KEY, off)].into_iter().collect();
    assert!(!could_animate(&store));
}

#[test]
fn a_field_holds_twelve_to_thirty_one_stars_in_mains_ranges() {
    let least = scattered(&[0; BYTES]);
    assert_eq!(least.len(), 12);
    let mut random = [u8::MAX; BYTES];
    random[0] = 19;
    let most = scattered(&random);
    assert_eq!(most.len(), 31);
    for (star, size) in [(&least[0], 0.0), (&most[30], 1.0)] {
        let near = |value: f64, wanted: f64| (value - wanted).abs() < 0.001;
        assert!(near(star.delay, 2.0 * size), "{star:?}");
        assert!(near(star.duration, 1.0 + 2.0 * size), "{star:?}");
        assert!(near(star.size, 1.0 + 3.0 * size), "{star:?}");
        assert!(near(star.x, 100.0 * size), "{star:?}");
        assert!(near(star.y, 90.0 * size), "{star:?}");
    }
}

fn app() -> Element {
    use_context_provider(Settings::unread);
    rsx! {
        LazyStars {}
        LazySettings { open: true, on_close: move |()| {} }
    }
}

/// How many stars `edits` draw: each is given its own `animation`.
fn stars(edits: &[Mutation]) -> usize {
    edits
        .iter()
        .filter(|edit| {
            matches!(
                edit,
                Mutation::SetAttribute {
                    name: "animation",
                    ..
                }
            )
        })
        .count()
}

/// The host has no storage, so the write fails and the value in memory is
/// what the switch and the stars follow.
#[test]
fn the_switch_turns_the_stars_on_when_storage_refuses_the_write() {
    let mut dom = VirtualDom::new(app);
    let mut first = dom.rebuild_to_vec().edits;
    first.extend(settle(&mut dom));
    assert_eq!(stars(&first), 0, "off to start");
    let switch = first
        .iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "change" => Some(*id),
            _ => None,
        })
        .expect("the dialog holds the switch");

    events::send(&dom, switch, "true");
    let on = settle(&mut dom);
    assert!((12..=31).contains(&stars(&on)), "{}", stars(&on));
}

#[test]
fn the_dialog_links_to_the_font_licence_notice_in_a_new_tab() {
    let mut dom = VirtualDom::new(app);
    let mut drawn = Templates::default();
    dom.rebuild(&mut drawn);
    for _ in 0..3 {
        dom.render_immediate(&mut drawn);
    }
    assert!(drawn.tags.contains(&"a"), "{:?}", drawn.tags);
    assert!(drawn.texts.contains(&"Licences"), "{:?}", drawn.texts);
    for wanted in [
        ("href", "/licenses/fonts/NOTICE.txt"),
        ("target", "_blank"),
        ("rel", "noopener noreferrer"),
    ] {
        assert!(drawn.attributes.contains(&wanted), "{:?}", drawn.attributes);
    }
    // `public/` is served at the root, so this is the file the link asks for.
    let notice = include_str!("../../../../../public/licenses/fonts/NOTICE.txt");
    assert!(notice.starts_with("Fonts embedded in CSR Dev Tools"));
}
