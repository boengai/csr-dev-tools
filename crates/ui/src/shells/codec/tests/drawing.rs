//! What the shell draws for a Tool's modes.

use dioxus::core::{AttributeValue, Mutation};

use super::super::ModeButtons;
use super::*;

fn buttons(active: usize) -> Vec<Mutation> {
    VirtualDom::new_with_props(
        |active: usize| {
            let on_switch = use_callback(|_: usize| {});
            rsx! {
                ModeButtons { modes: SAVING, active, on_switch }
            }
        },
        active,
    )
    .rebuild_to_vec()
    .edits
}

fn attribute(edits: &[Mutation], name: &str) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: set,
                value: AttributeValue::Text(text),
                ..
            } if *set == name => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The contract suite reads these: a button named "<label> mode", and exactly
/// one pressed.
#[test]
fn each_mode_has_a_button_named_for_it_and_the_open_one_is_pressed() {
    let edits = buttons(1);
    assert_eq!(attribute(&edits, "aria-label"), ["up mode", "down mode"]);
    assert_eq!(attribute(&edits, "aria-pressed"), ["false", "true"]);
}

#[test]
fn the_row_says_what_it_chooses() {
    let texts: Vec<String> = buttons(0)
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    // "Mode" is in the row's template, with no node of its own.
    assert_eq!(texts, ["up", "down"]);
}

/// Two Tools with the same labels but another conversion are not the same.
#[test]
fn a_mode_is_told_from_another_by_its_conversion_and_key() {
    assert!(SAVING[0] == SAVING[0]);
    assert!(SAVING[0] != SAVING[1]);
    assert!(SAVING[0] != mode("up", Some(KEYS[0]), lower));
    assert!(SAVING[0] != mode("up", None, upper));
    assert!(props(SAVING) == props(SAVING));
    assert!(props(SAVING) != props(SECRET));
}
