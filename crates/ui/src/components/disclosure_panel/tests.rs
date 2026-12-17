//! What the panel draws, closed and open.

use dioxus::core::{AttributeValue, Mutation};

use super::*;
use crate::test_support::click::{click, click_listeners, with_clicks};
use crate::test_support::drawn::draw;
use crate::test_support::text;

fn app() -> Element {
    rsx! {
        DisclosurePanel { label: "Help",
            p { "Held" }
        }
    }
}

/// What `edits` set under `name`.
fn set(edits: &[Mutation], name: &str) -> Vec<AttributeValue> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: set, value, ..
            } if *set == name => Some(value.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn it_starts_closed_with_its_contents_not_drawn() {
    let drawn = draw(app);
    assert_eq!(drawn.attributes.get("aria-expanded"), Some(&text("false")));
    assert_eq!(drawn.texts, ["Help"], "the contents are not there yet");
}

#[test]
fn the_button_names_the_panel_it_controls() {
    let edits = VirtualDom::new(app).rebuild_to_vec().edits;
    let [controls] = &set(&edits, "aria-controls")[..] else {
        panic!("one button");
    };
    assert_eq!(set(&edits, "id"), std::slice::from_ref(controls));
}

#[test]
fn a_press_opens_it_and_another_removes_its_contents() {
    with_clicks(|| {
        let mut dom = VirtualDom::new(app);
        let [button] = click_listeners(&mut dom)[..] else {
            panic!("one button");
        };
        let opened = click(&mut dom, button);
        assert!(set(&opened, "aria-expanded").contains(&text("true")));
        let closed = click(&mut dom, button);
        assert!(set(&closed, "aria-expanded").contains(&text("false")));
        // The host has no timers, so the contents go with the press.
        assert!(
            closed
                .iter()
                .any(|edit| matches!(edit, Mutation::ReplaceWith { .. } | Mutation::Remove { .. })),
            "{closed:?}"
        );
    });
}

/// A press while it is closing opens it again.
#[test]
fn a_press_turns_each_state_into_the_next() {
    assert_eq!(Panel::Closed.pressed(), Panel::Open);
    assert_eq!(Panel::Open.pressed(), Panel::Closing);
    assert_eq!(Panel::Closing.pressed(), Panel::Open);
}
