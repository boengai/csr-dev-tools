//! What the shell draws for a `list` output.

use dioxus::core::{AttributeValue, Mutation};

use super::super::action::{is_mod_enter, key_hint};
use super::super::list::list_output;
use super::*;
use crate::mod_key::is_apple;

const OUTPUT: ListOutput = ListOutput {
    label: "Words",
    item_label: "word",
    placeholder: "Press Say again",
};

fn drawn(values: &'static [&'static str]) -> Vec<Mutation> {
    VirtualDom::new_with_props(
        |values: &'static [&'static str]| {
            let values: Vec<String> = values.iter().map(|value| (*value).to_owned()).collect();
            list_output(OUTPUT, &values)
        },
        values,
    )
    .rebuild_to_vec()
    .edits
}

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

fn sorted(mut items: Vec<String>) -> Vec<String> {
    items.sort();
    items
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

/// The contract suite reads `data-has-value`: on the region with rows, and
/// off it without. Its kind and slot never change, so they are in the template.
#[test]
fn the_region_is_marked_while_it_has_a_value() {
    assert_eq!(attribute(&drawn(&["a", "b"]), "data-has-value"), [""]);
    assert_eq!(
        attribute(&drawn(&[]), "data-has-value"),
        Vec::<String>::new()
    );
}

/// The journey reads `Passwords (1)` and "Copy password 1 to clipboard".
#[test]
fn the_label_counts_the_rows_and_each_copy_is_named_for_its_place() {
    let edits = drawn(&["a", "b"]);
    assert!(texts(&edits).contains(&"Words (2)".to_owned()));
    assert_eq!(
        sorted(attribute(&edits, "aria-label")),
        [
            "Copy all Words to clipboard",
            "Copy word 1 to clipboard",
            "Copy word 2 to clipboard"
        ]
    );
}

#[test]
fn the_rows_are_numbered_only_when_there_is_more_than_one() {
    assert!(texts(&drawn(&["a", "b"])).contains(&"1. ".to_owned()));
    assert_eq!(sorted(texts(&drawn(&["a"]))), ["Words (1)", "a"]);
}

#[test]
fn no_rows_is_the_label_alone_and_the_placeholder() {
    let edits = drawn(&[]);
    assert_eq!(sorted(texts(&edits)), ["Press Say again", "Words"]);
    assert_eq!(
        attribute(&edits, "aria-label"),
        ["Copy all Words to clipboard"]
    );
}

/// A list can repeat a value: each row is its own, with its own Copy.
#[test]
fn a_repeated_value_is_a_row_each() {
    let edits = drawn(&["x", "x"]);
    assert_eq!(attribute(&edits, "aria-label").len(), 3);
}

#[test]
fn enter_with_ctrl_or_meta_is_the_shortcut() {
    use platform::events::KeyDown;
    assert!(is_mod_enter(&KeyDown::chord("Enter", true, false)));
    assert!(is_mod_enter(&KeyDown::chord("Enter", false, true)));
    assert!(is_mod_enter(&KeyDown::chord("Enter", true, true)));
    assert!(!is_mod_enter(&KeyDown::new("Enter")));
    assert!(!is_mod_enter(&KeyDown::chord("KeyA", true, false)));
}

/// `MOD_KEY_LABEL`: `/Mac|iPhone|iPad/i` on the user agent.
#[test]
fn the_key_hint_is_the_command_key_on_apple_platforms_and_ctrl_elsewhere() {
    assert!(is_apple("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"));
    assert!(is_apple(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)"
    ));
    assert!(is_apple("Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X)"));
    assert!(is_apple("mozilla/5.0 (MACINTOSH)"));
    assert!(!is_apple("Mozilla/5.0 (Windows NT 10.0; Win64; x64)"));
    assert!(!is_apple("Mozilla/5.0 (X11; Linux x86_64)"));
    // There is no user agent on the host.
    assert_eq!(key_hint(), "Ctrl+↵");
}
