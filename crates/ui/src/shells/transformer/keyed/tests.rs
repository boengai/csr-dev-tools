//! What the key field and the pair of choices draw, and how the pair is held.

use super::super::choice::tests::{Drawn, drawn};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::*;

const CONTROLS: Keyed = Keyed {
    key: KeyField {
        label: "Secret key",
        name: "hmac-secret-key",
        placeholder: "Enter secret key...",
    },
    choices: [
        Choice {
            name: "algorithm",
            options: &["SHA-256", "SHA-512"],
            initial: "SHA-256",
            result_label: |algorithm| format!("HMAC-{algorithm}"),
        },
        Choice {
            name: "encoding",
            options: &["hex", "base64"],
            initial: "hex",
            result_label: |encoding| format!("({encoding})"),
        },
    ],
};

/// What drawing the row with `chosen` and `key` sets.
fn row_edits(chosen: &'static str, key: &'static str) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |(chosen, key): (&'static str, &'static str)| {
                let compute = Compute::Keyed(|_, _, _| Ok(String::new()));
                let mut transform = use_transform(compute, chosen, None);
                // The host has no timers, so the key is held at once.
                transform.key_input(key.to_owned());
                CONTROLS.draw(transform)
            },
            (chosen, key),
        )
        .rebuild_to_vec()
        .edits,
    )
}

fn of<'a>(attributes: &'a [(&'static str, String)], name: &str) -> Vec<&'a str> {
    attributes
        .iter()
        .filter(|(set, _)| *set == name)
        .map(|(_, value)| value.as_str())
        .collect()
}

#[test]
fn the_tool_opens_on_the_initial_option_of_each_choice() {
    assert_eq!(CONTROLS.initial(), join("SHA-256", "hex"));
    assert_eq!(pair(&CONTROLS.initial()), ["SHA-256", "hex"]);
}

#[test]
fn the_output_is_named_by_each_choice_for_its_option() {
    assert_eq!(
        CONTROLS.label(&join("SHA-512", "base64")),
        "HMAC-SHA-512 (base64)"
    );
}

#[test]
fn the_pair_comes_apart_as_it_went_together() {
    assert_eq!(pair(&join("a", "b")), ["a", "b"]);
    assert_eq!(pair(&join("", "b")), ["", "b"]);
    assert_eq!(pair(&join("a", "")), ["a", ""]);
}

/// A choice held as one option has no second.
#[test]
fn one_option_alone_is_the_first() {
    assert_eq!(pair("a"), ["a", ""]);
}

/// The buttons by name, with whether each is pressed. The edits come in the
/// order the tree is built, so they are sorted.
fn buttons(attributes: &[(&'static str, String)]) -> Vec<(String, String)> {
    let mut buttons: Vec<_> = of(attributes, "aria-label")
        .into_iter()
        .zip(of(attributes, "aria-pressed"))
        .map(|(name, pressed)| (name.to_owned(), pressed.to_owned()))
        .collect();
    buttons.sort();
    buttons
}

#[test]
fn the_row_has_the_key_field_and_a_button_for_each_option() {
    let (attributes, texts) = row_edits("SHA-512\u{1f}base64", "s3cret");
    assert_eq!(of(&attributes, "name"), ["hmac-secret-key"]);
    assert_eq!(of(&attributes, "placeholder"), ["Enter secret key..."]);
    assert_eq!(of(&attributes, "value"), ["s3cret"]);
    for text in ["Secret key", "SHA-256", "SHA-512", "hex", "base64"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
    let names: Vec<_> = buttons(&attributes)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        [
            "Select SHA-256 algorithm",
            "Select SHA-512 algorithm",
            "Select base64 encoding",
            "Select hex encoding",
        ]
    );
}

#[test]
fn one_option_of_each_choice_is_pressed() {
    let (attributes, _) = row_edits("SHA-512\u{1f}hex", "");
    let pressed: Vec<_> = buttons(&attributes)
        .into_iter()
        .filter(|(_, pressed)| pressed == "true")
        .map(|(name, _)| name)
        .collect();
    assert_eq!(pressed, ["Select SHA-512 algorithm", "Select hex encoding"]);
}

/// A press replaces one option and keeps the other.
#[test]
fn a_press_replaces_its_own_option_and_keeps_the_other() {
    let chosen = join("SHA-256", "hex");
    assert_eq!(
        with_option(&chosen, Row::First, "SHA-512"),
        join("SHA-512", "hex")
    );
    assert_eq!(
        with_option(&chosen, Row::Second, "base64"),
        join("SHA-256", "base64")
    );
}

/// Two presses between redraws: the second starts from what the first chose.
#[test]
fn two_presses_before_a_redraw_both_stand() {
    let compute =
        Compute::Keyed(|_, _, [algorithm, encoding]| Ok(format!("{algorithm} {encoding}")));
    let mut vdom = VirtualDom::new_with_props(
        move |compute: Compute| {
            let transform = use_transform(compute, &join("SHA-256", "hex"), None);
            choose(transform, Row::First, "SHA-512");
            choose(transform, Row::Second, "base64");
            assert_eq!(transform.choice(), join("SHA-512", "base64"));
            rsx! {}
        },
        compute,
    );
    vdom.rebuild_in_place();
}
